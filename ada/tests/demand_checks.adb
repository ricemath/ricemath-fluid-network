with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Demand;
with Ricemath_Fluid_Network.Linalg;

package body Demand_Checks
  with SPARK_Mode => Off
is
   --  Tests use float arithmetic and build NaN and infinity by overflow.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Model renames Support.Model;
   package Dem is new Support.Model.Demand;
   package Lin is new Support.Model.Linalg;
   Path  : constant String :=
     (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv");
   Table : constant Fixture_Table := Read ("tests/fixtures/" & Path);
   --  Form nonfinite test inputs at run time without static overflow.
   function Twice (X : Real) return Real;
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
        (if Row.Data (1) = "emitter_flow"
         then Dem.Emitter_Flow (V (2), V (3), V (4))
         else Dem.Pressure_Demand (V (2), V (3), V (4), V (5), V (6)));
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
   function Near (A, B, Tol : Real) return Boolean
   is (abs (A - B) <= Tol);
   procedure Demand_Units;
   procedure Demand_Units is
      Tol       : constant Real := 64.0 * Epsilon;
      Ex        : constant Pair_Result := Dem.Emitter_Flow (0.001, 0.5, 25.0);
      Pd        : constant Pair_Result :=
        Dem.Pressure_Demand (0.01, 0.0, 20.0, 10.0, 1.0);
      Zero_Pair : constant Pair_Result := Dem.Emitter_Flow (1.0, 0.5, -3.0);
      Prev      : Real := 0.0;
      Now       : Pair_Result;
   begin
      Assert
        (Ex.Kind = Success
         and then Near (Ex.Value (0), 0.005, Tol)
         and then Near (Ex.Value (1), 0.0001, Tol),
         "emitter example");
      Assert
        (Pd.Kind = Success
         and then Near (Pd.Value (0), 0.005, Tol)
         and then Near (Pd.Value (1), 0.0005, Tol),
         "demand example");
      Assert
        (Zero_Pair.Kind = Success
         and then Zero_Pair.Value (0) = 0.0
         and then Zero_Pair.Value (1) = 0.0,
         "emitter is zero at and below zero pressure");
      Assert
        (Dem.Emitter_Flow (1.0, 0.5, 0.0).Value (0) = 0.0, "zero pressure");
      Assert
        (Dem.Pressure_Demand (1.0, 2.0, 10.0, 2.0, 0.5).Value (0) = 0.0
         and then Dem.Pressure_Demand (1.0, 2.0, 10.0, 10.0, 0.5).Value (0)
                  = 1.0
         and then Dem.Pressure_Demand (1.0, 2.0, 10.0, 10.0, 0.5).Value (1)
                  = 0.0,
         "demand is continuous at both limits");
      for K in 0 .. 39 loop
         Now :=
           Dem.Pressure_Demand
             (1.0, 2.0, 10.0, 1.0 + Real (K) * (10.0 / 39.0), 0.5);
         Assert
           (Now.Kind = Success
            and then Now.Value (0) >= 0.0
            and then Now.Value (0) <= 1.0 + 4.0 * Epsilon
            and then Now.Value (0) >= Prev - 4.0 * Epsilon,
            "demand rises with pressure and stays in range");
         Prev := Now.Value (0);
      end loop;
      Now := Dem.Emitter_Flow (1.0, 2.0, 3.0);
      Assert (Near (Now.Value (1), 6.0, Tol * 6.0), "slope of a square law");
   end Demand_Units;
   procedure Demand_Errors;
   procedure Demand_Errors is
   begin
      Invalid (Dem.Emitter_Flow (-1.0, 0.5, 1.0), "coefficient");
      Invalid (Dem.Emitter_Flow (Nan, 0.5, 1.0), "coefficient");
      Invalid (Dem.Emitter_Flow (1.0, 0.0, 1.0), "exponent");
      Invalid (Dem.Emitter_Flow (1.0, Inf, 1.0), "exponent");
      Invalid (Dem.Emitter_Flow (1.0, 0.5, Nan), "pressure");
      Invalid (Dem.Emitter_Flow (-1.0, 0.0, Nan), "coefficient");
      Invalid (Dem.Pressure_Demand (-1.0, 0.0, 1.0, 0.5, 1.0), "required");
      Invalid (Dem.Pressure_Demand (1.0, Nan, 1.0, 0.5, 1.0), "p_min");
      Invalid (Dem.Pressure_Demand (1.0, 0.0, Inf, 0.5, 1.0), "p_required");
      Invalid (Dem.Pressure_Demand (1.0, 1.0, 1.0, 0.5, 1.0), "p_required");
      Invalid (Dem.Pressure_Demand (1.0, 0.0, 1.0, Nan, 1.0), "pressure");
      Invalid (Dem.Pressure_Demand (1.0, 0.0, 1.0, 0.5, 0.0), "exponent");
      Assert
        (Dem.Emitter_Flow (Real'Last, 1.0, Real'Last).Kind = No_Value
         and then Model.Text
                    (Dem.Emitter_Flow (Real'Last, 1.0, Real'Last).Error)
                  = "no value: a result is not a finite value of the type",
         "overflow is a no-value error");
      Assert
        (Model.Text (Dem.Pressure_Demand (1.0, 1.0, 1.0, 0.5, 1.0).Error)
         = "invalid input p_required: must be greater than p_min",
         "error text");
   end Demand_Errors;
   procedure Solve (A, B : in out Real_Array; Want : Real_Array; Tol : Real);
   procedure Solve (A, B : in out Real_Array; Want : Real_Array; Tol : Real) is
      Status : Model.Error_Status;
   begin
      Lin.Ldlt_Solve (A, B, Status);
      Assert (Status.Kind = Success, "solve succeeds");
      for I in B'Range loop
         Assert
           (Near (B (I), Want (Want'First + I - B'First), Tol), "solution");
      end loop;
   end Solve;
   procedure Linalg_Units;
   procedure Linalg_Units is
      Status  : Model.Error_Status;
      A3      : Real_Array (0 .. 8) :=
        [4.0, 2.0, 0.0, 2.0, 5.0, 1.0, 0.0, 1.0, 3.0];
      B3      : Real_Array (0 .. 2) := [0.0, -5.0, 7.0];
      A2      : Real_Array (0 .. 3) := [2.0, 99.0, 1.0, 2.0];
      B2      : Real_Array (0 .. 1) := [3.0, 3.0];
      A1      : Real_Array (0 .. 3) := [1.0, 1.0, 1.0, 1.0];
      B1      : Real_Array (0 .. 1) := [1.0, 1.0];
      Neg     : Real_Array (0 .. 0) := [-1.0];
      Rhs     : Real_Array (0 .. 0) := [1.0];
      Empty_A : Real_Array (1 .. 0);
      Empty_B : Real_Array (1 .. 0);
      Short_A : Real_Array (0 .. 2) := [1.0, 1.0, 1.0];
      Short_B : Real_Array (0 .. 1) := [1.0, 1.0];
      Bad_A   : Real_Array (0 .. 0) := [Nan];
   begin
      Solve (A3, B3, [1.0, -2.0, 3.0], 1.0E3 * Epsilon);
      Solve (A2, B2, [1.0, 1.0], 8.0 * Epsilon);
      Lin.Ldlt_Solve (A1, B1, Status);
      Assert (Status = (Singular, 1), "second pivot fails");
      Lin.Ldlt_Solve (Neg, Rhs, Status);
      Assert (Status = (Singular, 0), "negative pivot fails");
      Rhs := [1.0];
      Lin.Ldlt_Solve (Bad_A, Rhs, Status);
      Assert (Status = (Singular, 0), "NaN pivot fails");
      Lin.Ldlt_Solve (Empty_A, Empty_B, Status);
      Assert (Status.Kind = Success, "empty system");
      Lin.Ldlt_Solve (Short_A, Short_B, Status);
      Assert
        (Status.Kind = Invalid_Input
         and then Status.Name.all = "a"
         and then Model.Text (Status)
                  = "invalid input a: must hold at least n * n values",
         "short matrix");
   end Linalg_Units;
   procedure Run is
      Count : Natural;
   begin
      Count := Replay (Table, "emitter_flow", Evaluate'Access);
      Assert (Count = 111, "emitter_flow row count");
      Count := Replay (Table, "pressure_demand", Evaluate'Access);
      Assert (Count = 149, "pressure_demand row count");
      Demand_Units;
      Demand_Errors;
      Linalg_Units;
   end Run;
end Demand_Checks;
