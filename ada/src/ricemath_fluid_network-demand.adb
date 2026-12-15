with Ricemath_Fluid_Network.Checks;

package body Ricemath_Fluid_Network.Demand with SPARK_Mode => Off is
   --  Validity checks are off so that NaN and infinity reach the checks.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   Coefficient_Name : aliased constant String := "coefficient";
   Exponent_Name    : aliased constant String := "exponent";
   Pressure_Name    : aliased constant String := "pressure";
   Required_Name    : aliased constant String := "required";
   P_Min_Name       : aliased constant String := "p_min";
   P_Required_Name  : aliased constant String := "p_required";
   Order_Reason     : aliased constant String := "must be greater than p_min";
   Zero_Pair        : constant Pair_Result :=
     (Kind => Errors.Success, Value => [Zero, Zero]);
   function Emitter_Flow
     (Coefficient, Exponent, Pressure : Real) return Pair_Result
   is
      T : Real;
   begin
      if not Check.Non_Negative (Coefficient) then
         return
           Check.Invalid
             (Coefficient_Name'Access, Check.Reason_Non_Negative'Access);
      elsif not Check.Positive (Exponent) then
         return
           Check.Invalid (Exponent_Name'Access, Check.Reason_Positive'Access);
      elsif not Check.Finite (Pressure) then
         return
           Check.Invalid (Pressure_Name'Access, Check.Reason_Finite'Access);
      elsif Pressure <= Zero then
         return Zero_Pair;
      end if;
      T := Powf (Pressure, Exponent - One);
      return
        Check.Values
          ([Coefficient * (T * Pressure), Exponent * Coefficient * T]);
   end Emitter_Flow;
   function Pressure_Demand
     (Required, P_Min, P_Required, Pressure, Exponent : Real)
      return Pair_Result
   is
      W, X, T : Real;
   begin
      if not Check.Non_Negative (Required) then
         return
           Check.Invalid
             (Required_Name'Access, Check.Reason_Non_Negative'Access);
      elsif not Check.Finite (P_Min) then
         return
           Check.Invalid (P_Min_Name'Access, Check.Reason_Finite'Access);
      elsif not Check.Finite (P_Required) then
         return
           Check.Invalid (P_Required_Name'Access, Check.Reason_Finite'Access);
      elsif P_Required <= P_Min then
         return Check.Invalid (P_Required_Name'Access, Order_Reason'Access);
      elsif not Check.Finite (Pressure) then
         return
           Check.Invalid (Pressure_Name'Access, Check.Reason_Finite'Access);
      elsif not Check.Positive (Exponent) then
         return
           Check.Invalid (Exponent_Name'Access, Check.Reason_Positive'Access);
      elsif Pressure <= P_Min then
         return Zero_Pair;
      elsif Pressure >= P_Required then
         return Check.Values ([Required, Zero]);
      end if;
      W := P_Required - P_Min;
      X := (Pressure - P_Min) / W;
      T := Powf (X, Exponent - One);
      return Check.Values ([Required * (T * X), Exponent * Required * T / W]);
   end Pressure_Demand;
end Ricemath_Fluid_Network.Demand;
