generic
package Ricemath_Fluid_Network.Linalg with SPARK_Mode => Off is
   --  Dense symmetric solver: LDL^T in a caller array. Float arithmetic.
   --  Solves A x = b for a symmetric positive definite A, n = B'Length.
   --  A is row-major with at least n * n values; only the lower triangle
   --  and the diagonal are read. On return B holds x and A holds the
   --  factors. A pivot D(j) must exceed Pivot_Ulps * eps * A(j, j) (the
   --  original diagonal value). No units.
   --  Errors: Invalid_Input "a" when A has fewer than n * n values;
   --  Singular with the row j of the failed pivot.
   procedure Ldlt_Solve
     (A, B : in out Real_Array; Status : out Errors.Error_Status);
end Ricemath_Fluid_Network.Linalg;
