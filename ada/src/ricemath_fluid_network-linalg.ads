generic
package Ricemath_Fluid_Network.Linalg with SPARK_Mode => Off is
   --  Float arithmetic: LDL^T solves A x = b; n = B'Length. No units.
   --  Caller A holds n * n row-major values. Read lower triangle only.
   --  B holds x on return; A holds factors. Each pivot must exceed
   --  Pivot_Ulps * eps * the original diagonal value.
   --  Errors: Invalid_Input "a" for short A; Singular with failed row j.
   procedure Ldlt_Solve
     (A, B : in out Real_Array; Status : out Errors.Error_Status);
end Ricemath_Fluid_Network.Linalg;
