generic
package Ricemath_Fluid_Network.Sparse with SPARK_Mode => Off is
   --  Float arithmetic: Jacobi-preconditioned conjugate gradients (PCG) on
   --  compressed sparse row storage; n = B'Length. No units. All arrays
   --  start at index 0. Row i holds entries Row_Ptr (i) .. Row_Ptr (i + 1) - 1
   --  of Col and Val (both triangles, positive diagonal); Work holds 4 n
   --  values at least. Stop rule: |r| <= Tol |b|, at most Max_Iter steps.
   --  X is the start guess on entry and the solution on return.
   --  Errors: Invalid_Input "row_ptr", "col", "val", or "x" (covers work,
   --  tol, max_iter); No_Convergence when the rule is not met or p^T A p is
   --  not positive. Iterations is the count done on success.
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
