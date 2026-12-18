generic
package Ricemath_Fluid_Network.Tank_Event with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust tank_event module (method LIN).
   --  Time in s, levels in m, flow in m^3/s.
   --  An optional time: Found is False when no event occurs in the flow
   --  direction (Time is then zero).
   type Event is record
      Found : Boolean;
      Time  : Real;
   end record;
   package Events is new Results (Event);
   subtype Event_Result is Events.Result;
   type Curve is array (Natural range <>) of Pair;
   --  t = (V (target) - V (level)) / inflow. Invalid_Input: the tank, level
   --  and target as Tank_Volume, then inflow (finite). No event when inflow
   --  is zero or points away from the target. No_Value: not finite.
   function Tank_Event_Time_Lin
     (Item : Tank; Level, Target, Inflow : Real) return Event_Result;
   --  The same on a volume curve of (level, volume) points.
   function Curve_Tank_Event_Time_Lin
     (Item : Curve; Level, Target, Inflow : Real) return Event_Result;
   --  min (dt, event time). Invalid_Input dt: not finite or not > 0.
   function Event_Step (Dt : Real; Item : Event) return Scalar_Result;
end Ricemath_Fluid_Network.Tank_Event;
