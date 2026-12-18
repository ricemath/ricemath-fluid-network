with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Sparse
  with SPARK_Mode => Off
is
   use Ricemath_Fluid_Network_Texts;
   --  Float arithmetic keeps Rust order of the PCG loop.
   pragma Validity_Checks (Off);
   function Invalid (N, R : not null Errors.Text_Access)
      return Errors.Error_Status;
   function Invalid (N, R : not null Errors.Text_Access)
      return Errors.Error_Status is (Errors.Invalid_Input, R, N);

   function Diagonal (Rp, Cl : Index_Array; V : Real_Array; I : Natural)
      return Real;
   function Diagonal (Rp, Cl : Index_Array; V : Real_Array; I : Natural)
      return Real
   is
      S : Real := Zero;
   begin
      for K in Rp (I) .. Rp (I + 1) - 1 loop
         if Cl (K) = I then
            S := S + V (K);
         end if;
      end loop;
      return S;
   end Diagonal;

   function Valid_Pointers (Rp : Index_Array; N : Natural) return Boolean;
   function Valid_Pointers (Rp : Index_Array; N : Natural) return Boolean
   is (Rp'Length = N + 1 and then Rp (0) = 0
       and then (for all I in 0 .. N - 1 => Rp (I) <= Rp (I + 1)));

   function Valid_Columns (Rp, Cl : Index_Array; N : Natural) return Boolean;
   function Valid_Columns (Rp, Cl : Index_Array; N : Natural) return Boolean
   is (Cl'Length = Rp (N) and then (for all C of Cl => C < N));

   function Valid_Values
     (Rp, Cl : Index_Array; V : Real_Array; N : Natural) return Boolean;
   function Valid_Values
     (Rp, Cl : Index_Array; V : Real_Array; N : Natural) return Boolean
   is (V'Length = Cl'Length and then (for all E of V => Is_Finite (E))
       and then (for all I in 0 .. N - 1 => Diagonal (Rp, Cl, V, I) > Zero));

   function Valid_Rest
     (B, X, Work : Real_Array; Tol : Real; Max_Iter : Natural) return Boolean;
   function Valid_Rest
     (B, X, Work : Real_Array; Tol : Real; Max_Iter : Natural) return Boolean
   is (X'Length = B'Length and then Work'Length >= 4 * B'Length
       and then (for all V of X => Is_Finite (V))
       and then (for all V of B => Is_Finite (V))
       and then Is_Finite (Tol) and then Tol > Zero and then Max_Iter /= 0);

   procedure Sparse_Pcg_Solve
     (Row_Ptr, Col : Index_Array;
      Val, B       : Real_Array;
      X, Work      : in out Real_Array;
      Tol          : Real;
      Max_Iter     : Natural;
      Iterations   : out Natural;
      Status       : out Errors.Error_Status)
   is
      N : constant Natural := B'Length;
      R : constant Natural := 0;
      Z : constant Natural := N;
      P : constant Natural := 2 * N;
      A : constant Natural := 3 * N;

      function Dot (U, V : Natural) return Real;
      function Dot (U, V : Natural) return Real is
         S : Real := Zero;
      begin
         for I in 0 .. N - 1 loop
            S := S + Work (U + I) * Work (V + I);
         end loop;
         return S;
      end Dot;

      procedure Spmv (V : Natural; Use_X : Boolean);
      procedure Spmv (V : Natural; Use_X : Boolean) is
         S : Real;
      begin
         for I in 0 .. N - 1 loop
            S := Zero;
            for K in Row_Ptr (I) .. Row_Ptr (I + 1) - 1 loop
               S :=
                 S
                 + Val (K)
                   * (if Use_X then X (Col (K)) else Work (V + Col (K)));
            end loop;
            Work (A + I) := S;
         end loop;
      end Spmv;

      Rz, Rz_New, Pap, Alpha, Bb : Real := Zero;
   begin
      Iterations := 0;
      Status :=
        (if not Valid_Pointers (Row_Ptr, N)
         then Invalid (Row_Ptr_Name'Access, Row_Ptr_Reason'Access)
         elsif not Valid_Columns (Row_Ptr, Col, N)
         then Invalid (Col_Name'Access, Col_Reason'Access)
         elsif not Valid_Values (Row_Ptr, Col, Val, N)
         then Invalid (Val_Name'Access, Val_Reason'Access)
         elsif not Valid_Rest (B, X, Work, Tol, Max_Iter)
         then Invalid (X_Name'Access, X_Reason'Access)
         else (Kind => Errors.Success));
      if Status.Kind /= Errors.Success then
         return;
      end if;
      Spmv (0, True);
      for I in 0 .. N - 1 loop
         Work (R + I) := B (I) - Work (A + I);
         Work (Z + I) := Work (R + I) / Diagonal (Row_Ptr, Col, Val, I);
         Work (P + I) := Work (Z + I);
         Bb := Bb + B (I) * B (I);
      end loop;
      Rz := Dot (R, Z);
      for It in 0 .. Max_Iter loop
         if Sqrt (Dot (R, R)) <= Tol * Sqrt (Bb) then
            Iterations := It;
            return;
         end if;
         Spmv (P, False);
         Pap := Dot (P, A);
         exit when
           It = Max_Iter or else Pap <= Zero or else not Is_Finite (Pap);
         Alpha := Rz / Pap;
         for I in 0 .. N - 1 loop
            X (I) := X (I) + Alpha * Work (P + I);
            Work (R + I) := Work (R + I) - Alpha * Work (A + I);
            Work (Z + I) := Work (R + I) / Diagonal (Row_Ptr, Col, Val, I);
         end loop;
         Rz_New := Dot (R, Z);
         for I in 0 .. N - 1 loop
            Work (P + I) := Work (Z + I) + Rz_New / Rz * Work (P + I);
         end loop;
         Rz := Rz_New;
      end loop;
      Status := (Errors.No_Convergence, Max_Iter);
   end Sparse_Pcg_Solve;
end Ricemath_Fluid_Network.Sparse;
