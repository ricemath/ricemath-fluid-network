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

   Checked : Natural := 0;
   function Twice (X : Real) return Real
   is (X + X);
   Inf     : constant Real := Twice (Real'Last);
   Nan     : constant Real := Inf - Inf;

   procedure Near (Item : Scalar_Result; Want : Real);
   procedure Near (Item : Scalar_Result; Want : Real) is
   begin
      Checked := Checked + 1;
      Assert (Item.Kind = Success, "success expected");
      Assert
        (abs (Item.Value - Want)
         <= 64.0 * Real'Model_Epsilon * Real'Max (abs Want, 1.0),
         "closed form, check"
         & Natural'Image (Checked)
         & " got"
         & Real'Image (Item.Value)
         & " want"
         & Real'Image (Want));
   end Near;

   --  Time is checked only when an event is expected.
   procedure Event (Item : E.Event_Result; Found : Boolean; Time : Real);
   procedure Event (Item : E.Event_Result; Found : Boolean; Time : Real) is
   begin
      Assert (Item.Kind = Success, "success expected");
      Assert (Item.Value.Found = Found, "event presence");
      if Found then
         Near ((Success, Item.Value.Time), Time);
      end if;
   end Event;

   procedure Reactions;
   procedure Reactions is
      Flows : constant Real_Array := [1.0, 3.0];
      Concs : constant Real_Array := [2.0, 6.0];
   begin
      Near (Q.Bulk_Decay (8.0, 0.5, 2.0), 8.0 * Exp (-1.0));
      Near (Q.Wall_Rate_First_Order (1.0, 1.0, 1.0), 1.0);
      Near (Q.Node_Mix (Flows, Concs), 5.0);
      Near (Q.Pipe_Travel_Time (4.0, 2.0, 1.0), 4.0 * Pi);
      Near
        (Q.Pipe_Step_Outlet_Lag (4.0, 9.0, 0.5, 10.0, 2.0), 4.0 * Exp (-1.0));
      Near
        (Q.Pipe_Step_Outlet_Lag (4.0, 9.0, 0.5, 10.0, 12.0), 9.0 * Exp (-5.0));
   end Reactions;

   procedure Tanks;
   procedure Tanks is
      Volumes : constant Real_Array := [1.0, 2.0, 3.0];
      Concs   : constant Real_Array := [10.0, 20.0, 30.0];
   begin
      Near
        (Q.Tank_Cmix_Step (10.0, 8.0, 0.0, 2.0, 2.0, 5.0), 8.0 * Exp (-1.0));
      Near (Q.Tank_Cmix_Step (10.0, 8.0, 3.0, 0.0, 2.0, 1.0), 8.0);
      --  Draw 2.0 from the oldest water: all of segment 1, then the rest
      --  from segment 2 (the first value was wrong; the Rust test gives the
      --  same mass-weighted mean).
      Near
        (Q.Tank_Fifo_Outflow (Volumes, Concs, 2.0),
         (Volumes (0) * Concs (0) + (2.0 - Volumes (0)) * Concs (1)) / 2.0);
      Near (Q.Tank_Lifo_Outflow (Volumes, Concs, 2.0), 30.0);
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
      Event (E.Tank_Event_Time_Lin (Item, 1.0, 3.0, 2.0), True, Pi);
      Event (E.Tank_Event_Time_Lin (Item, 1.0, 3.0, -2.0), False, 0.0);
      Event (E.Curve_Tank_Event_Time_Lin (Curve, 1.0, 3.0, 2.0), True, 3.0);
      Near (E.Event_Step (5.0, (True, 2.0)), 2.0);
      declare
         Bad_Times : constant Real_Array := [-1.0, Nan, Inf, -Inf];
      begin
         for Bad_Time of Bad_Times loop
            declare
               Result : constant Scalar_Result :=
                 E.Event_Step (5.0, (True, Bad_Time));
            begin
               Assert
                 (Result.Kind = Invalid_Input
                  and then Result.Error.Name.all = "event",
                  "bad event time names event");
            end;
         end loop;
      end;
   end Events;

   procedure Run is
   begin
      Reactions;
      Tanks;
      Events;
   end Run;
end Quality_Checks;
