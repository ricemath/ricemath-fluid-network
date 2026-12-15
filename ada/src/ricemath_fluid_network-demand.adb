with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Demand
  with SPARK_Mode => Off
is
   --  Validity checks are off so that NaN and infinity reach the checks.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   use Ricemath_Fluid_Network_Texts;
   use Check;
   Zero_Pair : constant Pair_Result :=
     (Kind => Errors.Success, Value => [Zero, Zero]);
   function Emitter_Flow
     (Coefficient, Exponent, Pressure : Real) return Pair_Result
   is
      T : Real;
   begin
      if not Non_Negative (Coefficient) then
         return Invalid (Coefficient_Name'Access, Non_Negative_Reason'Access);
      elsif not Check.Positive (Exponent) then
         return Invalid (Exponent_Name'Access, Positive_Reason'Access);
      elsif not Is_Finite (Pressure) then
         return Invalid (Pressure_Name'Access, Finite_Reason'Access);
      elsif Pressure <= Zero then
         return Zero_Pair;
      end if;
      T := Powf (Pressure, Exponent - One);
      return
        Values ([Coefficient * (T * Pressure), Exponent * Coefficient * T]);
   end Emitter_Flow;
   function Pressure_Demand
     (Required, P_Min, P_Required, Pressure, Exponent : Real)
      return Pair_Result
   is
      W, X, T : Real;
   begin
      if not Non_Negative (Required) then
         return Invalid (Required_Name'Access, Non_Negative_Reason'Access);
      elsif not Is_Finite (P_Min) then
         return Invalid (P_Min_Name'Access, Finite_Reason'Access);
      elsif not Is_Finite (P_Required) then
         return Invalid (P_Required_Name'Access, Finite_Reason'Access);
      elsif P_Required <= P_Min then
         return Invalid (P_Required_Name'Access, Order_Reason'Access);
      elsif not Is_Finite (Pressure) then
         return Invalid (Pressure_Name'Access, Finite_Reason'Access);
      elsif not Check.Positive (Exponent) then
         return Invalid (Exponent_Name'Access, Positive_Reason'Access);
      elsif Pressure <= P_Min then
         return Zero_Pair;
      elsif Pressure >= P_Required then
         return Values ([Required, Zero]);
      end if;
      W := P_Required - P_Min;
      X := (Pressure - P_Min) / W;
      T := Powf (X, Exponent - One);
      return Values ([Required * (T * X), Exponent * Required * T / W]);
   end Pressure_Demand;
end Ricemath_Fluid_Network.Demand;
