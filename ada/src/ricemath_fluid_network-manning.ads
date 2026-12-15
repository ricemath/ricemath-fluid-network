generic
package Ricemath_Fluid_Network.Manning with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust velocity form in SI units.
   --  [h, dh/dq]; s = A (d/4)^(2/3), v = n q / s, h = L (v |v|),
   --  dh/dq = 2 L |v| n / s. Flow in m^3/s; lengths in m; n in s/m^(1/3).
   --  Invalid_Input in order: finite q, then length, diameter, n
   --  (finite, > 0). No_Value: either result is not finite in Real.
   function Manning_Loss
     (Q, Length, Diameter, N : Real) return Pair_Result;
end Ricemath_Fluid_Network.Manning;
