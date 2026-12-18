generic
package Ricemath_Fluid_Network.Quality with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust quality module. Concentration in
   --  mg/L, time in s, rate in 1/s, volume in m^3, flow in m^3/s, length in m.
   --  c0 exp (-k time). Invalid_Input in order: c0 (>= 0), k (finite),
   --  time (>= 0). No_Value: not finite.
   function Bulk_Decay (C0, K, Time : Real) return Scalar_Result;
   --  2 kw kf / (radius (kw + kf)). Invalid_Input in order: kw (>= 0),
   --  kf (> 0), radius (> 0).
   function Wall_Rate_First_Order (Kw, Kf, Radius : Real) return Scalar_Result;
   --  Flow-weighted mean. Invalid_Input: flows (length differs from concs or
   --  is zero), each flow and conc (>= 0), total inflow (> 0).
   function Node_Mix (Flows, Concs : Real_Array) return Scalar_Result;
   --  t = length (pi/4) d d / flow. Invalid_Input in order: length, diameter,
   --  flow (all > 0).
   function Pipe_Travel_Time
     (Length, Diameter, Flow : Real) return Scalar_Result;
   --  Bulk decay of c_old for time < travel_time, else of c_new over
   --  travel_time. Invalid_Input: travel_time (> 0), time (>= 0), then
   --  the Bulk_Decay checks.
   function Pipe_Step_Outlet_Lag
     (C_Old, C_New, K, Travel_Time, Time : Real) return Scalar_Result;
   --  Exact complete-mix tank step. Invalid_Input in order: volume (> 0),
   --  conc, c_in, inflow, outflow, dt (>= 0), end volume (> 0).
   function Tank_Cmix_Step
     (Volume, Conc, C_In, Inflow, Outflow, Dt : Real) return Scalar_Result;
   --  Outflow concentration, oldest segment first. Invalid_Input: lengths
   --  differ, outflow volume (> 0), segment values (>= 0), or the draw
   --  exceeds the tank volume.
   function Tank_Fifo_Outflow
     (Volumes, Concs : Real_Array; Out_Volume : Real) return Scalar_Result;
   --  The same, newest segment first.
   function Tank_Lifo_Outflow
     (Volumes, Concs : Real_Array; Out_Volume : Real) return Scalar_Result;
end Ricemath_Fluid_Network.Quality;
