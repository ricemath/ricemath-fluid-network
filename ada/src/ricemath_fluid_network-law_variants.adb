with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Law_Variants
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order; native powers can raise overflow.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   use Ricemath_Fluid_Network_Texts;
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
end Ricemath_Fluid_Network.Law_Variants;
