with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Manning;
with Ricemath_Fluid_Network.Minor;

package body Minor_Manning_Checks
  with SPARK_Mode => Off
is
   --  Replay and property checks use both float precisions.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Man is new Support.Model.Manning;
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
      A    : constant Fields.Vector := Split (Row.Data (2), ',');
      function V (I : Positive) return Real
      is (Value (A (I), Row.Line));
      Item : constant Pair_Result :=
        (if Row.Data (1) = "manning_loss"
         then Man.Manning_Loss (V (2), V (3), V (4), V (5))
         else Min.Minor_Loss (V (2), V (3), V (4)));
   begin
      return
        (case Item.Kind is
           when Success       => (Success, Item.Value (Natural (V (1)))),
           when Invalid_Input => (Invalid_Input, Item.Error),
           when No_Value      => (No_Value, Item.Error),
           when others        => raise Program_Error);
   end Evaluate;
   procedure Near (A, B : Real);
   procedure Near (A, B : Real) is
   begin
      Assert
        (abs (A - B)
         <= 64.0 * Epsilon * Real'Max (abs A, Real'Max (abs B, Min_Positive)),
         "relative bound");
   end Near;
   procedure Properties;
   procedure Properties is
      Flows   : constant Real_Array := [1.0E-6, 0.003, 0.1, 2.0, 17.0];
      H, N, D : Pair_Result;
   begin
      for Q of Flows loop
         --  Given q and -q, then loss is odd and slope is even.
         H := Man.Manning_Loss (Q, 240.0, 0.3, 0.02);
         N := Man.Manning_Loss (-Q, 240.0, 0.3, 0.02);
         Assert (N.Value = [-H.Value (0), H.Value (1)], "manning odd");
         --  Given 2q, then loss is 4x and slope 2x.
         D := Man.Manning_Loss (2.0 * Q, 240.0, 0.3, 0.02);
         Near (D.Value (0), 4.0 * H.Value (0));
         Near (D.Value (1), 2.0 * H.Value (1));
         Near (H.Value (1), 2.0 * H.Value (0) / Q);
         --  Given n doubled, then loss and slope are 4x.
         D := Man.Manning_Loss (Q, 240.0, 0.3, 0.04);
         Near (D.Value (0), 4.0 * H.Value (0));
         Near (D.Value (1), 4.0 * H.Value (1));
         H := Min.Minor_Loss (Q, 0.3, 2.5);
         N := Min.Minor_Loss (-Q, 0.3, 2.5);
         Assert (N.Value = [-H.Value (0), H.Value (1)], "minor odd");
         D := Min.Minor_Loss (2.0 * Q, 0.3, 2.5);
         Near (D.Value (0), 4.0 * H.Value (0));
         Near (D.Value (1), 2.0 * H.Value (1));
         D := Min.Minor_Loss (Q, 0.3, 0.0);
         Assert (D.Value = [0.0, 0.0], "zero coefficient");
      end loop;
      H := Man.Manning_Loss (0.0, 240.0, 0.3, 0.02);
      Assert (H.Value = [0.0, 0.0], "manning zero flow");
   end Properties;
   procedure Invalid (Item : Pair_Result; Name : String);
   procedure Invalid (Item : Pair_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "invalid argument: " & Name);
   end Invalid;
   procedure Errors_Check;
   procedure Errors_Check is
      Item : Pair_Result;
   begin
      Invalid (Man.Manning_Loss (Inf, 1.0, 1.0, 1.0), "q");
      Invalid (Man.Manning_Loss (1.0, 0.0, 0.0, 0.0), "length");
      Invalid (Man.Manning_Loss (1.0, 1.0, 0.0, 0.0), "diameter");
      Invalid (Man.Manning_Loss (1.0, 1.0, 1.0, 0.0), "n");
      Invalid (Min.Minor_Loss (Nan, 0.0, -1.0), "q");
      Invalid (Min.Minor_Loss (1.0, 0.0, -1.0), "diameter");
      Invalid (Min.Minor_Loss (1.0, 1.0, -1.0), "k");
      Item := Min.Minor_Loss (Real'Last, Min_Positive, 1.0);
      Assert (Item.Kind = No_Value, "minor overflow");
      Item := Man.Manning_Loss (Real'Last, 1.0, Min_Positive, 1.0);
      Assert (Item.Kind = No_Value, "manning overflow");
   end Errors_Check;
   procedure Run is
   begin
      --  Given fixture rows, when replayed, then bounds and errors match.
      Assert
        (Replay (Table, "manning_loss", Evaluate'Access) = 52, "manning rows");
      Assert
        (Replay (Table, "minor_loss", Evaluate'Access) = 123, "minor rows");
      Properties;
      Errors_Check;
   end Run;
end Minor_Manning_Checks;
