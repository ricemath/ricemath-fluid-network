with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Network
  with SPARK_Mode => Off
is
   --  Elementary functions use the native floating point implementation.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Sqrt (Value : Real) return Real
   is (Math.Sqrt (Value));
   function Powf (Value, Power : Real) return Real
   is (Math."**" (Value, Power));
   function Ln (Value : Real) return Real
   is (Math.Log (Value));
   function Ln_1p (Value : Real) return Real is
      Sum : constant Real := 1.0 + Value;
   begin
      --  Correct the rounding of the sum before taking its logarithm.
      if Sum = 1.0 then
         return Value;
      end if;
      return Math.Log (Sum) * (Value / (Sum - 1.0));
   end Ln_1p;
   function Log10 (Value : Real) return Real
   is (Math.Log (Value, 10.0));
   function Exp (Value : Real) return Real
   is (Math.Exp (Value));
end Ricemath_Fluid_Network;
