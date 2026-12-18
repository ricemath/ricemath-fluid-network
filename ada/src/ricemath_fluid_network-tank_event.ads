generic
package Ricemath_Fluid_Network.Tank_Event with SPARK_Mode => Off is
   --  Rust tank_event module (method LIN). Time in s, levels in m.
   --  Found is False when no event occurs in the flow direction.
   type Event is record
      Found : Boolean;
      Time  : Real;
   end record;
   package Events is new Results (Event);
   subtype Event_Result is Events.Result;
   type Curve is array (Natural range <>) of Pair;
   function Tank_Event_Time_Lin
     (Item : Tank; Level, Target, Inflow : Real) return Event_Result;
   function Curve_Tank_Event_Time_Lin
     (Item : Curve; Level, Target, Inflow : Real) return Event_Result;
   --  min (dt, event time).
   function Event_Step (Dt : Real; Item : Event) return Scalar_Result;
end Ricemath_Fluid_Network.Tank_Event;
