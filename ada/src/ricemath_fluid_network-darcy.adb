with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network.Model;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Darcy with SPARK_Mode => Off is
   --  Float arithmetic keeps Rust order; native powers can raise overflow.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   package Geometry is new Ricemath_Fluid_Network.Model;
   use Ricemath_Fluid_Network_Texts;
   use type Errors.Status_Kind;
   Ln_10        : constant Real := From_F64 (2.302_585_092_994_045_7);
   Re_Name      : aliased constant String := "re";
   Rel_Name     : aliased constant String := "rel_roughness";
   Rough_Name   : aliased constant String := "roughness";
   Visc_Name    : aliased constant String := "viscosity";
   Re_Reason    : aliased constant String :=
     "must be finite and at least 4000";
   Unit_Reason  : aliased constant String := "must be finite and in [0, 1]";
   Haaland_Text : aliased constant String :=
     "Haaland inverse square root must be positive";
   function Fail_Scalar
     (Name, Reason : not null Errors.Text_Access) return Scalar_Result
   is (Kind  => Errors.Invalid_Input,
       Error => (Errors.Invalid_Input, Reason, Name));
   function Overflow_Scalar return Scalar_Result
   is (Kind  => Errors.No_Value,
       Error => (Errors.No_Value, Overflow_Reason'Access));
   function Overflow_Pair return Pair_Result
   is (Kind  => Errors.No_Value,
       Error => (Errors.No_Value, Overflow_Reason'Access));
   function Scalar (Value : Real) return Scalar_Result
   is (if Is_Finite (Value)
       then (Kind => Errors.Success, Value => Value)
       else Overflow_Scalar);
   function Unit_Range (Value : Real) return Boolean
   is (Is_Finite (Value) and then Value >= Zero and then Value <= One);
   function Reynolds (Q, Diameter, Viscosity : Real) return Scalar_Result is
   begin
      if not Is_Finite (Q) then
         return Fail_Scalar (Q_Name'Access, Finite_Reason'Access);
      elsif not Check.Positive (Diameter) then
         return Fail_Scalar (Diameter_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (Viscosity) then
         return Fail_Scalar (Visc_Name'Access, Positive_Reason'Access);
      end if;
      return Scalar (abs Q / Geometry.Area (Diameter) * Diameter / Viscosity);
   exception
      when Constraint_Error =>
         return Overflow_Scalar;
   end Reynolds;
   --  Swamee-Jain factor and slope.
   procedure Turbulent (Re, Rel : Real; F, S : out Real);
   procedure Turbulent (Re, Rel : Real; F, S : out Real) is
      Y : constant Real :=
        Rel / From_F64 (3.7) + From_F64 (5.74) / Powf (Re, From_F64 (0.9));
      L : constant Real := Log10 (Y);
   begin
      F := From_F64 (0.25) / (L * L);
      S :=
        From_F64 (2.583)
        * Powf (Re, From_F64 (-1.9))
        / (L * L * L * Y * Ln_10);
   end Turbulent;
   --  Friction with its exact slope, including the Hermite transition.
   procedure Friction (Re, Rel : Real; F, S : out Real);
   procedure Friction (Re, Rel : Real; F, S : out Real) is
      Knot                    : constant Real := From_F64 (2000.0);
      F0                      : constant Real := From_F64 (0.032);
      M0                      : constant Real := -F0;
      Three                   : constant Real := From_F64 (3.0);
      Four                    : constant Real := From_F64 (4.0);
      Six                     : constant Real := From_F64 (6.0);
      F1, S1, M1, X, X2, X3 : Real;
   begin
      if Re <= Knot then
         F := From_F64 (64.0) / Re;
         S := -(F / Re);
      elsif Re >= From_F64 (4000.0) then
         Turbulent (Re, Rel, F, S);
      else
         Turbulent (From_F64 (4000.0), Rel, F1, S1);
         M1 := S1 * Knot;
         X := (Re - Knot) / Knot;
         X2 := X * X;
         X3 := X2 * X;
         F :=
           (Two * X3 - Three * X2 + One) * F0
           + (X3 - Two * X2 + X) * M0
           + (Three * X2 - Two * X3) * F1
           + (X3 - X2) * M1;
         S :=
           ((Six * X2 - Six * X) * F0
            + (Three * X2 - Four * X + One) * M0
            + (Six * X - Six * X2) * F1
            + (Three * X2 - Two * X) * M1)
           / Knot;
      end if;
   end Friction;
   function Friction_Factor (Re, Rel_Roughness : Real) return Scalar_Result is
      F, S : Real;
   begin
      if not Check.Positive (Re) then
         return Fail_Scalar (Re_Name'Access, Positive_Reason'Access);
      elsif not Check.Non_Negative (Rel_Roughness) then
         return Fail_Scalar (Rel_Name'Access, Non_Negative_Reason'Access);
      end if;
      Friction (Re, Rel_Roughness, F, S);
      return Scalar (F);
   exception
      when Constraint_Error =>
         return Overflow_Scalar;
   end Friction_Factor;
   function Weisbach_Loss
     (Q, Length, Diameter, Roughness, Viscosity : Real) return Pair_Result
   is
      Re           : Scalar_Result;
      W, A, G, F, S, V, H : Real;
   begin
      if not Is_Finite (Q) then
         return Check.Invalid (Q_Name'Access, Finite_Reason'Access);
      elsif not Check.Positive (Length) then
         return Check.Invalid (Length_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (Diameter) then
         return Check.Invalid (Diameter_Name'Access, Positive_Reason'Access);
      elsif not Check.Non_Negative (Roughness) then
         return
           Check.Invalid (Rough_Name'Access, Non_Negative_Reason'Access);
      elsif not Check.Positive (Viscosity) then
         return Check.Invalid (Visc_Name'Access, Positive_Reason'Access);
      end if;
      Re := Reynolds (Q, Diameter, Viscosity);
      if Re.Kind /= Errors.Success then
         return Overflow_Pair;
      end if;
      W := Length / Diameter;
      A := Geometry.Area (Diameter);
      if Re.Value <= From_F64 (2000.0) then
         G := From_F64 (32.0) * Viscosity * W / (Gravity * Diameter * A);
         return Check.Values ([G * Q, G]);
      end if;
      Friction (Re.Value, Roughness / Diameter, F, S);
      V := Q / A;
      H := F * W * (V * abs V) / (Two * Gravity);
      G := W * abs V / (Two * Gravity * A) * (Two * F + Re.Value * S);
      return Check.Values ([H, G]);
   exception
      when Constraint_Error =>
         return Overflow_Pair;
   end Weisbach_Loss;
   function Colebrook_Friction_Factor
     (Re, Rel_Roughness : Real) return Pair_Result
   is
      A_Coef : constant Real := Rel_Roughness / From_F64 (3.7);
      B_Coef : Real;
      A      : constant Real := Two / Ln_10;
      F0, S0, Y, W, Step, Limit : Real;
      Done   : Boolean := False;
   begin
      if not (Is_Finite (Re) and then Re >= From_F64 (4000.0)) then
         return Check.Invalid (Re_Name'Access, Re_Reason'Access);
      elsif not Unit_Range (Rel_Roughness) then
         return Check.Invalid (Rel_Name'Access, Unit_Reason'Access);
      end if;
      B_Coef := From_F64 (2.51) / Re;
      Turbulent (Re, Rel_Roughness, F0, S0);
      Y := One / Sqrt (F0);
      Limit := From_F64 (8.0) * Epsilon;
      for Count in 1 .. 30 loop
         W := A_Coef + B_Coef * Y;
         exit when not (W > Zero);
         Step := (Y + A * Ln (W)) / (One + A * B_Coef / W);
         Y := Y - Step;
         if abs Step <= Limit * abs Y then
            Done := True;
            exit;
         end if;
      end loop;
      W := A_Coef + B_Coef * Y;
      if not Done or else not (W > Zero) or else Y <= Zero then
         return
           (Kind  => Errors.No_Convergence,
            Error => (Errors.No_Convergence, 30));
      end if;
      return
        Check.Values
          ([One / (Y * Y),
            -(Two * A * B_Coef) / (Y * Y * Re * (W + A * B_Coef))]);
   exception
      when Constraint_Error =>
         return Overflow_Pair;
   end Colebrook_Friction_Factor;
   function Explicit_Inputs (Re, Rel : Real) return Scalar_Result;
   function Explicit_Inputs (Re, Rel : Real) return Scalar_Result
   is (if not Check.Positive (Re)
       then Fail_Scalar (Re_Name'Access, Positive_Reason'Access)
       elsif not Unit_Range (Rel)
       then Fail_Scalar (Rel_Name'Access, Unit_Reason'Access)
       else (Kind => Errors.Success, Value => Zero));
   function Churchill_Friction_Factor
     (Re, Rel_Roughness : Real) return Scalar_Result
   is
      Check_In : constant Scalar_Result := Explicit_Inputs (Re, Rel_Roughness);
      W, A, B, M, S, V, U, H, L : Real;
   begin
      if Check_In.Kind /= Errors.Success then
         return Check_In;
      end if;
      W :=
        Powf (From_F64 (7.0) / Re, From_F64 (0.9))
        + From_F64 (0.27) * Rel_Roughness;
      A := abs (From_F64 (2.457) * Ln (One / W));
      B := From_F64 (37530.0) / Re;
      if A > B then
         M := A;
         S := B;
      else
         M := B;
         S := A;
      end if;
      V :=
        -From_F64 (24.0) * Ln (M)
        - From_F64 (1.5) * Ln_1p (Powf (S / M, From_F64 (16.0)));
      U := From_F64 (12.0) * (Ln (From_F64 (8.0)) - Ln (Re));
      if U > V then
         H := U;
         L := V;
      else
         H := V;
         L := U;
      end if;
      return
        Scalar
          (From_F64 (8.0)
           * Exp ((H + Ln_1p (Exp (L - H))) / From_F64 (12.0)));
   exception
      when Constraint_Error =>
         return Overflow_Scalar;
   end Churchill_Friction_Factor;
   function Haaland_Friction_Factor
     (Re, Rel_Roughness : Real) return Scalar_Result
   is
      Check_In : constant Scalar_Result := Explicit_Inputs (Re, Rel_Roughness);
      T : Real;
   begin
      if Check_In.Kind /= Errors.Success then
         return Check_In;
      end if;
      T :=
        -From_F64 (1.8)
        * Log10
            (Powf (Rel_Roughness / From_F64 (3.7), From_F64 (1.11))
             + From_F64 (6.9) / Re);
      if T <= Zero then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Haaland_Text'Access));
      end if;
      return Scalar (One / (T * T));
   exception
      when Constraint_Error =>
         return Overflow_Scalar;
   end Haaland_Friction_Factor;
end Ricemath_Fluid_Network.Darcy;
