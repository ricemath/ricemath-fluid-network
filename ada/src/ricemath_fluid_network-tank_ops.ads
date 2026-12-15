generic
package Ricemath_Fluid_Network.Tank_Ops with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust tank module. Levels in m, volumes in
   --  m^3, flows in m^3/s, time in s, a = pi d d / 4 in m^2.
   --  Every tank function first applies the tank check (Invalid_Input names
   --  elevation, min_level, init_level, max_level or diameter).
   type Curve is array (Natural range <>) of Pair;
   --  A = pi d d / 4. No_Value: a is not finite.
   function Tank_Area (Item : Tank) return Scalar_Result;
   --  V = a level. Invalid_Input level: not finite or outside
   --  [min_level, max_level]. No_Value: not finite.
   function Tank_Volume (Item : Tank; Level : Real) return Scalar_Result;
   --  New level = level + inflow dt / a, clamped to [min_level, max_level].
   --  Invalid_Input in order: level, inflow (finite), dt (finite, > 0).
   function Tank_Step
     (Item : Tank; Level, Inflow, Dt : Real) return Scalar_Result;
   --  Factor at i = floor (time / step) modulo the count of factors.
   --  Invalid_Input in order: factors (empty, or not finite and >= 0),
   --  step (> 0), time (>= 0). No_Value: the index is not finite.
   function Pattern_Factor
     (Factors : Real_Array; Step, Time : Real) return Scalar_Result;
   --  Volume at a level, by linear interpolation of (level, volume) points.
   --  Invalid_Input curve: fewer than two points, a negative or non-finite
   --  coordinate, or coordinates not strictly increasing; level: not finite
   --  or outside the curve.
   function Curve_Tank_Volume
     (Item : Curve; Level : Real) return Scalar_Result;
   --  Level at a volume, the inverse interpolation. Errors as above, with
   --  volume in place of level.
   function Curve_Tank_Level
     (Item : Curve; Volume : Real) return Scalar_Result;
   --  Time = |end - level| a / |inflow|; end is max_level for inflow > 0,
   --  else min_level. Invalid_Input in order: level, inflow (finite).
   function Tank_Fill_Time
     (Item : Tank; Level, Inflow : Real) return Scalar_Result;
   --  Time = |end volume - volume| / |inflow| on a volume curve.
   function Curve_Tank_Fill_Time
     (Item : Curve; Level, Inflow : Real) return Scalar_Result;
   --  New level from volume + inflow dt, clamped to the curve volumes.
   --  Invalid_Input: curve and level as above, then inflow, then dt (> 0).
   function Curve_Tank_Step
     (Item : Curve; Level, Inflow, Dt : Real) return Scalar_Result;
end Ricemath_Fluid_Network.Tank_Ops;
