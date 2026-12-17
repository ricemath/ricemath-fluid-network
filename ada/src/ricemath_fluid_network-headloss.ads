generic
package Ricemath_Fluid_Network.Headloss with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust velocity form in SI units.
   --  r = L / B^n; B = 0.849 C (pi d^2/4) (d/4)^0.63; n = 1/0.54.
   --  Length and diameter in m; resistance in s^n/m^(3n-1).
   --  Invalid_Input: positive finite length, diameter, c, checked in order.
   --  No_Value: result is not finite in Real.
   function Hazen_Williams_Resistance
     (Length, Diameter, C : Real) return Scalar_Result;
   --  [h, dh/dq]; x = |q|/B, t = x^(n-1), h = sign(q) L (t x),
   --  dh/dq = n (L t)/B. Flow in m^3/s; head in m.
   --  Invalid_Input: finite q, then positive finite length, diameter, c.
   --  No_Value: either result is not finite in Real.
   function Hazen_Williams_Loss
     (Q, Length, Diameter, C : Real) return Pair_Result;
end Ricemath_Fluid_Network.Headloss;
