with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Loss;
with Ricemath_Fluid_Network.Headloss;
with Ricemath_Fluid_Network.Minor;

package body Loss_Checks
  with SPARK_Mode => Off
is
   --  Replay uses the same generated rows as the Rust pipe_loss tests.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model;
   use Support.Model.Errors;
   use type Support.Model.Pairs.Result;
   use AUnit.Assertions;
   package Losses is new Support.Model.Loss;
   package Hw is new Support.Model.Headloss;
   package Min is new Support.Model.Minor;
   Path  : constant String :=
     (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv");
   Table : constant Fixture_Table := Read ("tests/fixtures/" & Path);
   function Twice (X : Real) return Real
   is (X + X);
   Inf   : constant Real := Twice (Real'Last);
   Nan   : constant Real := Inf - Inf;
   function Value (Text : String; Line : Positive) return Real;
   function Value (Text : String; Line : Positive) return Real is
      Item : constant Numeric := Number (Text, Line);
   begin
      return
        (case Item.Kind is
           when Finite            => Real (Item.Value),
           when Not_A_Number      => Nan,
           when Positive_Infinity => Inf,
           when Negative_Infinity => -Inf,
           when Missing           => 0.0);
   end Value;
   function Evaluate (Row : Fixture_Row) return Scalar_Result;
   function Evaluate (Row : Fixture_Row) return Scalar_Result is
      A        : constant Fields.Vector := Split (Row.Data (2), ',');
      function V (I : Positive) return Real
      is (Value (A (I), Row.Line));
      Kind     : constant Headloss_Formula :=
        Headloss_Formula'Val (Natural (V (2)));
      Selected : constant Law :=
        (if Kind = Darcy_Weisbach
         then (Darcy_Weisbach, V (3))
         else (Kind => Kind));
      P        : constant Pipe := (0, 1, V (5), V (6), V (7), V (8), True);
      Item     : constant Pair_Result := Losses.Pipe_Loss (Selected, P, V (4));
   begin
      return
        (case Item.Kind is
           when Success       => (Success, Item.Value (Natural (V (1)))),
           when Invalid_Input => (Invalid_Input, Item.Error),
           when No_Value      => (No_Value, Item.Error),
           when others        => raise Program_Error);
   end Evaluate;
   procedure Invalid (Item : Pair_Result; Name : String);
   procedure Invalid (Item : Pair_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "invalid argument: " & Name);
   end Invalid;
   procedure Properties;
   procedure Properties is
      P                                     : Pipe :=
        (0, 1, 100.0, 0.3, 120.0, 0.0, True);
      Forward, Reverse_Flow, Major, Fitting : Pair_Result;
   begin
      --  Given no fittings, when evaluated, then the major law is unchanged.
      Forward := Losses.Pipe_Loss ((Kind => Hazen_Williams), P, 0.03);
      Major := Hw.Hazen_Williams_Loss (0.03, 100.0, 0.3, 120.0);
      Assert (Forward = Major, "zero minor loss");
      --  Given fittings, when evaluated, then both components are summed.
      P.Minor_Loss := 2.0;
      Forward := Losses.Pipe_Loss ((Kind => Hazen_Williams), P, 0.03);
      Fitting := Min.Minor_Loss (0.03, P.Diameter, P.Minor_Loss);
      Assert
        (Forward.Value
         = [Major.Value (0) + Fitting.Value (0),
            Major.Value (1) + Fitting.Value (1)],
         "sum");
      --  Given reverse flow, when evaluated, then loss is odd and slope even.
      Reverse_Flow := Losses.Pipe_Loss ((Kind => Hazen_Williams), P, -0.03);
      Assert
        (Reverse_Flow.Value = [-Forward.Value (0), Forward.Value (1)],
         "reverse flow");
      --  Given different topology and status, then loss does not change.
      P.Start := Natural'Last;
      P.End_Node := Natural'Last;
      P.Open := False;
      Assert
        (Losses.Pipe_Loss ((Kind => Hazen_Williams), P, 0.03) = Forward,
         "topology and status ignored");
   end Properties;
   procedure Errors_Check;
   procedure Errors_Check is
      P    : Pipe := (0, 1, 100.0, 0.3, 120.0, 0.0, True);
      Item : Pair_Result;
   begin
      --  Given several invalid fields, then validation keeps law/pipe/q order.
      P.Length := 0.0;
      Invalid (Losses.Pipe_Loss ((Darcy_Weisbach, 0.0), P, Nan), "law");
      Invalid (Losses.Pipe_Loss ((Kind => Hazen_Williams), P, Nan), "pipe");
      P.Length := 100.0;
      P.Diameter := Nan;
      Invalid (Losses.Pipe_Loss ((Kind => Hazen_Williams), P, 1.0), "pipe");
      P.Diameter := 0.3;
      P.Roughness := 0.0;
      Invalid (Losses.Pipe_Loss ((Darcy_Weisbach, 1.0E-6), P, 1.0), "pipe");
      P.Roughness := 120.0;
      P.Minor_Loss := -1.0;
      Invalid (Losses.Pipe_Loss ((Kind => Hazen_Williams), P, 1.0), "pipe");
      P.Minor_Loss := 0.0;
      Invalid (Losses.Pipe_Loss ((Kind => Hazen_Williams), P, Nan), "q");
      --  Given an overflowing major loss, then the result is No_Value.
      Item := Losses.Pipe_Loss ((Kind => Hazen_Williams), P, Real'Last);
      Assert (Item.Kind = No_Value, "component overflow");
   end Errors_Check;
   procedure Run is
      Count : Natural;
   begin
      --  Given generated rows, when replayed, then bounds and errors match.
      Count := Replay (Table, "pipe_loss", Evaluate'Access);
      Assert (Count = 63, "pipe_loss replay rows");
      Properties;
      Errors_Check;
   end Run;
end Loss_Checks;
