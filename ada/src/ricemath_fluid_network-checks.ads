generic
package Ricemath_Fluid_Network.Checks with SPARK_Mode => Off is
   --  Input checks of the Rust error module; they use float arithmetic.
   Reason_Positive     : aliased constant String :=
     "must be finite and greater than 0";
   Reason_Non_Negative : aliased constant String :=
     "must be finite and not less than 0";
   Reason_Finite       : aliased constant String := "must be finite";
   Reason_Overflow     : aliased constant String :=
     "a result is not a finite value of the type";
   --  The result is True when the value passes the check.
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
          Error => (Errors.No_Value, Reason_Overflow'Access)));
end Ricemath_Fluid_Network.Checks;
