generic
package Ricemath_Fluid_Network.Law_Variants with SPARK_Mode => Off is
   --  Rust rounded Hazen-Williams, SI: [h, dh/dq]; n = 1.852,
   --  r = 10.67 L / (C^n d^4.87), h = sign(q) r |q|^n, dh/dq = n r |q|^(n-1).
   --  Invalid_Input in order: finite q, then length, diameter, c (> 0).
   --  No_Value: either result is not finite in Real.
   function Hazen_Williams_Loss_Rhw
     (Q, Length, Diameter, C : Real) return Pair_Result;
   --  Darcy-Weisbach [h, dh/dq] with the Colebrook-White factor above Re
   --  4000, a linear blend from 64 / 2000 up to 4000, Hagen-Poiseuille up to
   --  2000. Invalid_Input in order: finite q, length, diameter (> 0),
   --  roughness (>= 0), viscosity (> 0). No_Convergence from the factor.
   --  No_Value: not finite in Real.
   function Darcy_Weisbach_Loss_Cw
     (Q, Length, Diameter, Roughness, Viscosity : Real) return Pair_Result;
end Ricemath_Fluid_Network.Law_Variants;
