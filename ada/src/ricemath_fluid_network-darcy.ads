generic
package Ricemath_Fluid_Network.Darcy with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust darcy module in SI units.
   --  Reynolds number |q| / A d / viscosity. Invalid_Input in order: finite
   --  q, then diameter and viscosity (finite, > 0). No_Value: not finite.
   function Reynolds (Q, Diameter, Viscosity : Real) return Scalar_Result;
   --  Darcy factor: 64 / Re up to 2000, Swamee-Jain from 4000, a cubic
   --  Hermite blend between. Invalid_Input in order: re (> 0), rel_roughness
   --  (>= 0, both finite). No_Value: the result is not finite.
   function Darcy_Friction_Factor
     (Re, Rel_Roughness : Real) return Scalar_Result;
   --  [h, dh/dq] of Darcy-Weisbach with the Swamee-Jain factor. Invalid_Input
   --  in order: finite q, length, diameter (> 0), roughness (>= 0),
   --  viscosity (> 0). No_Value: either result is not finite.
   function Darcy_Weisbach_Loss
     (Q, Length, Diameter, Roughness, Viscosity : Real) return Pair_Result;
   --  [f, df/dRe] of Colebrook-White by Newton steps on 1 / sqrt (f).
   --  Invalid_Input: re finite and >= 4000, then rel_roughness in [0, 1].
   --  No_Convergence after 30 steps. No_Value: not finite.
   function Colebrook_Friction_Factor
     (Re, Rel_Roughness : Real) return Pair_Result;
   --  Churchill factor. Invalid_Input: re finite > 0, then rel_roughness
   --  finite in [0, 1]. No_Value: not finite.
   function Churchill_Friction_Factor
     (Re, Rel_Roughness : Real) return Scalar_Result;
   --  Haaland factor. Same inputs as Churchill. No_Value when the inverse
   --  square root is not positive or the result is not finite.
   function Haaland_Friction_Factor
     (Re, Rel_Roughness : Real) return Scalar_Result;
end Ricemath_Fluid_Network.Darcy;
