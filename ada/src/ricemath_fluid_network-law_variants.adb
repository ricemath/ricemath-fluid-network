with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network.Darcy;
with Ricemath_Fluid_Network.Model;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Law_Variants
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order; native powers can raise overflow.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   package Friction is new Ricemath_Fluid_Network.Darcy;
   package Geometry is new Ricemath_Fluid_Network.Model;
   use Ricemath_Fluid_Network_Texts;
   use type Errors.Status_Kind;
   Rough_Name : aliased constant String := "roughness";
   Visc_Name  : aliased constant String := "viscosity";
   function Hazen_Williams_Loss_Rhw
     (Q, Length, Diameter, C : Real) return Pair_Result
   is
      N       : constant Real := From_F64 (1.852);
      R, H, G : Real;
   begin
      if not Is_Finite (Q) then
         return Check.Invalid (Q_Name'Access, Finite_Reason'Access);
      elsif not Check.Positive (Length) then
         return Check.Invalid (Length_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (Diameter) then
         return Check.Invalid (Diameter_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (C) then
         return Check.Invalid (C_Name'Access, Positive_Reason'Access);
      end if;
      R :=
        From_F64 (10.67)
        * Length
        / (Powf (C, N) * Powf (Diameter, From_F64 (4.87)));
      H := R * Powf (abs Q, N);
      G := N * R * Powf (abs Q, N - One);
      return Check.Values ([(if Q < Zero then -H else H), G]);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Hazen_Williams_Loss_Rhw;
   function Darcy_Weisbach_Loss_Cw
     (Q, Length, Diameter, Roughness, Viscosity : Real) return Pair_Result
   is
      Lo        : constant Real := From_F64 (2000.0);
      Hi        : constant Real := From_F64 (4000.0);
      Re        : Scalar_Result;
      Fac, Hi_F : Pair_Result;
      W, A, G   : Real;
      F, S, V   : Real;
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
      Re := Friction.Reynolds (Q, Diameter, Viscosity);
      if Re.Kind /= Errors.Success then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
      end if;
      W := Length / Diameter;
      A := Geometry.Area (Diameter);
      if Re.Value <= Lo then
         G := From_F64 (32.0) * Viscosity * W / (Gravity * Diameter * A);
         return Check.Values ([G * Q, G]);
      end if;
      if Re.Value >= Hi then
         Fac :=
           Friction.Colebrook_Friction_Factor (Re.Value, Roughness / Diameter);
         if Fac.Kind /= Errors.Success then
            return Fac;
         end if;
         F := Fac.Value (0);
         S := Fac.Value (1);
      else
         Hi_F :=
           Friction.Colebrook_Friction_Factor (Hi, Roughness / Diameter);
         if Hi_F.Kind /= Errors.Success then
            return Hi_F;
         end if;
         S := (Hi_F.Value (0) - From_F64 (64.0) / Lo) / (Hi - Lo);
         F := From_F64 (64.0) / Lo + S * (Re.Value - Lo);
      end if;
      V := Q / A;
      return
        Check.Values
          ([F * W * (V * abs V) / (Two * Gravity),
            W * abs V / (Two * Gravity * A) * (Two * F + Re.Value * S)]);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Darcy_Weisbach_Loss_Cw;
end Ricemath_Fluid_Network.Law_Variants;
