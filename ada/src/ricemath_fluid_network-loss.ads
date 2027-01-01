generic
package Ricemath_Fluid_Network.Loss with SPARK_Mode => Off is
   --  Floating point composition of the selected major law and minor loss.
   --  SI: Q in m^3/s, pipe lengths in m; result [h, dh/dq]. Roughness
   --  means C, absolute roughness, or Manning n for the selected law.
   --  Invalid_Input in order: law (Darcy viscosity finite and > 0), pipe
   --  (length, diameter, roughness finite and > 0; minor loss finite and
   --  >= 0), then finite q. Endpoints and open status are not read.
   --  No_Value when a component or the sum is not finite.
   function Pipe_Loss
     (Loss_Law : Law; Item : Pipe; Q : Real) return Pair_Result;
end Ricemath_Fluid_Network.Loss;
