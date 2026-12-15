generic
package Ricemath_Fluid_Network.Demand with SPARK_Mode => Off is
   --  Pressure head arithmetic uses floating point. Flows are m^3/s.
   --  Emitter [q, dq/dp]: t = p^(exponent - 1);
   --  q = coefficient * (t * p); slope = exponent * coefficient * t.
   --  Both are zero for p <= 0. Pressure in m; coefficient in m^3/s at 1 m.
   --  Errors, in order: Invalid_Input coefficient (finite, >= 0),
   --  exponent (finite, > 0), pressure (finite).
   --  No_Value for nonfinite output.
   function Emitter_Flow
     (Coefficient, Exponent, Pressure : Real) return Pair_Result;
   --  Demand [q, dq/dp]: w = p_required - p_min; x = (p - p_min) / w;
   --  t = x^(exponent - 1); q = required * (t * x);
   --  slope = exponent * required * t / w. Below p_min: [0, 0].
   --  At or above p_required: [required, 0]. Flows in m^3/s; heads in m.
   --  Errors, in order: Invalid_Input required (finite, >= 0), p_min,
   --  p_required (finite), p_required (> p_min), pressure (finite),
   --  exponent (finite, > 0); No_Value for nonfinite output.
   function Pressure_Demand
     (Required, P_Min, P_Required, Pressure, Exponent : Real)
      return Pair_Result;
end Ricemath_Fluid_Network.Demand;
