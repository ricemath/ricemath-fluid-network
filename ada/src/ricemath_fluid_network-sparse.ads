generic
package Ricemath_Fluid_Network.Sparse with SPARK_Mode => Off is
   --  Jacobi PCG on CSR storage; n = B'Length; arrays start at 0. Row i is
   --  Row_Ptr (i) .. Row_Ptr (i + 1) - 1 of Col and Val (positive diagonal);
   --  Work holds 4 n values at least. Stop: |r| <= Tol |b|, <= Max_Iter steps.
   --  X is the start guess, then the solution. Invalid_Input "row_ptr", "col",
   --  "val" or "x" (work, tol, max_iter); No_Convergence if the rule is not
   --  met or p^T A p is not positive. Iterations is the count on success.
   type Index_Array is array (Natural range <>) of Natural;
   procedure Sparse_Pcg_Solve
     (Row_Ptr, Col : Index_Array;
      Val, B       : Real_Array;
      X, Work      : in out Real_Array;
      Tol          : Real;
      Max_Iter     : Natural;
      Iterations   : out Natural;
      Status       : out Errors.Error_Status);
end Ricemath_Fluid_Network.Sparse;
