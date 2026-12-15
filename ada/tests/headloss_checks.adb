with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Headloss;

package body Headloss_Checks
  with SPARK_Mode => Off
is
   --  Replay and property checks use both float precisions.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Loss is new Support.Model.Headloss;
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
      Item : Pair_Result;
   begin
      if Row.Data (1) = "hazen_williams_resistance" then
         return Loss.Hazen_Williams_Resistance (V (1), V (2), V (3));
      end if;
      Item := Loss.Hazen_Williams_Loss (V (2), V (3), V (4), V (5));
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
      H, N, Twice_Length : Pair_Result;
      R                  : Scalar_Result;
      Flows              : constant Real_Array := [1.0E-6, 0.03, 0.7, 12.0];
   begin
      for Q of Flows loop
         H := Loss.Hazen_Williams_Loss (Q, 750.0, 0.25, 110.0);
         N := Loss.Hazen_Williams_Loss (-Q, 750.0, 0.25, 110.0);
         Assert
           (N.Value = [-H.Value (0), H.Value (1)], "odd loss, even slope");
      end loop;
      H := Loss.Hazen_Williams_Loss (0.04, 300.0, 0.2, 120.0);
      Twice_Length := Loss.Hazen_Williams_Loss (0.04, 600.0, 0.2, 120.0);
      Assert
        (Twice_Length.Value = [2.0 * H.Value (0), 2.0 * H.Value (1)],
         "linear length");
      R := Loss.Hazen_Williams_Resistance (300.0, 0.2, 120.0);
      Near (H.Value (0), R.Value * Powf (0.04, Hw_Exponent));
      Near (H.Value (1), Hw_Exponent * H.Value (0) / 0.04);
      H := Loss.Hazen_Williams_Loss (0.05, 500.0, 0.2, 100.0);
      Assert
        (Loss.Hazen_Williams_Loss (0.05, 500.0, 0.2, 140.0).Value (0)
         < H.Value (0),
         "larger c");
      Assert
        (Loss.Hazen_Williams_Loss (0.05, 500.0, 0.3, 100.0).Value (0)
         < H.Value (0),
         "larger diameter");
      H := Loss.Hazen_Williams_Loss (0.0, 10.0, 0.1, 120.0);
      Assert (H.Value = [0.0, 0.0], "zero flow");
   end Properties;
   procedure Invalid (Item : Pair_Result; Name : String);
   procedure Invalid (Item : Pair_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "argument order: " & Name);
      Assert
        (Model.Text (Item.Error)
         = "invalid input "
           & Name
           & ": "
           & (if Name = "q"
              then "must be finite"
              else "must be finite and greater than 0"),
         "error text");
   end Invalid;
   procedure Errors_Check;
   procedure Errors_Check is
      R : Scalar_Result;
   begin
      Invalid (Loss.Hazen_Williams_Loss (Nan, 0.0, 0.0, 0.0), "q");
      Invalid (Loss.Hazen_Williams_Loss (Inf, 1.0, 1.0, 1.0), "q");
      Invalid (Loss.Hazen_Williams_Loss (1.0, Nan, 0.0, 0.0), "length");
      Invalid (Loss.Hazen_Williams_Loss (1.0, 0.0, 1.0, 1.0), "length");
      Invalid (Loss.Hazen_Williams_Loss (1.0, 1.0, -1.0, 0.0), "diameter");
      Invalid (Loss.Hazen_Williams_Loss (1.0, 1.0, 0.0, 1.0), "diameter");
      Invalid (Loss.Hazen_Williams_Loss (1.0, 1.0, 1.0, Inf), "c");
      Invalid (Loss.Hazen_Williams_Loss (1.0, 1.0, 1.0, -5.0), "c");
      R := Loss.Hazen_Williams_Resistance (0.0, 0.0, 0.0);
      Assert
        (R.Kind = Invalid_Input and then R.Error.Name.all = "length",
         "resistance checks length first");
      R := Loss.Hazen_Williams_Resistance (1.0, 0.0, 0.0);
      Assert
        (R.Kind = Invalid_Input and then R.Error.Name.all = "diameter",
         "resistance checks diameter second");
      R := Loss.Hazen_Williams_Resistance (1.0, 1.0, 0.0);
      Assert
        (R.Kind = Invalid_Input and then R.Error.Name.all = "c",
         "resistance checks c last");
      R := Loss.Hazen_Williams_Resistance (Real'Last, Min_Positive, 1.0);
      Assert
        (R.Kind = No_Value
         and then Model.Text (R.Error)
                  = "no value: a result is not a finite value of the type",
         "overflow");
   end Errors_Check;
   procedure Run is
      Count : Natural;
   begin
      --  Given fixture rows, when replayed, then O/X/P bounds
      --  and error kinds and names match.
      Count := Replay (Table, "hazen_williams_loss", Evaluate'Access);
      Assert (Count = 134, "loss row count");
      Count := Replay (Table, "hazen_williams_resistance", Evaluate'Access);
      Assert
        (Count = (if Real'Machine_Mantissa = 24 then 11 else 10),
         "resistance row count");
      --  Given SI inputs, when evaluated, then the Rust properties hold.
      Properties;
      Errors_Check;
   end Run;
end Headloss_Checks;
