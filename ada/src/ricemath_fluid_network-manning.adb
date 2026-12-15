with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network.Model;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Manning
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order; native powers can raise overflow.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   package Geometry is new Ricemath_Fluid_Network.Model;
   use Ricemath_Fluid_Network_Texts;
   function Manning_Loss (Q, Length, Diameter, N : Real) return Pair_Result is
      S, V : Real;
   begin
      if not Is_Finite (Q) then
         return Check.Invalid (Q_Name'Access, Finite_Reason'Access);
      elsif not Check.Positive (Length) then
         return Check.Invalid (Length_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (Diameter) then
         return Check.Invalid (Diameter_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (N) then
         return Check.Invalid (N_Name'Access, Positive_Reason'Access);
      end if;
      S :=
        Geometry.Area (Diameter)
        * Powf (Diameter / 4.0, Real (Long_Float'(2.0 / 3.0)));
      V := N * Q / S;
      return
        Check.Values ([Length * (V * abs V), Two * Length * abs V * N / S]);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Manning_Loss;
end Ricemath_Fluid_Network.Manning;
