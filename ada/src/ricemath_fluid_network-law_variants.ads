generic
package Ricemath_Fluid_Network.Law_Variants with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust rounded Hazen-Williams form, SI units.
   --  [h, dh/dq]; n = 1.852, r = 10.67 L / (C^n d^4.87), h = sign(q) r |q|^n,
   --  dh/dq = n r |q|^(n-1). Flow in m^3/s; lengths in m; head in m.
   --  Invalid_Input in order: finite q, then length, diameter, c (> 0).
   --  No_Value: either result is not finite in Real.
   function Hazen_Williams_Loss_Rhw
     (Q, Length, Diameter, C : Real) return Pair_Result;
end Ricemath_Fluid_Network.Law_Variants;
