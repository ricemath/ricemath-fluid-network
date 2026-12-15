with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network.Model;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Headloss
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order; native powers can raise overflow.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   package Geometry is new Ricemath_Fluid_Network.Model;
   use Ricemath_Fluid_Network_Texts;
   use type Errors.Status_Kind;
   function Base (Length, Diameter, C : Real) return Pair_Result;
   function Base (Length, Diameter, C : Real) return Pair_Result is
      R : Real;
   begin
      if not Check.Positive (Length) then
         return Check.Invalid (Length_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (Diameter) then
         return Check.Invalid (Diameter_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (C) then
         return Check.Invalid (C_Name'Access, Positive_Reason'Access);
      end if;
      R := Powf (Diameter / 4.0, Hw_Radius_Exponent);
      --  Base is an unchecked intermediate in Rust.
      return
        (Errors.Success, [Hw_K_Si * C * Geometry.Area (Diameter) * R, Zero]);
   end Base;
   function No_Value return Pair_Result
   is (Kind  => Errors.No_Value,
       Error => (Errors.No_Value, Overflow_Reason'Access));
   function Hazen_Williams_Resistance
     (Length, Diameter, C : Real) return Scalar_Result
   is
      B : constant Pair_Result := Base (Length, Diameter, C);
      R : Pair_Result;
   begin
      if B.Kind /= Errors.Success then
         return
           (case B.Kind is
              when Errors.Invalid_Input => (Errors.Invalid_Input, B.Error),
              when others               => (Errors.No_Value, No_Value.Error));
      end if;
      R := Check.Values ([Length / Powf (B.Value (0), Hw_Exponent), Zero]);
      if R.Kind /= Errors.Success then
         return (Errors.No_Value, R.Error);
      end if;
      return (Errors.Success, R.Value (0));
   exception
      when Constraint_Error =>
         return (Errors.No_Value, No_Value.Error);
   end Hazen_Williams_Resistance;
   function Hazen_Williams_Loss
     (Q, Length, Diameter, C : Real) return Pair_Result
   is
      B          : Pair_Result;
      X, T, H, G : Real;
   begin
      if not Is_Finite (Q) then
         return Check.Invalid (Q_Name'Access, Finite_Reason'Access);
      end if;
      B := Base (Length, Diameter, C);
      if B.Kind /= Errors.Success then
         return B;
      end if;
      X := abs Q / B.Value (0);
      T := Powf (X, Hw_Exponent - One);
      H := Length * (T * X);
      G := Hw_Exponent * (Length * T) / B.Value (0);
      return Check.Values ([(if Q < Zero then -H else H), G]);
   exception
      when Constraint_Error =>
         return No_Value;
   end Hazen_Williams_Loss;
end Ricemath_Fluid_Network.Headloss;
