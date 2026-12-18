with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Law_Variants;
with Ricemath_Fluid_Network.Sparse;

package body X33_Checks
  with SPARK_Mode => Off
is
   --  Values are test numbers; expected results come from the Rust docs.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Variants is new Support.Model.Law_Variants;
   package Pcg is new Support.Model.Sparse;
   Tol : constant Real := (if Real'Machine_Mantissa = 24 then 1.0E-4 else 1.0E-10);

   procedure Run is
      Hw    : constant Pair_Result :=
        Variants.Hazen_Williams_Loss_Rhw (0.1, 1000.0, 0.3, 130.0);
      Neg   : constant Pair_Result :=
        Variants.Hazen_Williams_Loss_Rhw (-0.1, 1000.0, 0.3, 130.0);
      Bad   : constant Pair_Result :=
        Variants.Hazen_Williams_Loss_Rhw (0.1, 0.0, 0.3, 130.0);
      Rp    : constant Pcg.Index_Array := [0, 2, 4];
      Col   : constant Pcg.Index_Array := [0, 1, 0, 1];
      Val   : constant Real_Array := [4.0, 1.0, 1.0, 3.0];
      B     : constant Real_Array := [1.0, 2.0];
      X     : Real_Array := [0.0, 0.0];
      W     : Real_Array (0 .. 7) := [others => 0.0];
      W_Bad : Real_Array (0 .. 6) := [others => 0.0];
      It    : Natural;
      Stat  : Errors.Error_Status;
      R, N  : Real;
   begin
      --  Given q, L, d, C, when RHW runs, then h = r |q|^n and dh/dq = n h / q.
      Assert (Hw.Kind = Success, "rhw success");
      N := Real (Long_Float'(1.852));
      R := Hw.Value (0) / Powf (0.1, N);
      Assert
        (abs (Hw.Value (1) - N * Hw.Value (0) / 0.1) <= Tol * Hw.Value (1),
         "rhw slope");
      Assert (R > 0.0, "rhw factor");
      Assert (Neg.Kind = Success and then Neg.Value (0) = -Hw.Value (0),
              "rhw sign");
      Assert (Bad.Kind = Invalid_Input, "rhw rejects length 0");
      --  Given a 2 x 2 SPD system, when PCG runs, then A x = b.
      Pcg.Sparse_Pcg_Solve (Rp, Col, Val, B, X, W, Tol, 10, It, Stat);
      Assert (Stat.Kind = Success and then It >= 1, "pcg success");
      Assert (abs (4.0 * X (0) + X (1) - 1.0) <= 10.0 * Tol, "pcg row 0");
      Assert (abs (X (0) + 3.0 * X (1) - 2.0) <= 10.0 * Tol, "pcg row 1");
      --  Given short work or max_iter 0, when PCG runs, then Invalid_Input.
      X := [0.0, 0.0];
      Pcg.Sparse_Pcg_Solve (Rp, Col, Val, B, X, W_Bad, Tol, 10, It, Stat);
      Assert (Stat.Kind = Invalid_Input, "pcg short work");
      Pcg.Sparse_Pcg_Solve (Rp, Col, Val, B, X, W, Tol, 0, It, Stat);
      Assert (Stat.Kind = Invalid_Input, "pcg max_iter 0");
      --  Given one iteration only, when PCG runs, then it reports no convergence.
      Pcg.Sparse_Pcg_Solve (Rp, Col, Val, B, X, W, 1.0E-30, 1, It, Stat);
      Assert (Stat.Kind = No_Convergence, "pcg no convergence");
   end Run;
end X33_Checks;
