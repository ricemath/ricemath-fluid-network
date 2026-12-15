generic
package Ricemath_Fluid_Network.Minor with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust form in SI units.
   --  [h, dh/dq]; v = q / A, h = k (v |v|) / (2 g), dh/dq = k |v| / (g A).
   --  Flow in m^3/s; diameter and head in m; k has no unit.
   --  Invalid_Input in order: finite q, diameter (finite, > 0),
   --  k (finite, >= 0). No_Value: either result is not finite in Real.
   function Minor_Loss (Q, Diameter, K : Real) return Pair_Result;
end Ricemath_Fluid_Network.Minor;
