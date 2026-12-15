generic
package Ricemath_Fluid_Network.Demand with SPARK_Mode => Off is
   --  Pressure-dependent outflows; the units use float arithmetic.
   --  Pressures are pressure heads (m). Flows are m^3/s.
   --  Emitter flow and its slope: [q, dq/dp].
   --  Formula: t = p^(exponent - 1); q = coefficient * (t * p);
   --  slope = exponent * coefficient * t. Both are 0 when p <= 0.
   --  Units: coefficient in m^3/s at 1 m of head, pressure in m.
   --  Errors: Invalid_Input for coefficient (finite, >= 0), exponent
   --  (finite, > 0) and pressure (finite), in this order; No_Value when
   --  a result is not finite.
   function Emitter_Flow
     (Coefficient, Exponent, Pressure : Real) return Pair_Result;
   --  Pressure-driven demand and its slope: [q, dq/dp].
   --  Formula: w = p_required - p_min; x = (p - p_min) / w;
   --  t = x^(exponent - 1); q = required * (t * x);
   --  slope = exponent * required * t / w. Below p_min: [0, 0].
   --  At or above p_required: [required, 0].
   --  Units: required in m^3/s, pressures in m.
   --  Errors: Invalid_Input for required (finite, >= 0), p_min, p_required
   --  (finite), p_required (greater than p_min), pressure (finite) and
   --  exponent (finite, > 0), in this order; No_Value when a result is
   --  not finite.
   function Pressure_Demand
     (Required, P_Min, P_Required, Pressure, Exponent : Real)
      return Pair_Result;
end Ricemath_Fluid_Network.Demand;
