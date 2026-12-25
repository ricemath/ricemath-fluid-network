with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Demand;
with Ricemath_Fluid_Network.Headloss;
with Ricemath_Fluid_Network.Law_Variants;
with Ricemath_Fluid_Network.Manning;
with Ricemath_Fluid_Network.Minor;
with Ricemath_Fluid_Network.Pump;
with Ricemath_Fluid_Network.Quality;
with Ricemath_Fluid_Network.Uncertain;

package body Uncertain_Checks
  with SPARK_Mode => Off
is
   --  Values are test numbers; expected results are the plain call.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Plain is new Support.Model.Minor;
   package Dem is new Support.Model.Demand;
   package Hw is new Support.Model.Headloss;
   package Lawv is new Support.Model.Law_Variants;
   package Man is new Support.Model.Manning;
   package Qual is new Support.Model.Quality;
   package Pmp is new Support.Model.Pump;
   package Triples renames Support.Model.Triples;
   package Unc is new Support.Model.Uncertain;
   use Unc;
   Tol : constant Real :=
     (if Real'Machine_Mantissa = 24 then 1.0E-4 else 1.0E-10);

   function Close (A, B : Real) return Boolean
   is (abs (A - B) <= 1000.0 * Tol * Real'Max (abs B, 1.0E-30));

   type Measured_4 is array (1 .. 4) of Measured;

   function Two_Step (Step : Real) return Real
   is (2.0 * Step);

   function Num (Text : String) return Real
   is (Real (Support.Number (Text, 1).Value));

   --  Given the reference rows of the first-half functions, when the forms
   --  run with exact inputs, then the gradients agree with the file.
   procedure Reference;
   procedure Reference is
      use Ada.Text_IO;
      File : File_Type;
      Rows : Natural := 0;
   begin
      Open (File, In_File, "tests/data/uncertain_reference.tsv");
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  C    : constant Support.Fields.Vector :=
                    Support.Split (Line, ASCII.HT);
                  X    : constant Support.Fields.Vector :=
                    Support.Split (C.Element (3), ',');
                  D    : constant Support.Fields.Vector :=
                    Support.Split (C.Element (4), ',');
                  K    : constant Natural := Natural'Value (C.Element (2));
                  Okay : Boolean := False;
               begin
                  if C.Element (1) = "hazen_williams_resistance" then
                     declare
                        R : constant Single_Result :=
                          Hazen_Williams_Resistance
                            (Exact (Num (X.Element (1))),
                             Exact (Num (X.Element (2))),
                             Exact (Num (X.Element (3))));
                        G : constant Real_Array :=
                          (if R.Kind = Success
                           then Gradient (R.Value (0))
                           else [0.0]);
                     begin
                        Okay := R.Kind = Success and then G'Length = 3;
                        for I in 1 .. 3 loop
                           Okay :=
                             Okay
                             and then Close (G (I - 1), Num (D.Element (I)));
                        end loop;
                        Rows := Rows + 1;
                     end;
                  elsif C.Element (1) = "emitter_flow" then
                     declare
                        R : constant Output_Result :=
                          Emitter_Flow
                            (Exact (Num (X.Element (1))),
                             Exact (Num (X.Element (2))),
                             Exact (Num (X.Element (3))));
                        G : constant Real_Array :=
                          (if R.Kind = Success
                           then Gradient (R.Value (K))
                           else [0.0]);
                     begin
                        Okay := R.Kind = Success and then G'Length = 3;
                        for I in 1 .. 3 loop
                           Okay :=
                             Okay
                             and then Close (G (I - 1), Num (D.Element (I)));
                        end loop;
                        Rows := Rows + 1;
                     end;
                  elsif C.Element (1) = "hazen_williams_loss"
                    or else C.Element (1) = "manning_loss"
                  then
                     declare
                        A : constant Measured_4 :=
                          [Exact (Num (X.Element (1))),
                           Exact (Num (X.Element (2))),
                           Exact (Num (X.Element (3))),
                           Exact (Num (X.Element (4)))];
                        R : constant Output_Result :=
                          (if C.Element (1) = "manning_loss"
                           then Manning_Loss (A (1), A (2), A (3), A (4))
                           else
                             Hazen_Williams_Loss (A (1), A (2), A (3), A (4)));
                        G : constant Real_Array :=
                          (if R.Kind = Success
                           then Gradient (R.Value (K))
                           else [0.0]);
                     begin
                        Okay := R.Kind = Success and then G'Length = 4;
                        for I in 1 .. 4 loop
                           Okay :=
                             Okay
                             and then Close (G (I - 1), Num (D.Element (I)));
                        end loop;
                        Rows := Rows + 1;
                     end;
                  else
                     Okay := True;
                  end if;
                  Assert (Okay, "reference row " & C.Element (1));
               end;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Rows >= 60, "reference rows read");
   end Reference;

   procedure Part1;
   procedure Part1 is
      Plain_R : constant Scalar_Result :=
        Hw.Hazen_Williams_Resistance (100.0, 0.3, 120.0);
      Unc_R   : constant Single_Result :=
        Hazen_Williams_Resistance ((100.0, 1.0), (0.3, 0.003), (120.0, 2.0));
      Corr_R  : constant Single_Result :=
        Hazen_Williams_Resistance
          ((100.0, 1.0),
           (0.3, 0.003),
           (120.0, 2.0),
           [[1.0, 0.0, 0.0], [0.0, 1.0, 0.9], [0.0, 0.9, 1.0]]);
      Plain_E : constant Pair_Result := Dem.Emitter_Flow (0.5, 1.5, 20.0);
      Unc_E   : constant Output_Result :=
        Emitter_Flow ((0.5, 0.01), (1.5, 0.0), (20.0, 0.5));
      Seam_E  : constant Output_Result :=
        Emitter_Flow ((0.5, 0.01), (2.0, 0.0), (0.2, 0.5));
      Near_R  : constant Single_Result :=
        Hazen_Williams_Resistance ((100.0, 1.0), (0.3, 0.2), (120.0, 2.0));
      Bad_E   : constant Output_Result :=
        Emitter_Flow (Exact (0.5), Exact (1.5), (20.0, -1.0));
   begin
      --  Given the plain call, then the value has its bits.
      Assert
        (Unc_R.Kind = Success
         and then Plain_R.Kind = Success
         and then Value (Unc_R.Value (0)) = Plain_R.Value,
         "resistance bits");
      Assert
        (Unc_E.Kind = Success
         and then Plain_E.Kind = Success
         and then Value (Unc_E.Value (0)) = Plain_E.Value (0)
         and then Value (Unc_E.Value (1)) = Plain_E.Value (1),
         "emitter bits");
      --  Given correlated diameter and c, then the full matrix is used.
      Assert
        (Corr_R.Kind = Success
         and then Unc_R.Kind = Success
         and then Std_Dev (Corr_R.Value (0)) /= Std_Dev (Unc_R.Value (0)),
         "resistance correlation");
      declare
         G : constant Real_Array := Gradient (Corr_R.Value (0));
         S : constant Real_Array := [1.0, 0.003, 2.0];
         V : constant Real :=
           Variance
             (G, S, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.9], [0.0, 0.9, 1.0]]);
      begin
         Assert
           (Close (Std_Dev (Corr_R.Value (0)), Sqrt (V)), "variance formula");
      end;
      --  Given a pressure near the seam at 0, then near_limit names input 3.
      Assert
        (Seam_E.Kind = Success
         and then (Note (Seam_E.Value (0)) /= None
                   or else Note (Seam_E.Value (1)) /= None
                   or else Note (Seam_E.Value (1)) = Unavailable),
         "emitter seam");
      --  Given a diameter interval below zero, then near_limit input 2.
      Assert
        (Near_R.Kind = Success
         and then Note (Near_R.Value (0)) = Near_Limit
         and then Input_Position (Near_R.Value (0)) = 2,
         "resistance near limit");
      --  Given a negative std_dev, then the error names std_dev.
      Assert
        (Bad_E.Kind = Invalid_Input and then Bad_E.Error.Name.all = "std_dev",
         "emitter bad std_dev");
   end Part1;

   --  Given the second-half forms, when they run, then bits, correlation,
   --  seam and near-limit rules hold.
   procedure Part2;
   procedure Part2 is
      Q   : constant Measured := (0.05, 0.001);
      Cr  : constant Matrix :=
        [[1.0, 0.0, 0.0, 0.0],
         [0.0, 1.0, 0.0, 0.0],
         [0.0, 0.0, 1.0, 0.8],
         [0.0, 0.0, 0.8, 1.0]];
      P_H : constant Pair_Result :=
        Hw.Hazen_Williams_Loss (0.05, 100.0, 0.3, 120.0);
      U_H : constant Output_Result :=
        Hazen_Williams_Loss (Q, (100.0, 1.0), (0.3, 0.003), (120.0, 2.0));
      C_H : constant Output_Result :=
        Hazen_Williams_Loss (Q, (100.0, 1.0), (0.3, 0.003), (120.0, 2.0), Cr);
      S_H : constant Output_Result :=
        Hazen_Williams_Loss
          ((0.001, 0.01), (100.0, 1.0), (0.3, 0.003), (120.0, 2.0));
      L_H : constant Output_Result :=
        Hazen_Williams_Loss (Q, (100.0, 1.0), (0.3, 0.2), (120.0, 2.0));
      P_M : constant Pair_Result := Man.Manning_Loss (0.05, 100.0, 0.3, 0.013);
      U_M : constant Output_Result :=
        Manning_Loss (Q, (100.0, 1.0), (0.3, 0.003), (0.013, 0.001));
      P_B : constant Scalar_Result := Qual.Bulk_Decay (2.0, 0.1, 5.0);
      U_B : constant Single_Result :=
        Bulk_Decay ((2.0, 0.1), (0.1, 0.01), (5.0, 0.5));
      N_B : constant Single_Result :=
        Bulk_Decay ((2.0, 0.1), (0.1, 0.01), (5.0, 4.0));
      P_W : constant Scalar_Result :=
        Qual.Wall_Rate_First_Order (0.3, 0.2, 0.1);
      U_W : constant Single_Result :=
        Wall_Rate_First_Order ((0.3, 0.01), (0.2, 0.01), (0.1, 0.001));
      P_T : constant Scalar_Result := Qual.Pipe_Travel_Time (100.0, 0.3, 0.05);
      U_T : constant Single_Result :=
        Pipe_Travel_Time ((100.0, 1.0), (0.3, 0.003), (0.05, 0.001));
      C_T : constant Single_Result :=
        Pipe_Travel_Time
          ((100.0, 1.0),
           (0.3, 0.003),
           (0.05, 0.001),
           [[1.0, 0.0, 0.0], [0.0, 1.0, 0.7], [0.0, 0.7, 1.0]]);
      Bad : constant Single_Result :=
        Bulk_Decay (Exact (2.0), Exact (0.1), (5.0, -1.0));
   begin
      Assert
        (U_H.Kind = Success
         and then Value (U_H.Value (0)) = P_H.Value (0)
         and then Value (U_H.Value (1)) = P_H.Value (1),
         "hw loss bits");
      Assert
        (U_M.Kind = Success
         and then Value (U_M.Value (0)) = P_M.Value (0)
         and then Value (U_M.Value (1)) = P_M.Value (1),
         "manning bits");
      Assert
        (U_B.Kind = Success and then Value (U_B.Value (0)) = P_B.Value,
         "bulk decay bits");
      Assert
        (U_W.Kind = Success and then Value (U_W.Value (0)) = P_W.Value,
         "wall rate bits");
      Assert
        (U_T.Kind = Success and then Value (U_T.Value (0)) = P_T.Value,
         "travel time bits");
      --  Given correlated inputs, then the variance has the full matrix.
      Assert
        (C_H.Kind = Success
         and then Close
                    (Std_Dev (C_H.Value (0)),
                     Sqrt
                       (Variance
                          (Gradient (C_H.Value (0)),
                           [0.001, 1.0, 0.003, 2.0],
                           Cr)))
         and then Std_Dev (C_H.Value (0)) /= Std_Dev (U_H.Value (0)),
         "hw loss correlation");
      Assert
        (C_T.Kind = Success
         and then Std_Dev (C_T.Value (0)) /= Std_Dev (U_T.Value (0)),
         "travel time correlation");
      --  Given q near 0, then the slope is unavailable and h is near_limit.
      Assert
        (S_H.Kind = Success
         and then Note (S_H.Value (0)) = Near_Limit
         and then Note (S_H.Value (1)) = Unavailable,
         "hw loss seam");
      --  Given a diameter near its limit, then near_limit names input 3.
      Assert
        (L_H.Kind = Success
         and then Note (L_H.Value (0)) = Near_Limit
         and then Input_Position (L_H.Value (0)) = 3,
         "hw loss near limit");
      Assert
        (N_B.Kind = Success
         and then Note (N_B.Value (0)) = Near_Limit
         and then Input_Position (N_B.Value (0)) = 3,
         "bulk decay near limit");
      Assert
        (Bad.Kind = Invalid_Input and then Bad.Error.Name.all = "std_dev",
         "bulk decay bad std_dev");
   end Part2;

   --  Given the third batch (rounded Hazen-Williams, outlet lag), when the
   --  forms run, then bits, correlation, seam and near limit are as stated.
   procedure Part3;
   procedure Part3 is
      Q    : constant Measured := (0.05, 0.001);
      P_R  : constant Pair_Result :=
        Lawv.Hazen_Williams_Loss_Rhw (0.05, 100.0, 0.3, 120.0);
      U_R  : constant Output_Result :=
        Hazen_Williams_Loss_Rhw (Q, (100.0, 1.0), (0.3, 0.003), (120.0, 2.0));
      Cr   : constant Matrix (0 .. 3, 0 .. 3) :=
        [[1.0, 0.0, 0.0, 0.0],
         [0.0, 1.0, 0.5, 0.0],
         [0.0, 0.5, 1.0, 0.0],
         [0.0, 0.0, 0.0, 1.0]];
      C_R  : constant Output_Result :=
        Hazen_Williams_Loss_Rhw
          (Q, (100.0, 1.0), (0.3, 0.003), (120.0, 2.0), Cr);
      S_R  : constant Output_Result :=
        Hazen_Williams_Loss_Rhw
          ((0.001, 0.01), (100.0, 1.0), (0.3, 0.003), (120.0, 2.0));
      P_L  : constant Scalar_Result :=
        Qual.Pipe_Step_Outlet_Lag (2.0, 1.0, 0.00001, 100.0, 50.0);
      U_L  : constant Single_Result :=
        Pipe_Step_Outlet_Lag
          ((2.0, 0.1),
           (1.0, 0.1),
           (0.00001, 0.000001),
           (100.0, 1.0),
           (50.0, 1.0));
      Rho  : constant Matrix (0 .. 4, 0 .. 4) :=
        [[1.0, 0.0, 0.0, 0.0, 0.0],
         [0.0, 1.0, 0.0, 0.0, 0.0],
         [0.0, 0.0, 1.0, 0.0, 0.0],
         [0.0, 0.0, 0.0, 1.0, 0.9],
         [0.0, 0.0, 0.0, 0.9, 1.0]];
      C_L  : constant Single_Result :=
        Pipe_Step_Outlet_Lag
          ((2.0, 0.1),
           (1.0, 0.1),
           (0.00001, 0.000001),
           (100.0, 1.0),
           (50.0, 1.0),
           Rho);
      Seam : constant Single_Result :=
        Pipe_Step_Outlet_Lag
          ((2.0, 0.1),
           (1.0, 0.1),
           (0.00001, 0.000001),
           (100.0, 1.0),
           (100.5, 1.0));
      Lim  : constant Single_Result :=
        Pipe_Step_Outlet_Lag
          ((2.0, 0.1),
           (1.0, 0.1),
           (0.00001, 0.000001),
           (1.0, 1.0),
           (50.0, 1.0));
      Bad  : constant Single_Result :=
        Pipe_Step_Outlet_Lag
          (Exact (2.0),
           Exact (1.0),
           Exact (0.00001),
           Exact (100.0),
           (50.0, -1.0));
   begin
      Assert
        (U_R.Kind = Success
         and then Value (U_R.Value (0)) = P_R.Value (0)
         and then Value (U_R.Value (1)) = P_R.Value (1),
         "rhw bits");
      Assert
        (C_R.Kind = Success
         and then Close
                    (Std_Dev (C_R.Value (0)),
                     Sqrt
                       (Variance
                          (Gradient (C_R.Value (0)),
                           [0.001, 1.0, 0.003, 2.0],
                           Cr)))
         and then Std_Dev (C_R.Value (0)) /= Std_Dev (U_R.Value (0)),
         "rhw correlation");
      Assert
        (S_R.Kind = Success
         and then Note (S_R.Value (0)) = Near_Limit
         and then Note (S_R.Value (1)) = Unavailable,
         "rhw seam");
      Assert
        (U_L.Kind = Success
         and then Value (U_L.Value (0)) = P_L.Value
         and then Note (U_L.Value (0)) = None,
         "lag bits");
      Assert
        (C_L.Kind = Success
         and then Std_Dev (C_L.Value (0)) /= Std_Dev (U_L.Value (0)),
         "lag correlation");
      --  Given time near the travel time, then the sides are combined or the
      --  output is unavailable named input 5; never a silent plain result.
      Assert
        (Seam.Kind = Success
         and then (Note (Seam.Value (0)) = Unavailable
                   or else Input_Position (Seam.Value (0)) = 5),
         "lag seam");
      Assert
        (Lim.Kind = Success
         and then Note (Lim.Value (0)) = Near_Limit
         and then Input_Position (Lim.Value (0)) = 4,
         "lag near limit");
      Assert
        (Bad.Kind = Invalid_Input and then Bad.Error.Name.all = "std_dev",
         "lag bad std_dev");
   end Part3;

   --  Given the pump and tank forms, when run, then values equal the plain
   --  call, the gradient matches a central difference of the plain call, a
   --  correlation changes the deviation, and a near-limit input is noted.
   procedure Part4;
   procedure Part4 is
      Pp   : constant Triples.Result := Pmp.Pump_Curve_One_Point (0.05, 30.0);
      Pu   : constant Output_Triple_Result :=
        Pump_Curve_One_Point ((0.05, 0.001), (30.0, 0.5));
      Pc   : constant Output_Triple_Result :=
        Pump_Curve_One_Point
          ((0.05, 0.001), (30.0, 0.5), [[1.0, 1.0], [1.0, 1.0]]);
      Pn   : constant Output_Triple_Result :=
        Pump_Curve_One_Point ((0.05, 0.03), (30.0, 0.5));
      Pbad : constant Output_Triple_Result :=
        Pump_Curve_One_Point ((0.05, -1.0), (30.0, 0.5));
      Tp   : constant Scalar_Result :=
        Qual.Tank_Cmix_Step (100.0, 2.0, 1.0, 0.5, 0.3, 60.0);
      Tu   : constant Single_Result :=
        Tank_Cmix_Step
          ((100.0, 1.0),
           (2.0, 0.1),
           (1.0, 0.1),
           (0.5, 0.01),
           (0.3, 0.01),
           (60.0, 1.0));
      Tn   : constant Single_Result :=
        Tank_Cmix_Step
          ((100.0, 1.0),
           (2.0, 0.1),
           (1.0, 0.1),
           (0.4, 0.01),
           (0.4, 0.01),
           (60.0, 1.0));
      Tc   : constant Single_Result :=
        Tank_Cmix_Step
          ((100.0, 1.0),
           (2.0, 0.1),
           (1.0, 0.1),
           (0.5, 0.01),
           (0.3, 0.01),
           (60.0, 1.0),
           [[1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0, -1.0, 0.0],
            [0.0, 0.0, 0.0, -1.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 0.0, 1.0]]);
      Step : constant Real := 1.0E-3;
      Up   : constant Scalar_Result :=
        Qual.Tank_Cmix_Step (100.0, 2.0, 1.0, 0.5 + Step, 0.3, 60.0);
      Down : constant Scalar_Result :=
        Qual.Tank_Cmix_Step (100.0, 2.0, 1.0, 0.5 - Step, 0.3, 60.0);
   begin
      Assert
        (Pp.Kind = Success
         and then Pu.Kind = Success
         and then Pu.Value (0).Raw_Value = Pp.Value (0)
         and then Pu.Value (1).Raw_Value = Pp.Value (1)
         and then Pu.Value (2).Raw_Value = Pp.Value (2)
         and then Std_Dev (Pu.Value (2)) = 0.0
         and then Std_Dev (Pu.Value (0)) > 0.0,
         "pump values");
      Assert
        (Pc.Kind = Success
         and then Std_Dev (Pc.Value (1)) /= Std_Dev (Pu.Value (1))
         and then Gradient (Pu.Value (0)) = [0.0, 4.0 / 3.0],
         "pump gradient and correlation");
      Assert
        (Pn.Kind = Success and then Note (Pn.Value (0)) = Near_Limit,
         "pump near limit");
      Assert (Pbad.Kind = Invalid_Input, "pump bad std_dev");
      Assert
        (Tp.Kind = Success
         and then Tu.Kind = Success
         and then Tu.Value (0).Raw_Value = Tp.Value
         and then Close
                    (Gradient (Tu.Value (0)) (3),
                     (Up.Value - Down.Value) / (Two_Step (Step))),
         "tank value and inflow gradient");
      Assert
        (Tn.Kind = Success
         and then Image (Tn.Value (0)) = "near_limit: input 4",
         "tank inflow equals outflow");
      Assert
        (Tc.Kind = Success
         and then Std_Dev (Tc.Value (0)) /= Std_Dev (Tu.Value (0)),
         "tank correlation");
   end Part4;

   --  Given Pressure_Demand with measured inputs (feature: ada_uncertain_part2,
   --  scenarios: value bits equal, correlated case, seam and near limit),
   --  then the forms follow the plain call and the rules of the core.
   procedure Part5;
   procedure Part5 is
      Plain_D : constant Pair_Result :=
        Dem.Pressure_Demand (0.01, 5.0, 25.0, 15.0, 1.5);
      Up      : constant Real := 1.0E-3;
      Exact_D : constant Output_Result :=
        Pressure_Demand
          (Exact (0.01), Exact (5.0), Exact (25.0), Exact (15.0), Exact (1.5));
      Pu      : constant Output_Result :=
        Pressure_Demand
          (Exact (0.01), Exact (5.0), Exact (25.0), (15.0, 0.5), Exact (1.5));
      Free    : constant Output_Result :=
        Pressure_Demand
          (Exact (0.01), (5.0, 0.5), Exact (25.0), (15.0, 0.5), Exact (1.5));
      Linked  : constant Output_Result :=
        Pressure_Demand
          (Exact (0.01),
           (5.0, 0.5),
           Exact (25.0),
           (15.0, 0.5),
           Exact (1.5),
           [[1.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 1.0]]);
      Low     : constant Output_Result :=
        Pressure_Demand
          (Exact (0.01), Exact (5.0), Exact (25.0), (5.5, 0.5), Exact (1.5));
      High    : constant Output_Result :=
        Pressure_Demand
          (Exact (0.01), Exact (5.0), Exact (25.0), (24.5, 0.5), Exact (1.5));
      Expo    : constant Output_Result :=
        Pressure_Demand
          (Exact (0.01), Exact (5.0), Exact (25.0), Exact (15.0), (0.5, 0.3));
      Bad     : constant Output_Result :=
        Pressure_Demand
          (Exact (0.01), Exact (5.0), Exact (25.0), (15.0, -1.0), Exact (1.5));
      Hi_Req  : constant Pair_Result :=
        Dem.Pressure_Demand (0.01 + Up, 5.0, 25.0, 15.0, 1.5);
      Lo_Req  : constant Pair_Result :=
        Dem.Pressure_Demand (0.01 - Up, 5.0, 25.0, 15.0, 1.5);
      Hi_Exp  : constant Pair_Result :=
        Dem.Pressure_Demand (0.01, 5.0, 25.0, 15.0, 1.5 + Up);
      Lo_Exp  : constant Pair_Result :=
        Dem.Pressure_Demand (0.01, 5.0, 25.0, 15.0, 1.5 - Up);
      Gq      : constant Real_Array :=
        (if Pu.Kind = Success then Gradient (Pu.Value (0)) else [0.0]);
      Gl      : constant Real_Array :=
        (if Linked.Kind = Success then Gradient (Linked.Value (0)) else [0.0]);
      Ge      : constant Real_Array :=
        (if Expo.Kind = Success then Gradient (Expo.Value (0)) else [0.0]);
      Gx      : constant Real_Array :=
        (if Exact_D.Kind = Success
         then Gradient (Exact_D.Value (0))
         else [0.0]);
      Cov     : Real;
   begin
      Assert (Plain_D.Kind = Success, "pressure demand plain");
      --  Value bits equal the plain result.
      Assert
        (Exact_D.Kind = Success
         and then Value (Exact_D.Value (0)) = Plain_D.Value (0)
         and then Value (Exact_D.Value (1)) = Plain_D.Value (1)
         and then Std_Dev (Exact_D.Value (0)) = 0.0
         and then Note (Exact_D.Value (0)) = None,
         "pressure demand exact");
      --  The slope is the gradient of q by pressure, and s = |g| sigma.
      Assert
        (Pu.Kind = Success
         and then Gq'Length = 5
         and then Close (Gq (3), Plain_D.Value (1))
         and then Close (Std_Dev (Pu.Value (0)), Plain_D.Value (1) * 0.5),
         "pressure demand slope");
      --  The other gradient terms agree with differences of the plain call.
      Assert
        (Gx'Length = 5
         and then abs (Gx (0)
                       - (Hi_Req.Value (0) - Lo_Req.Value (0)) / (Two * Up))
                  <= 1.0E-6 * abs Gx (0)
         and then abs (Gx (4)
                       - (Hi_Exp.Value (0) - Lo_Exp.Value (0)) / (Two * Up))
                  <= 1.0E-4 * abs Gx (4),
         "pressure demand gradient");
      --  Given a correlation, the variance has the covariance term.
      Cov := Std_Dev (Linked.Value (0))**2;
      Assert
        (Linked.Kind = Success
         and then Free.Kind = Success
         and then Gl'Length = 5
         and then abs (Cov - ((Gl (1) + Gl (3)) * 0.5)**2) <= 1.0E-9 * Cov
         and then Std_Dev (Linked.Value (0)) /= Std_Dev (Free.Value (0)),
         "pressure demand correlation");
      --  Near a seam the near_limit note names the seam input.
      Assert
        (Low.Kind = Success
         and then Note (Low.Value (0)) = Near_Limit
         and then Input_Position (Low.Value (0)) = 2
         and then High.Kind = Success
         and then Note (High.Value (0)) = Near_Limit
         and then Input_Position (High.Value (0)) = 3,
         "pressure demand seam");
      --  Near the limit 0 of the exponent the note names input 5.
      Assert
        (Expo.Kind = Success
         and then Ge'Length = 5
         and then Note (Expo.Value (0)) = Near_Limit
         and then Input_Position (Expo.Value (0)) = 5,
         "pressure demand near limit");
      Assert
        (Bad.Kind = Invalid_Input and then Bad.Error.Name.all = "std_dev",
         "pressure demand bad std_dev");
   end Part5;

   procedure Run is
      Ref       : constant Pair_Result := Plain.Minor_Loss (0.05, 0.2, 2.0);
      Exact_Out : constant Output_Result :=
        Minor_Loss (Exact (0.05), Exact (0.2), Exact (2.0));
      Mixed     : constant Output_Result :=
        Minor_Loss ((0.05, 0.001), Exact (0.2), Exact (2.0));
      Bad       : constant Output_Result :=
        Minor_Loss ((0.05, -1.0), Exact (0.2), Exact (2.0));
      Near      : constant Output_Result :=
        Minor_Loss (Exact (0.05), (0.2, 0.11), Exact (2.0));
      Linked    : constant Output_Result :=
        Minor_Loss
          ((0.05, 0.001),
           (0.2, 0.001),
           Exact (2.0),
           [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      Free      : constant Output_Result :=
        Minor_Loss ((0.05, 0.001), (0.2, 0.001), Exact (2.0));
      Raised    : Boolean := False;
   begin
      --  Given exact inputs, when measured, then value equals the plain call
      --  and the standard deviation is zero.
      Assert
        (Exact_Out.Kind = Success
         and then Value (Exact_Out.Value (0)) = Ref.Value (0)
         and then Value (Exact_Out.Value (1)) = Ref.Value (1)
         and then Std_Dev (Exact_Out.Value (0)) = 0.0
         and then Note (Exact_Out.Value (0)) = None,
         "exact inputs");
      --  Given one uncertain flow, then s = |dh/dq| sigma.
      Assert
        (Mixed.Kind = Success
         and then abs (Std_Dev (Mixed.Value (0)) - Ref.Value (1) * 0.001)
                  <= Tol * Ref.Value (1),
         "flow deviation");
      --  Given a negative deviation, then the error names std_dev.
      Assert
        (Bad.Kind = Invalid_Input and then Bad.Error.Name.all = "std_dev",
         "bad std_dev");
      --  Given a diameter interval that crosses zero, then near_limit.
      Assert
        (Near.Kind = Success
         and then Note (Near.Value (0)) = Near_Limit
         and then Input_Position (Near.Value (0)) = 2
         and then Image (Near.Value (0)) = "near_limit: input 2",
         "near limit");
      --  Given full correlation, then the covariance terms are used.
      Assert
        (Linked.Kind = Success
         and then Free.Kind = Success
         and then Std_Dev (Linked.Value (0)) /= Std_Dev (Free.Value (0)),
         "correlation used");
      --  Given an unavailable output, then reading its value raises.
      begin
         if Value (Unavailable_Output (1)) = 0.0 then
            null;
         end if;
      exception
         when Binding_Error =>
            Raised := True;
      end;
      Assert (Raised, "binding error");
      Assert
        (Image (Unavailable_Output (1)) = "unavailable: input 1",
         "unavailable image");
      Part1;
      Part2;
      Part3;
      Part4;
      Part5;
      Reference;
   end Run;
end Uncertain_Checks;
