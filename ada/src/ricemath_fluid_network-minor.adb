with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network.Model;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Minor
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order; overflow can raise.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   package Geometry is new Ricemath_Fluid_Network.Model;
   use Ricemath_Fluid_Network_Texts;
   function Minor_Loss (Q, Diameter, K : Real) return Pair_Result is
      A, V : Real;
   begin
      if not Is_Finite (Q) then
         return Check.Invalid (Q_Name'Access, Finite_Reason'Access);
      elsif not Check.Positive (Diameter) then
         return Check.Invalid (Diameter_Name'Access, Positive_Reason'Access);
      elsif not Check.Non_Negative (K) then
         return Check.Invalid (K_Name'Access, Non_Negative_Reason'Access);
      end if;
      A := Geometry.Area (Diameter);
      V := Q / A;
      return
        Check.Values
          ([K * (V * abs V) / (Two * Gravity), K * abs V / (Gravity * A)]);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Minor_Loss;
end Ricemath_Fluid_Network.Minor;
