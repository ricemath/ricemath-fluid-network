with Ricemath_Fluid_Network.Demand;
with Ricemath_Fluid_Network.Headloss;
with Ricemath_Fluid_Network.Minor;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Uncertain
  with SPARK_Mode => Off
is
   pragma Validity_Checks (Off);
   package Plain is new Ricemath_Fluid_Network.Minor;
   package Dem is new Ricemath_Fluid_Network.Demand;
   package Hw is new Ricemath_Fluid_Network.Headloss;
   use Ricemath_Fluid_Network_Texts;
   use type Errors.Status_Kind;

   function Note (Item : Output) return Note_Kind
   is (Item.Kind);
   function Input_Position (Item : Output) return Natural
   is (Item.Pos);

   function Unavailable_Output (Position : Natural := 0) return Output
   is (Raw_Value   => Zero,
       Raw_Std_Dev => Zero,
       Kind        => Unavailable,
       Pos         => Position,
       Raw_Grad    => [others => Zero],
       Count       => 0);

   function Gradient (Item : Output) return Real_Array is
      Result : Real_Array (0 .. Item.Count - 1);
   begin
      if Item.Kind = Unavailable then
         raise Binding_Error with "gradient is unavailable";
      end if;
      for I in Result'Range loop
         Result (I) := Item.Raw_Grad (I);
      end loop;
      return Result;
   end Gradient;

   function Value (Item : Output) return Real is
   begin
      if Item.Kind = Unavailable then
         raise Binding_Error with "value is unavailable";
      end if;
      return Item.Raw_Value;
   end Value;

   function Std_Dev (Item : Output) return Real is
   begin
      if Item.Kind = Unavailable then
         raise Binding_Error with "std_dev is unavailable";
      end if;
      return Item.Raw_Std_Dev;
   end Std_Dev;

   function Image (Item : Output) return String is
      Where : constant String := Natural'Image (Item.Pos);
   begin
      case Item.Kind is
         when None        =>
            return "";

         when Near_Limit  =>
            return
              (if Item.Pos = 0
               then "near_limit"
               else "near_limit: input" & Where);

         when Unavailable =>
            return
              (if Item.Pos = 0
               then "unavailable"
               else "unavailable: input" & Where);
      end case;
   end Image;

   function Variance
     (Gradient : Real_Array; Sigma : Real_Array; Corr : Matrix) return Real
   is
      Sum : Real := Zero;
   begin
      for I in Gradient'Range loop
         for J in Gradient'Range loop
            Sum :=
              Sum
              + Gradient (I)
                * Gradient (J)
                * Sigma (I)
                * Sigma (J)
                * Corr (I, J);
         end loop;
      end loop;
      return Sum;
   end Variance;

   function Variance (Gradient : Real_Array; Sigma : Real_Array) return Real is
      Sum : Real := Zero;
   begin
      for I in Gradient'Range loop
         Sum := Sum + (Gradient (I) * Sigma (I))**2;
      end loop;
      return Sum;
   end Variance;

   function Valid (Item : Measured) return Boolean
   is (Is_Finite (Item.Std_Dev) and then Item.Std_Dev >= Zero);

   function Near_Input
     (Item : Measured; Limit : Real; Closed : Boolean) return Boolean
   is (Item.Std_Dev > Zero
       and then (if Closed
                 then Item.Value - Two * Item.Std_Dev < Limit
                 else Item.Value - Two * Item.Std_Dev <= Limit));

   function Overflow return Output_Result
   is (Kind  => Errors.No_Value,
       Error => (Errors.No_Value, Overflow_Reason'Access));

   function Std_Error return Errors.Error_Status
   is (Errors.Invalid_Input, Non_Negative_Reason'Access, Std_Dev_Name'Access);

   --  Combines the gradients of the sides near the nominal point into one
   --  output. G1 is the nominal side; G2 is used when Two_Sides is set. A
   --  corner (Step at most 1 % of the deviation) adds Step to the deviation;
   --  a jump makes the output unavailable, named by Seam.
   procedure Combine
     (Value     : Real;
      Sigma     : Real_Array;
      G1, G2    : Real_Array;
      Two_Sides : Boolean;
      Step      : Real;
      Seam      : Natural;
      Corr      : Matrix;
      Linked    : Boolean;
      Warn_In   : Natural;
      Result    : out Output;
      Ok        : out Boolean);
   procedure Combine
     (Value     : Real;
      Sigma     : Real_Array;
      G1, G2    : Real_Array;
      Two_Sides : Boolean;
      Step      : Real;
      Seam      : Natural;
      Corr      : Matrix;
      Linked    : Boolean;
      Warn_In   : Natural;
      Result    : out Output;
      Ok        : out Boolean)
   is
      N      : constant Natural := Sigma'Length;
      Warn   : Natural := Warn_In;
      V1     : Real;
      V2     : Real := Zero;
      Best   : Boolean := True;
      Var    : Real;
      U, Std : Real;
      Uncert : Boolean := False;
      Grad   : Gradient_Array := [others => Zero];
   begin
      Ok := True;
      Result := Unavailable_Output (0);
      for I in Sigma'Range loop
         if Sigma (I) > Zero then
            Uncert := True;
         end if;
         if (Sigma (I) > Zero or else Linked)
           and then not (Is_Finite (G1 (I))
                         and then (not Two_Sides or else Is_Finite (G2 (I))))
         then
            Result := Unavailable_Output (I + 1);
            return;
         end if;
      end loop;
      V1 :=
        (if Linked then Variance (G1, Sigma, Corr) else Variance (G1, Sigma));
      if Two_Sides then
         V2 :=
           (if Linked
            then Variance (G2, Sigma, Corr)
            else Variance (G2, Sigma));
      end if;
      if not Is_Finite (V1)
        or else not Is_Finite (V2)
        or else V1 < Zero
        or else V2 < Zero
      then
         Ok := False;
         return;
      end if;
      Best := not (Two_Sides and then V2 > V1);
      Var := (if Best then V1 else V2);
      U := Sqrt (Var);
      Std := U;
      for I in 0 .. N - 1 loop
         Grad (I) := (if Best then G1 (I) else G2 (I));
      end loop;
      if Uncert and then Two_Sides then
         if Step > 0.01 * U or else Step /= Step then
            Result := Unavailable_Output (Seam);
            return;
         end if;
         Std := U + Step;
         if U > Zero then
            for I in 0 .. N - 1 loop
               Grad (I) := Grad (I) * (Std / U);
            end loop;
         end if;
         if Warn = 0 then
            Warn := Seam;
         end if;
      end if;
      Result :=
        (Raw_Value   => Value,
         Raw_Std_Dev => Std,
         Kind        => (if Warn > 0 then Near_Limit else None),
         Pos         => Warn,
         Raw_Grad    => Grad,
         Count       => N);
   end Combine;

   --  Rows holds the gradients of the outputs, row by row, for the
   --  Sigma'Length inputs.
   function Build
     (Values, Sigma : Real_Array;
      Rows          : Real_Array;
      Corr          : Matrix;
      Linked        : Boolean;
      Near          : Natural) return Output_Result;
   function Build
     (Values, Sigma : Real_Array;
      Rows          : Real_Array;
      Corr          : Matrix;
      Linked        : Boolean;
      Near          : Natural) return Output_Result
   is
      N      : constant Natural := Sigma'Length;
      Result : Output_Pair;
      Ok     : Boolean;
   begin
      for Row in 0 .. 1 loop
         declare
            G : Real_Array (0 .. N - 1);
         begin
            for I in G'Range loop
               G (I) := Rows (N * Row + I);
            end loop;
            Combine
              (Values (Row),
               Sigma,
               G,
               G,
               False,
               Zero,
               0,
               Corr,
               Linked,
               Near,
               Result (Row),
               Ok);
            if not Ok or else not Is_Finite (Values (Row)) then
               return Overflow;
            end if;
         end;
      end loop;
      return (Kind => Errors.Success, Value => Result);
   end Build;

   function Evaluate
     (Q, Diameter, K : Measured; Corr : Matrix; Linked : Boolean)
      return Output_Result;
   function Evaluate
     (Q, Diameter, K : Measured; Corr : Matrix; Linked : Boolean)
      return Output_Result
   is
      Base : constant Pair_Result :=
        Plain.Minor_Loss (Q.Value, Diameter.Value, K.Value);
      Near : Natural := 0;
   begin
      if not (Valid (Q) and then Valid (Diameter) and then Valid (K)) then
         return
           (Kind  => Errors.Invalid_Input,
            Error =>
              (Errors.Invalid_Input,
               Non_Negative_Reason'Access,
               Std_Dev_Name'Access));
      elsif Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
      end if;
      if Near_Input (Diameter, Zero, False) then
         Near := 2;
      elsif Near_Input (K, Zero, True) then
         Near := 3;
      end if;
      declare
         A     : constant Real := Pi * Diameter.Value**2 / 4.0;
         H     : constant Real := Base.Value (0);
         Rate  : constant Real := Base.Value (1);
         --  h = k q |q| / (2 g A^2). The slope of dh/dq in q has a seam
         --  at q = 0; near it use the larger side.
         Slope : constant Real := K.Value / (Gravity * A * A);
      begin
         return
           Build
             (Values => [H, Rate],
              Sigma  => [Q.Std_Dev, Diameter.Std_Dev, K.Std_Dev],
              Rows   =>
                [Rate,
                 -4.0 * H / Diameter.Value,
                 Q.Value * abs Q.Value / (Two * Gravity * A * A),
                 (if Q.Value = Zero or else abs Q.Value <= Two * Q.Std_Dev
                  then Slope
                  else Rate / Q.Value),
                 -4.0 * Rate / Diameter.Value,
                 abs Q.Value / (Gravity * A * A)],
              Corr   => Corr,
              Linked => Linked,
              Near   => Near);
      end;
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Evaluate;

   function Minor_Loss (Q, Diameter, K : Measured) return Output_Result
   is (Evaluate (Q, Diameter, K, [[Zero]], False));

   function Minor_Loss
     (Q, Diameter, K : Measured; Corr : Matrix) return Output_Result
   is (Evaluate (Q, Diameter, K, Corr, True));

   --  Power of a number that may be 0: 0 for a positive power, 1 for 0.
   --  A negative power of 0 is not finite; it is NaN here.
   function Pow0 (Base, Power : Real) return Real
   is (if Base > Zero
       then Powf (Base, Power)
       elsif Power > Zero
       then Zero
       elsif Power = Zero
       then 1.0
       else Real'Invalid_Value);

   --  A product where a zero factor gives zero.
   function Mul (A, B : Real) return Real
   is (if A = Zero or else B = Zero then Zero else A * B);

   function Emitter
     (C, E, P : Measured; Corr : Matrix; Linked : Boolean)
      return Output_Result;
   function Emitter
     (C, E, P : Measured; Corr : Matrix; Linked : Boolean) return Output_Result
   is
      Base   : constant Pair_Result :=
        Dem.Emitter_Flow (C.Value, E.Value, P.Value);
      Sigma  : constant Real_Array := [C.Std_Dev, E.Std_Dev, P.Std_Dev];
      Near   : constant Boolean :=
        P.Std_Dev > Zero and then abs P.Value <= Two * P.Std_Dev;
      Warn   : Natural := 0;
      Result : Output_Pair;
      Ok     : Boolean;

      --  Gradients above the seam, for pressure Pr >= 0: row 0 of q, row 1
      --  of the slope.
      procedure Right (Pr : Real; Row : Natural; G : out Real_Array);
      procedure Right (Pr : Real; Row : Natural; G : out Real_Array) is
         Ex : constant Real := E.Value;
         T  : constant Real := Pow0 (Pr, Ex - One);
         S  : constant Real := Mul (Mul (Ex, C.Value), T);
         Q  : constant Real :=
           (if Pr = Zero then Zero else C.Value * (T * Pr));
         Lg : constant Real := (if Pr = Zero then Zero else Ln (Pr));
      begin
         if Row = 0 then
            G :=
              [(if Pr = Zero then Zero else Powf (Pr, Ex)),
               (if Pr = Zero then Zero else Q * Lg),
               S];
         else
            G :=
              [Mul (Ex, T),
               (if Pr = Zero
                then Mul (C.Value * T, Real'Invalid_Value)
                else Mul (C.Value * T, One + Ex * Lg)),
               Mul (Mul (Ex * (Ex - One), C.Value), Pow0 (Pr, Ex - Two))];
         end if;
      end Right;
   begin
      if not (Valid (C) and then Valid (E) and then Valid (P)) then
         return (Kind => Errors.Invalid_Input, Error => Std_Error);
      elsif Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return Overflow;
      end if;
      for Row in 0 .. 1 loop
         declare
            Nominal : Real_Array (0 .. 2) := [others => Zero];
            Other   : Real_Array (0 .. 2) := [others => Zero];
            Seam_Q  : Real_Array (0 .. 2);
            Seam_V  : Real;
            Step    : Real;
         begin
            if P.Value > Zero then
               Right (P.Value, Row, Nominal);
            end if;
            if Near then
               Right (Zero, Row, Seam_Q);
               Seam_V :=
                 (if Row = 0
                  then Zero
                  else
                    Mul (Mul (E.Value, C.Value), Pow0 (Zero, E.Value - One)));
               Step := abs Seam_V;
               if P.Value <= Zero then
                  Other := Seam_Q;
               end if;
               Warn := 0;
               Combine
                 (Base.Value (Row),
                  Sigma,
                  Nominal,
                  Other,
                  True,
                  Step,
                  3,
                  Corr,
                  Linked,
                  Warn,
                  Result (Row),
                  Ok);
            else
               Combine
                 (Base.Value (Row),
                  Sigma,
                  Nominal,
                  Nominal,
                  False,
                  Zero,
                  3,
                  Corr,
                  Linked,
                  0,
                  Result (Row),
                  Ok);
            end if;
            if not Ok then
               return Overflow;
            end if;
         end;
      end loop;
      return (Kind => Errors.Success, Value => Result);
   exception
      when Constraint_Error =>
         return Overflow;
   end Emitter;

   function Emitter_Flow
     (Coefficient, Exponent, Pressure : Measured) return Output_Result
   is (Emitter (Coefficient, Exponent, Pressure, [[Zero]], False));

   function Emitter_Flow
     (Coefficient, Exponent, Pressure : Measured; Corr : Matrix)
      return Output_Result
   is (Emitter (Coefficient, Exponent, Pressure, Corr, True));

   function Resistance
     (L, D, C : Measured; Corr : Matrix; Linked : Boolean)
      return Single_Result;
   function Resistance
     (L, D, C : Measured; Corr : Matrix; Linked : Boolean) return Single_Result
   is
      Base  : constant Scalar_Result :=
        Hw.Hazen_Williams_Resistance (L.Value, D.Value, C.Value);
      Sigma : constant Real_Array := [L.Std_Dev, D.Std_Dev, C.Std_Dev];
      Out_1 : Output;
      Ok    : Boolean;
      Warn  : Natural := 0;
   begin
      if not (Valid (L) and then Valid (D) and then Valid (C)) then
         return (Kind => Errors.Invalid_Input, Error => Std_Error);
      elsif Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
      end if;
      if Near_Input (L, Zero, True) then
         Warn := 1;
      elsif Near_Input (D, Zero, True) then
         Warn := 2;
      elsif Near_Input (C, Zero, True) then
         Warn := 3;
      end if;
      declare
         R : constant Real := Base.Value;
         --  R = L / B^n with B = k c A(d) (d/4)^r: a power law of each
         --  input, so dR/dx = R * exponent / x.
         G : constant Real_Array (0 .. 2) :=
           [R / L.Value,
            R * (-Hw_Exponent * (Two + Hw_Radius_Exponent)) / D.Value,
            R * (-Hw_Exponent) / C.Value];
      begin
         Combine
           (R, Sigma, G, G, False, Zero, 0, Corr, Linked, Warn, Out_1, Ok);
         if not Ok then
            return
              (Kind  => Errors.No_Value,
               Error => (Errors.No_Value, Overflow_Reason'Access));
         end if;
         return (Kind => Errors.Success, Value => [0 => Out_1]);
      end;
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Resistance;

   function Hazen_Williams_Resistance
     (Length, Diameter, C : Measured) return Single_Result
   is (Resistance (Length, Diameter, C, [[Zero]], False));

   function Hazen_Williams_Resistance
     (Length, Diameter, C : Measured; Corr : Matrix) return Single_Result
   is (Resistance (Length, Diameter, C, Corr, True));
end Ricemath_Fluid_Network.Uncertain;
