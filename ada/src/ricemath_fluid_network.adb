package body Ricemath_Fluid_Network
  with SPARK_Mode => Off
is
   --  Elementary functions use the native floating point implementation.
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
end Ricemath_Fluid_Network;
