with AUnit.Assertions;
with Ricemath_Fluid_Network;
with Ricemath_Fluid_Network.Quality;
with Ricemath_Fluid_Network.Tank_Event;

package body Quality_Checks
  with SPARK_Mode => Off
is
   --  Results are compared with closed forms of the Rust module tests.
   pragma Validity_Checks (Off);
   package Model is new Ricemath_Fluid_Network (Real);
   use Model;
   use Model.Errors;
   use AUnit.Assertions;
   package Q is new Model.Quality;
   package E is new Model.Tank_Event;

   function Twice (X : Real) return Real
   is (X + X);
   Inf : constant Real := Twice (Real'Last);
   Nan : constant Real := Inf - Inf;

   procedure Close (Got, Want : Real);
   procedure Close (Got, Want : Real) is
   begin
      Assert
        (abs (Got - Want)
         <= 64.0 * Real'Model_Epsilon * Real'Max (abs Want, 1.0),
         "closed form");
   end Close;

   procedure Near (Item : Scalar_Result; Want : Real);
   procedure Near (Item : Scalar_Result; Want : Real) is
   begin
      Assert (Item.Kind = Success, "success expected");
      Close (Item.Value, Want);
   end Near;

   procedure Bad (Item : Scalar_Result; Name : String);
   procedure Bad (Item : Scalar_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "invalid argument: " & Name);
   end Bad;

   procedure Found (Item : E.Event_Result; Want : Real);
   procedure Found (Item : E.Event_Result; Want : Real) is
   begin
      Assert (Item.Kind = Success, "success expected");
      Assert (Item.Value.Found, "event expected");
      Close (Item.Value.Time, Want);
   end Found;

   procedure Absent (Item : E.Event_Result);
   procedure Absent (Item : E.Event_Result) is
   begin
      Assert (Item.Kind = Success, "success expected");
      Assert (not Item.Value.Found, "no event expected");
   end Absent;

   procedure Reactions;
   procedure Reactions is
      Flows : constant Real_Array := [1.0, 3.0];
      Concs : constant Real_Array := [2.0, 6.0];
   begin
      --  Given c0, k, t, then c = c0 exp (-k t).
      Near (Q.Bulk_Decay (8.0, 0.0, 5.0), 8.0);
      Near (Q.Bulk_Decay (8.0, 1.0, 0.0), 8.0);
      Near (Q.Bulk_Decay (8.0, 0.5, 2.0), 8.0 * Exp (-1.0));
      Bad (Q.Bulk_Decay (-1.0, 0.0, 0.0), "c0");
      Bad (Q.Bulk_Decay (1.0, Nan, 0.0), "k");
      Bad (Q.Bulk_Decay (1.0, 0.0, -1.0), "time");
      --  Given kw, kf, radius, then k = 2 kw kf / (r (kw + kf)).
      Near (Q.Wall_Rate_First_Order (1.0, 1.0, 1.0), 1.0);
      Bad (Q.Wall_Rate_First_Order (-1.0, 1.0, 1.0), "kw");
      Bad (Q.Wall_Rate_First_Order (1.0, 0.0, 1.0), "kf");
      Bad (Q.Wall_Rate_First_Order (1.0, 1.0, 0.0), "radius");
      --  Given two inflows, then the mean is flow weighted.
      Near (Q.Node_Mix (Flows, Concs), 5.0);
      Bad (Q.Node_Mix (Flows, [2.0]), "flows");
      Bad (Q.Node_Mix ([0.0, 0.0], Concs), "total inflow");
      Bad (Q.Node_Mix ([-1.0, 1.0], Concs), "flow");
      Bad (Q.Node_Mix (Flows, [-1.0, 1.0]), "conc");
      --  Given a pipe, then t = length area / flow.
      Near (Q.Pipe_Travel_Time (4.0, 2.0, 1.0), 4.0 * Pi);
      Bad (Q.Pipe_Travel_Time (0.0, 1.0, 1.0), "length");
      Bad (Q.Pipe_Travel_Time (1.0, 0.0, 1.0), "diameter");
      Bad (Q.Pipe_Travel_Time (1.0, 1.0, 0.0), "flow");
      --  Given a step change, then the outlet holds old water until t.
      Near
        (Q.Pipe_Step_Outlet_Lag (4.0, 9.0, 0.5, 10.0, 2.0),
         4.0 * Exp (-1.0));
      Near
        (Q.Pipe_Step_Outlet_Lag (4.0, 9.0, 0.5, 10.0, 12.0),
         9.0 * Exp (-5.0));
      Bad (Q.Pipe_Step_Outlet_Lag (4.0, 9.0, 0.5, 0.0, 2.0), "travel_time");
      Bad (Q.Pipe_Step_Outlet_Lag (4.0, 9.0, 0.5, 1.0, -2.0), "time");
   end Reactions;

   procedure Tanks;
   procedure Tanks is
      Volumes : constant Real_Array := [1.0, 2.0, 3.0];
      Concs   : constant Real_Array := [10.0, 20.0, 30.0];
   begin
      --  Given equal flows, then conc follows exp (-in dt / v).
      Near
        (Q.Tank_Cmix_Step (10.0, 8.0, 0.0, 2.0, 2.0, 5.0), 8.0 * Exp (-1.0));
      --  Given no inflow, then the tank keeps its conc.
      Near (Q.Tank_Cmix_Step (10.0, 8.0, 3.0, 0.0, 2.0, 1.0), 8.0);
      --  Given inflow at c_in, then conc stays at c_in.
      Near (Q.Tank_Cmix_Step (10.0, 8.0, 8.0, 2.0, 1.0, 3.0), 8.0);
      Bad (Q.Tank_Cmix_Step (0.0, 1.0, 1.0, 1.0, 1.0, 1.0), "volume");
      Bad (Q.Tank_Cmix_Step (1.0, -1.0, 1.0, 1.0, 1.0, 1.0), "conc");
      Bad (Q.Tank_Cmix_Step (1.0, 1.0, -1.0, 1.0, 1.0, 1.0), "c_in");
      Bad (Q.Tank_Cmix_Step (1.0, 1.0, 1.0, -1.0, 1.0, 1.0), "inflow");
      Bad (Q.Tank_Cmix_Step (1.0, 1.0, 1.0, 1.0, -1.0, 1.0), "outflow");
      Bad (Q.Tank_Cmix_Step (1.0, 1.0, 1.0, 1.0, 1.0, -1.0), "dt");
      Bad (Q.Tank_Cmix_Step (1.0, 1.0, 1.0, 0.0, 2.0, 1.0), "end volume");
      --  Given segments, then FIFO draws the first and LIFO the last.
      Near (Q.Tank_Fifo_Outflow (Volumes, Concs, 2.0), 40.0 / 2.0);
      Near (Q.Tank_Lifo_Outflow (Volumes, Concs, 2.0), 60.0 / 2.0);
      Near (Q.Tank_Fifo_Outflow (Volumes, Concs, 6.0), 140.0 / 6.0);
      Bad (Q.Tank_Fifo_Outflow (Volumes, Concs, 7.0), "outflow volume");
      Bad (Q.Tank_Lifo_Outflow (Volumes, [1.0], 1.0), "volumes");
      Bad (Q.Tank_Lifo_Outflow (Volumes, Concs, 0.0), "outflow volume");
   end Tanks;

   procedure Events;
   procedure Events is
      Item  : constant Tank :=
        (Elevation  => 0.0,
         Init_Level => 1.0,
         Min_Level  => 0.0,
         Max_Level  => 10.0,
         Diameter   => 2.0);
      Curve : constant E.Curve := [[0.0, 0.0], [2.0, 4.0], [4.0, 12.0]];
   begin
      --  Given a cylinder, then t = area gap / inflow.
      Found (E.Tank_Event_Time_Lin (Item, 1.0, 3.0, 2.0), Pi);
      --  Given inflow away from the target or zero, then no event.
      Absent (E.Tank_Event_Time_Lin (Item, 1.0, 3.0, -2.0));
      Absent (E.Tank_Event_Time_Lin (Item, 1.0, 3.0, 0.0));
      Assert
        (E.Tank_Event_Time_Lin (Item, 1.0, 11.0, 1.0).Kind = Invalid_Input,
         "target out of range");
      Assert
        (E.Tank_Event_Time_Lin (Item, 1.0, 3.0, Nan).Kind = Invalid_Input,
         "inflow not finite");
      --  Given a curve, then t = volume gap / inflow, both ways.
      Found (E.Curve_Tank_Event_Time_Lin (Curve, 1.0, 3.0, 2.0), 3.0);
      Found (E.Curve_Tank_Event_Time_Lin (Curve, 3.0, 1.0, -2.0), 3.0);
      Assert
        (E.Curve_Tank_Event_Time_Lin (Curve, 3.0, 5.0, 1.0).Kind
         = Invalid_Input,
         "curve target out of range");
      --  Given an event before the step end, then the step is shortened.
      Near (E.Event_Step (5.0, (True, 2.0)), 2.0);
      Near (E.Event_Step (5.0, (True, 7.0)), 5.0);
      Near (E.Event_Step (5.0, (False, 0.0)), 5.0);
      Bad (E.Event_Step (0.0, (False, 0.0)), "dt");
   end Events;

   procedure Run is
   begin
      Reactions;
      Tanks;
      Events;
   end Run;
end Quality_Checks;
