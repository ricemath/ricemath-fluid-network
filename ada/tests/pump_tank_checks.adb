with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Pump;
with Ricemath_Fluid_Network.Tank_Ops;

package body Pump_Tank_Checks
  with SPARK_Mode => Off
is
   --  Replay and ports of the Rust tests of the pump and tank modules.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Pmp is new Support.Model.Pump;
   package Tnk is new Support.Model.Tank_Ops;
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
   function Lift (Item : Triple_Result; Index : Natural) return Scalar_Result;
   function Lift (Item : Triple_Result; Index : Natural) return Scalar_Result
   is
   begin
      return
        (case Item.Kind is
           when Success       => (Success, Item.Value (Index)),
           when Invalid_Input => (Invalid_Input, Item.Error),
           when No_Value      => (No_Value, Item.Error),
           when others        => raise Program_Error);
   end Lift;
   function Lift (Item : Pair_Result; Index : Natural) return Scalar_Result;
   function Lift (Item : Pair_Result; Index : Natural) return Scalar_Result is
   begin
      return
        (case Item.Kind is
           when Success       => (Success, Item.Value (Index)),
           when Invalid_Input => (Invalid_Input, Item.Error),
           when No_Value      => (No_Value, Item.Error),
           when others        => raise Program_Error);
   end Lift;
   function Evaluate_Pump (Row : Fixture_Row) return Scalar_Result;
   function Evaluate_Pump (Row : Fixture_Row) return Scalar_Result is
      A           : constant Fields.Vector := Split (Row.Data (2), ',');
      function V (I : Positive) return Real
      is (Value (A (I), Row.Line));
      Entry_Index : constant Natural := Natural (V (1));
   begin
      if Row.Data (1) = "pump_curve_one_point" then
         return Lift (Pmp.Pump_Curve_One_Point (V (2), V (3)), Entry_Index);
      elsif Row.Data (1) = "pump_curve_three_points" then
         return
           Lift
             (Pmp.Pump_Curve_Three_Points
                ([[V (2), V (3)], [V (4), V (5)], [V (6), V (7)]]),
              Entry_Index);
      end if;
      return
        Lift
          (Pmp.Pump_Gain ([V (2), V (3), V (4)], V (5), V (6)), Entry_Index);
   end Evaluate_Pump;
   function Evaluate_Tank (Row : Fixture_Row) return Scalar_Result;
   function Evaluate_Tank (Row : Fixture_Row) return Scalar_Result is
      A    : constant Fields.Vector := Split (Row.Data (2), ',');
      function V (I : Positive) return Real
      is (Value (A (I), Row.Line));
      Item : constant Tank := (V (1), V (2), V (3), V (4), V (5));
   begin
      if Row.Data (1) = "tank_area" then
         return Tnk.Tank_Area (Item);
      elsif Row.Data (1) = "tank_volume" then
         return Tnk.Tank_Volume (Item, V (6));
      end if;
      return Tnk.Tank_Step (Item, V (6), V (7), V (8));
   end Evaluate_Tank;
   function Evaluate_Pattern (Row : Fixture_Row) return Scalar_Result;
   function Evaluate_Pattern (Row : Fixture_Row) return Scalar_Result is
      A : constant Fields.Vector := Split (Row.Data (2), ',');
      function V (I : Positive) return Real
      is (Value (A (I), Row.Line));
      N : constant Natural := Natural (V (1));
      F : Real_Array (1 .. N);
   begin
      for K in F'Range loop
         F (K) := V (K + 1);
      end loop;
      return Tnk.Pattern_Factor (F, V (N + 2), V (N + 3));
   end Evaluate_Pattern;
   function Near (A, B, Bound : Real) return Boolean
   is (abs (A - B) <= Bound * Real'Max (abs A, abs B));
   procedure Invalid (Item : Triple_Result; Name : String);
   procedure Invalid (Item : Triple_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "invalid argument: " & Name);
   end Invalid;
   procedure Invalid (Item : Pair_Result; Name : String);
   procedure Invalid (Item : Pair_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "invalid argument: " & Name);
   end Invalid;
   procedure Invalid (Item : Scalar_Result; Name : String);
   procedure Invalid (Item : Scalar_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "invalid argument: " & Name);
   end Invalid;
   procedure Pump_Errors;
   procedure Pump_Errors is
      Curve : constant Triple := [10.0, 1.0, 2.0];
      Bad   : constant array (1 .. 7) of Pmp.Points :=
        [[[0.1, 50.0], [0.05, 40.0], [0.1, 10.0]],
         [[0.0, 50.0], [0.1, 40.0], [0.05, 10.0]],
         [[0.0, 50.0], [0.05, 60.0], [0.1, 10.0]],
         [[0.0, 10.0], [0.1, 5.0], [0.2, -1.0]],
         [[Nan, 1.0], [0.1, 0.5], [0.2, 0.0]],
         [[0.0, Inf], [0.1, 0.5], [0.2, 0.0]],
         [[-0.0, 4.0], [0.0, 3.0], [1.0, 1.0]]];
   begin
      Invalid (Pmp.Pump_Curve_One_Point (0.0, 10.0), "flow");
      Invalid (Pmp.Pump_Curve_One_Point (Inf, 1.0), "flow");
      Invalid (Pmp.Pump_Curve_One_Point (0.1, Nan), "head");
      Invalid (Pmp.Pump_Curve_One_Point (0.1, 0.0), "head");
      for P of Bad loop
         Invalid (Pmp.Pump_Curve_Three_Points (P), "points");
      end loop;
      Invalid (Pmp.Pump_Gain ([0.0, 1.0, 2.0], 1.0, 0.1), "curve");
      Invalid (Pmp.Pump_Gain ([10.0, -1.0, 2.0], 1.0, 0.1), "curve");
      Invalid (Pmp.Pump_Gain ([10.0, 1.0, 0.0], 1.0, 0.1), "curve");
      Invalid (Pmp.Pump_Gain (Curve, 0.0, 0.1), "speed");
      Invalid (Pmp.Pump_Gain (Curve, 1.0, -0.1), "q");
      Invalid (Pmp.Pump_Gain ([0.0, -1.0, 0.0], 0.0, -1.0), "curve");
      Invalid (Pmp.Pump_Gain (Curve, -2.0, -1.0), "speed");
      Invalid (Pmp.Pump_Flow_At_Head ([10.0, 0.0, 2.0], 1.0, 1.0), "curve");
      Invalid (Pmp.Pump_Flow_At_Head (Curve, 1.0, -1.0), "head");
      Assert
        (Pmp.Pump_Flow_At_Head (Curve, 1.0, 10.0).Kind = No_Value,
         "flow at shutoff");
      --  Given c < 1 and q = 0, then the slope is not finite.
      Assert
        (Pmp.Pump_Gain ([20.0, 12.0, 0.8], 0.6, 0.0).Kind = No_Value,
         "slope at zero flow");
   end Pump_Errors;
   procedure Pump_Properties;
   procedure Pump_Properties is
      Sets : constant array (1 .. 3) of Pmp.Points :=
        [[[0.0, 50.0], [0.05, 40.0], [0.1, 10.0]],
         [[0.0, 100.0], [0.02, 95.0], [0.04, 60.0]],
         [[0.0, 60.0], [0.01, 30.0], [0.05, 20.0]]];
   begin
      --  Given three points, when fitted, then the curve passes through them.
      for P of Sets loop
         declare
            R : constant Triple_Result := Pmp.Pump_Curve_Three_Points (P);
         begin
            Assert (R.Kind = Success, "fit");
            for Point of P loop
               Assert
                 (abs
                    (R.Value (0)
                     - R.Value (1) * Powf (Point (0), R.Value (2))
                     - Point (1))
                  <= 1.0E3 * Epsilon * R.Value (0),
                  "through points");
            end loop;
         end;
      end loop;
      --  Given one point, then the values are exact for these numbers.
      Assert
        (Pmp.Pump_Curve_One_Point (1.0, 3.0).Value = [4.0, 1.0, 2.0],
         "one point exact");
      --  Given a curve at speed 1 and q = 0, then the gain is the shutoff.
      Assert
        (Pmp.Pump_Gain ([4.0, 1.0, 2.0], 1.0, 0.0).Value = [4.0, 0.0],
         "gain at 0");
      --  Given a head, then the flow and slope come from the curve.
      declare
         F : constant Pair_Result :=
           Pmp.Pump_Flow_At_Head ([4.0, 1.0, 2.0], 1.0, 3.0);
      begin
         Assert
           (Near (F.Value (0), 1.0, 1.0E3 * Epsilon)
            and then Near (F.Value (1), -0.5, 1.0E3 * Epsilon),
            "flow at head");
      end;
   end Pump_Properties;
   function Cylinder (Min, Level, Max : Real) return Tank
   is ((0.0, Level, Min, Max, 10.0));
   procedure Tank_Properties;
   procedure Tank_Properties is
      T       : constant Tank := Cylinder (0.5, 2.0, 5.0);
      Saw_Min : Boolean := False;
      Saw_Max : Boolean := False;
      Factors : constant Real_Array := [1.0, 1.4, 0.6, 0.25];
      Curve   : constant Tnk.Curve := [[0.0, 0.0], [1.0, 10.0], [3.0, 50.0]];
   begin
      --  Given any inflow, then the new level is inside the limits.
      for I in 0 .. 49 loop
         declare
            R : constant Scalar_Result :=
              Tnk.Tank_Step (T, 2.0, (Real (I) - 24.5) * 0.2, 3_600.0);
         begin
            Assert
              (R.Kind = Success
               and then R.Value >= T.Min_Level
               and then R.Value <= T.Max_Level,
               "inside limits");
            Saw_Min := Saw_Min or else R.Value = T.Min_Level;
            Saw_Max := Saw_Max or else R.Value = T.Max_Level;
         end;
      end loop;
      Assert (Saw_Min and then Saw_Max, "both limits reached");
      --  Given zero inflow, then the level is kept.
      Assert (Tnk.Tank_Step (T, 2.0, 0.0, 60.0).Value = 2.0, "zero inflow");
      --  Given an unclamped step, then volume changes by inflow dt.
      Assert
        (Near
           (Tnk.Tank_Area (T).Value
            * (Tnk.Tank_Step (T, 2.0, 0.02, 10.0).Value - 2.0),
            0.2,
            1.0E3 * Epsilon),
         "volume change");
      --  Given a period of 4 steps, then the factor repeats.
      for I in 0 .. 9 loop
         declare
            Time : constant Real := Real (I) * 1_800.0;
         begin
            Assert
              (Tnk.Pattern_Factor (Factors, 3_600.0, Time).Value
               = Tnk.Pattern_Factor (Factors, 3_600.0, Time + 14_400.0).Value,
               "pattern period");
         end;
      end loop;
      Assert
        (Tnk.Pattern_Factor ([2.0], 3_600.0, 50_000.0).Value = 2.0,
         "single factor");
      Invalid (Tnk.Pattern_Factor ([1 .. 0 => 0.0], 1.0, 0.0), "factors");
      Invalid (Tnk.Pattern_Factor (Factors, 0.0, 0.0), "step");
      Invalid (Tnk.Pattern_Factor (Factors, 1.0, -1.0), "time");
      Invalid (Tnk.Tank_Volume (T, 9.0), "level");
      Invalid (Tnk.Tank_Step (T, 2.0, Inf, 1.0), "inflow");
      Invalid (Tnk.Tank_Step (T, 2.0, 1.0, 0.0), "dt");
      Invalid (Tnk.Tank_Area ((0.0, 1.0, 0.5, 5.0, 0.0)), "diameter");
      --  Given a volume curve, then the volume and level are inverse.
      Assert (Tnk.Curve_Tank_Volume (Curve, 2.0).Value = 30.0, "curve volume");
      Assert (Tnk.Curve_Tank_Level (Curve, 30.0).Value = 2.0, "curve level");
      Assert (Tnk.Curve_Tank_Fill_Time (Curve, 2.0, 4.0).Value = 5.0, "fill");
      Assert (Tnk.Curve_Tank_Step (Curve, 2.0, 1.0, 20.0).Value = 3.0, "step");
      Invalid (Tnk.Curve_Tank_Volume (Curve, 4.0), "level");
      Invalid (Tnk.Curve_Tank_Level (Curve, -1.0), "volume");
      Invalid (Tnk.Curve_Tank_Volume ([[0.0, 0.0]], 0.0), "curve");
      Invalid (Tnk.Curve_Tank_Volume ([[0.0, 0.0], [0.0, 1.0]], 0.0), "curve");
      Assert
        (Near
           (Tnk.Tank_Fill_Time (T, 2.0, 1.0).Value,
            3.0 * Tnk.Tank_Area (T).Value,
            1.0E3 * Epsilon),
         "fill time");
   end Tank_Properties;
   procedure Run is
   begin
      --  Given fixture rows, when replayed, then bounds and errors match.
      Assert
        (Replay (Table, "pump_curve_one_point", Evaluate_Pump'Access) > 0,
         "one point rows");
      Assert
        (Replay (Table, "pump_curve_three_points", Evaluate_Pump'Access) > 0,
         "three point rows");
      Assert
        (Replay (Table, "pump_gain", Evaluate_Pump'Access) > 0, "gain rows");
      Assert
        (Replay (Table, "tank_area", Evaluate_Tank'Access) > 0, "area rows");
      Assert
        (Replay (Table, "tank_volume", Evaluate_Tank'Access) > 0,
         "volume rows");
      Assert
        (Replay (Table, "tank_step", Evaluate_Tank'Access) > 0, "step rows");
      Assert
        (Replay (Table, "pattern_factor", Evaluate_Pattern'Access) > 0,
         "pattern rows");
      Pump_Errors;
      Pump_Properties;
      Tank_Properties;
   end Run;
end Pump_Tank_Checks;
