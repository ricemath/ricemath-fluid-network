with Ricemath_Fluid_Network_Texts;

generic
package Ricemath_Fluid_Network.Checks with SPARK_Mode => Off is
   --  Input checks of the Rust error module; they use float arithmetic.
   --  Each check is True when the value passes.
   function Positive (Value : Real) return Boolean
   is (Is_Finite (Value) and then Value > Zero);
   function Non_Negative (Value : Real) return Boolean
   is (Is_Finite (Value) and then Value >= Zero);
   function Finite (Value : Real) return Boolean
   is (Is_Finite (Value));
   function Invalid
     (Name : not null Errors.Text_Access; Reason : not null Errors.Text_Access)
      return Pair_Result
   is (Kind  => Errors.Invalid_Input,
       Error => (Errors.Invalid_Input, Reason, Name));
   --  The pair when both values are finite, else a no-value error.
   function Values (Value : Pair) return Pair_Result
   is (if Is_Finite (Value (0)) and then Is_Finite (Value (1))
       then (Kind => Errors.Success, Value => Value)
       else
         (Kind  => Errors.No_Value,
          Error =>
            (Errors.No_Value,
             Ricemath_Fluid_Network_Texts.Overflow_Reason'Access)));
end Ricemath_Fluid_Network.Checks;
