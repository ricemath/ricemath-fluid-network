with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Linalg
  with SPARK_Mode => Off
is
   --  Validity checks are off so that a NaN pivot reaches the pivot test.
   pragma Validity_Checks (Off);
   procedure Ldlt_Solve
     (A, B : in out Real_Array; Status : out Errors.Error_Status)
   is
      N       : constant Natural := B'Length;
      Limit   : constant Real := Pivot_Ulps * Epsilon;
      D, S, V : Real;
      function Ix (Row, Col : Natural) return Natural
      is (A'First + Row * N + Col);
      function Bx (Row : Natural) return Natural
      is (B'First + Row);
   begin
      if Long_Long_Integer (A'Length)
        < Long_Long_Integer (N) * Long_Long_Integer (N)
      then
         Status :=
           (Errors.Invalid_Input,
            Ricemath_Fluid_Network_Texts.Matrix_Reason'Access,
            Ricemath_Fluid_Network_Texts.Matrix_Name'Access);
         return;
      end if;
      for J in 0 .. N - 1 loop
         D := A (Ix (J, J));
         for K in 0 .. J - 1 loop
            V := A (Ix (J, K)) * A (Ix (K, K));
            A (Ix (K, J)) := V;
            D := D - A (Ix (J, K)) * V;
         end loop;
         --  NaN fails the test too.
         if not (D > Limit * A (Ix (J, J))) then
            Status := (Kind => Errors.Singular, Junction => J);
            return;
         end if;
         A (Ix (J, J)) := D;
         for I in J + 1 .. N - 1 loop
            S := A (Ix (I, J));
            for K in 0 .. J - 1 loop
               S := S - A (Ix (I, K)) * A (Ix (K, J));
            end loop;
            A (Ix (I, J)) := S / D;
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         S := B (Bx (I));
         for K in 0 .. I - 1 loop
            S := S - A (Ix (I, K)) * B (Bx (K));
         end loop;
         B (Bx (I)) := S;
      end loop;
      for I in reverse 0 .. N - 1 loop
         S := B (Bx (I)) / A (Ix (I, I));
         for K in I + 1 .. N - 1 loop
            S := S - A (Ix (K, I)) * B (Bx (K));
         end loop;
         B (Bx (I)) := S;
      end loop;
      Status := (Kind => Errors.Success);
   end Ldlt_Solve;
end Ricemath_Fluid_Network.Linalg;
