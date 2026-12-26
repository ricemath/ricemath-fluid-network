with Ricemath_Fluid_Network.Demand;
with Ricemath_Fluid_Network.Headloss;
with Ricemath_Fluid_Network.Law_Variants;
with Ricemath_Fluid_Network.Manning;
with Ricemath_Fluid_Network.Minor;
with Ricemath_Fluid_Network.Pump;
with Ricemath_Fluid_Network.Quality;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Uncertain
  with SPARK_Mode => Off
is
   pragma Validity_Checks (Off);
   package Plain is new Ricemath_Fluid_Network.Minor;
   package Dem is new Ricemath_Fluid_Network.Demand;
   package Hw is new Ricemath_Fluid_Network.Headloss;
   package Lawv is new Ricemath_Fluid_Network.Law_Variants;
   package Man is new Ricemath_Fluid_Network.Manning;
   package Pmp is new Ricemath_Fluid_Network.Pump;
   package Qual is new Ricemath_Fluid_Network.Quality;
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

   --  Index plus one of the first input whose gradient is not finite when it
   --  is needed; 0 when there is none.
   function First_Bad
     (Sigma, G1, G2      : Real_Array;
      Two_Sides, Linked : Boolean) return Natural;
   function First_Bad
     (Sigma, G1, G2      : Real_Array;
      Two_Sides, Linked : Boolean) return Natural is
   begin
      for I in Sigma'Range loop
         if (Sigma (I) > Zero or else Linked)
           and then not (Is_Finite (G1 (I))
                         and then (not Two_Sides or else Is_Finite (G2 (I))))
         then
            return I + 1;
         end if;
      end loop;
      return 0;
   end First_Bad;

   function Any_Uncertain (Sigma : Real_Array) return Boolean
   is (for some I in Sigma'Range => Sigma (I) > Zero);

   function Side_Variance
     (G, Sigma : Real_Array; Corr : Matrix; Linked : Boolean) return Real
   is (if Linked then Variance (G, Sigma, Corr) else Variance (G, Sigma));

   --  Adds a corner Step to the deviation U and scales the first N gradient
   --  entries to it.
   procedure Widen
     (N       : Natural;
      U, Step : Real;
      Std     : out Real;
      Grad    : in out Gradient_Array);
   procedure Widen
     (N       : Natural;
      U, Step : Real;
      Std     : out Real;
      Grad    : in out Gradient_Array) is
   begin
      Std := U + Step;
      if U > Zero then
         for I in 0 .. N - 1 loop
            Grad (I) := Grad (I) * (Std / U);
         end loop;
      end if;
   end Widen;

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
      Uncert : Boolean;
      Bad    : Natural;
      Grad   : Gradient_Array := [others => Zero];
   begin
      Ok := True;
      Result := Unavailable_Output (0);
      Uncert := Any_Uncertain (Sigma);
      Bad := First_Bad (Sigma, G1, G2, Two_Sides, Linked);
      if Bad > 0 then
         Result := Unavailable_Output (Bad);
         return;
      end if;
      V1 := Side_Variance (G1, Sigma, Corr, Linked);
      if Two_Sides then
         V2 := Side_Variance (G2, Sigma, Corr, Linked);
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
         Widen (N, U, Step, Std, Grad);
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

   --  Position (one-based) of the first input that has a limit (a '1' in
   --  Mask, limit 0) and is within two Std_Dev of it; 0 if none.
   function First_Near
     (Vals, Sigma : Real_Array; Mask : String) return Natural;
   function First_Near (Vals, Sigma : Real_Array; Mask : String) return Natural
   is
   begin
      for I in Vals'Range loop
         if Mask (Mask'First + I - Vals'First) = '1'
           and then Sigma (I) > Zero
           and then Vals (I) - Two * Sigma (I) < Zero
         then
            return I - Vals'First + 1;
         end if;
      end loop;
      return 0;
   end First_Near;

   function Single_Out
     (Base   : Scalar_Result;
      Vals   : Real_Array;
      Sigma  : Real_Array;
      G      : Real_Array;
      Mask   : String;
      Corr   : Matrix;
      Linked : Boolean) return Single_Result;
   function Single_Out
     (Base   : Scalar_Result;
      Vals   : Real_Array;
      Sigma  : Real_Array;
      G      : Real_Array;
      Mask   : String;
      Corr   : Matrix;
      Linked : Boolean) return Single_Result
   is
      Out_1 : Output;
      Ok    : Boolean;
   begin
      for I in Sigma'Range loop
         if not (Is_Finite (Sigma (I)) and then Sigma (I) >= Zero) then
            return (Kind => Errors.Invalid_Input, Error => Std_Error);
         end if;
      end loop;
      if Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
      end if;
      Combine
        (Base.Value,
         Sigma,
         G,
         G,
         False,
         Zero,
         0,
         Corr,
         Linked,
         First_Near (Vals, Sigma, Mask),
         Out_1,
         Ok);
      if not Ok then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
      end if;
      return (Kind => Errors.Success, Value => [0 => Out_1]);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Single_Out;

   function Decay
     (C0, K, T : Measured; Corr : Matrix; Linked : Boolean)
      return Single_Result;
   function Decay
     (C0, K, T : Measured; Corr : Matrix; Linked : Boolean)
      return Single_Result
   is
      Base : constant Scalar_Result :=
        Qual.Bulk_Decay (C0.Value, K.Value, T.Value);
   begin
      return
        Single_Out
          (Base,
           [C0.Value, K.Value, T.Value],
           [C0.Std_Dev, K.Std_Dev, T.Std_Dev],
           [Exp (-(K.Value * T.Value)),
            -(T.Value * Base.Value),
            -(K.Value * Base.Value)],
           "101",
           Corr,
           Linked);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Decay;

   function Bulk_Decay (C0, K, Time : Measured) return Single_Result
   is (Decay (C0, K, Time, [[Zero]], False));

   function Bulk_Decay
     (C0, K, Time : Measured; Corr : Matrix) return Single_Result
   is (Decay (C0, K, Time, Corr, True));

   function Wall
     (Kw, Kf, R : Measured; Corr : Matrix; Linked : Boolean)
      return Single_Result;
   function Wall
     (Kw, Kf, R : Measured; Corr : Matrix; Linked : Boolean)
      return Single_Result
   is
      Base : constant Scalar_Result :=
        Qual.Wall_Rate_First_Order (Kw.Value, Kf.Value, R.Value);
      Sum  : constant Real := Kw.Value + Kf.Value;
   begin
      if Base.Kind /= Errors.Success then
         return
           Single_Out
             (Base,
              [Zero, Zero, Zero],
              [Zero, Zero, Zero],
              [Zero, Zero, Zero],
              "000",
              Corr,
              Linked);
      end if;
      return
        Single_Out
          (Base,
           [Kw.Value, Kf.Value, R.Value],
           [Kw.Std_Dev, Kf.Std_Dev, R.Std_Dev],
           [Two * Kf.Value * Kf.Value / (R.Value * Sum * Sum),
            Two * Kw.Value * Kw.Value / (R.Value * Sum * Sum),
            -Base.Value / R.Value],
           "111",
           Corr,
           Linked);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Wall;

   function Wall_Rate_First_Order
     (Kw, Kf, Radius : Measured) return Single_Result
   is (Wall (Kw, Kf, Radius, [[Zero]], False));

   function Wall_Rate_First_Order
     (Kw, Kf, Radius : Measured; Corr : Matrix) return Single_Result
   is (Wall (Kw, Kf, Radius, Corr, True));

   function Travel
     (L, D, F : Measured; Corr : Matrix; Linked : Boolean)
      return Single_Result;
   function Travel
     (L, D, F : Measured; Corr : Matrix; Linked : Boolean) return Single_Result
   is
      Base : constant Scalar_Result :=
        Qual.Pipe_Travel_Time (L.Value, D.Value, F.Value);
   begin
      if Base.Kind /= Errors.Success then
         return
           Single_Out
             (Base,
              [Zero, Zero, Zero],
              [Zero, Zero, Zero],
              [Zero, Zero, Zero],
              "000",
              Corr,
              Linked);
      end if;
      return
        Single_Out
          (Base,
           [L.Value, D.Value, F.Value],
           [L.Std_Dev, D.Std_Dev, F.Std_Dev],
           [Base.Value / L.Value,
            Two * Base.Value / D.Value,
            -Base.Value / F.Value],
           "111",
           Corr,
           Linked);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Travel;

   function Pipe_Travel_Time
     (Length, Diameter, Flow : Measured) return Single_Result
   is (Travel (Length, Diameter, Flow, [[Zero]], False));

   function Pipe_Travel_Time
     (Length, Diameter, Flow : Measured; Corr : Matrix) return Single_Result
   is (Travel (Length, Diameter, Flow, Corr, True));

   --  Power law h = k |q|^e0 sign(q) x1^e1 x2^e2 x3^e3. Rows: [h, dh/dq].
   function Power_Pair
     (Base   : Pair_Result;
      X, Sd  : Real_Array;
      Exps   : Real_Array;
      Corr   : Matrix;
      Linked : Boolean) return Output_Result;
   function Power_Pair
     (Base   : Pair_Result;
      X, Sd  : Real_Array;
      Exps   : Real_Array;
      Corr   : Matrix;
      Linked : Boolean) return Output_Result
   is
      Result        : Output_Pair;
      Ok            : Boolean;
      H             : constant Real :=
        (if Base.Kind = Errors.Success then Base.Value (0) else Zero);
      Slope         : constant Real :=
        (if Base.Kind = Errors.Success then Base.Value (1) else Zero);
      Q             : constant Real := X (0);
      Near          : constant Boolean :=
        Sd (0) > Zero and then abs Q <= Two * Sd (0);
      Warn          : constant Natural :=
        First_Near (X (1 .. 3), Sd (1 .. 3), "111");
      GH, GG, Other : Real_Array (0 .. 3);
   begin
      for I in Sd'Range loop
         if not (Is_Finite (Sd (I)) and then Sd (I) >= Zero) then
            return (Kind => Errors.Invalid_Input, Error => Std_Error);
         end if;
      end loop;
      if Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return Overflow;
      end if;
      GH (0) := Slope;
      GG (0) :=
        (if Q = Zero
         then Real'Invalid_Value
         else (Exps (0) - One) * Slope / Q);
      for I in 1 .. 3 loop
         GH (I) := H * Exps (I) / X (I);
         GG (I) := Slope * Exps (I) / X (I);
      end loop;
      Other := GH;
      for I in 1 .. 3 loop
         Other (I) := -GH (I);
      end loop;
      Combine
        (H,
         Sd,
         GH,
         Other,
         Near,
         Zero,
         1,
         Corr,
         Linked,
         (if Warn > 0 then Warn + 1 else 0),
         Result (0),
         Ok);
      if not Ok then
         return Overflow;
      end if;
      if Near then
         Result (1) := Unavailable_Output (1);
      else
         Combine
           (Slope,
            Sd,
            GG,
            GG,
            False,
            Zero,
            1,
            Corr,
            Linked,
            (if Warn > 0 then Warn + 1 else 0),
            Result (1),
            Ok);
         if not Ok then
            return Overflow;
         end if;
      end if;
      return (Kind => Errors.Success, Value => Result);
   exception
      when Constraint_Error =>
         return Overflow;
   end Power_Pair;

   Hw_Exps      : constant Real_Array (0 .. 3) :=
     [Hw_Exponent,
      One,
      -Hw_Exponent * (Two + Hw_Radius_Exponent),
      -Hw_Exponent];
   Manning_Exps : constant Real_Array (0 .. 3) := [Two, One, -16.0 / 3.0, Two];

   function Hazen_Williams_Loss
     (Q, Length, Diameter, C : Measured) return Output_Result
   is (Power_Pair
         (Hw.Hazen_Williams_Loss
            (Q.Value, Length.Value, Diameter.Value, C.Value),
          [Q.Value, Length.Value, Diameter.Value, C.Value],
          [Q.Std_Dev, Length.Std_Dev, Diameter.Std_Dev, C.Std_Dev],
          Hw_Exps,
          [[Zero]],
          False));

   function Hazen_Williams_Loss
     (Q, Length, Diameter, C : Measured; Corr : Matrix) return Output_Result
   is (Power_Pair
         (Hw.Hazen_Williams_Loss
            (Q.Value, Length.Value, Diameter.Value, C.Value),
          [Q.Value, Length.Value, Diameter.Value, C.Value],
          [Q.Std_Dev, Length.Std_Dev, Diameter.Std_Dev, C.Std_Dev],
          Hw_Exps,
          Corr,
          True));

   function Manning_Loss
     (Q, Length, Diameter, N : Measured) return Output_Result
   is (Power_Pair
         (Man.Manning_Loss (Q.Value, Length.Value, Diameter.Value, N.Value),
          [Q.Value, Length.Value, Diameter.Value, N.Value],
          [Q.Std_Dev, Length.Std_Dev, Diameter.Std_Dev, N.Std_Dev],
          Manning_Exps,
          [[Zero]],
          False));

   function Manning_Loss
     (Q, Length, Diameter, N : Measured; Corr : Matrix) return Output_Result
   is (Power_Pair
         (Man.Manning_Loss (Q.Value, Length.Value, Diameter.Value, N.Value),
          [Q.Value, Length.Value, Diameter.Value, N.Value],
          [Q.Std_Dev, Length.Std_Dev, Diameter.Std_Dev, N.Std_Dev],
          Manning_Exps,
          Corr,
          True));

   Rhw_Exps : constant Real_Array (0 .. 3) :=
     [Real (1.852), One, -Real (4.87), -Real (1.852)];

   function Hazen_Williams_Loss_Rhw
     (Q, Length, Diameter, C : Measured) return Output_Result
   is (Power_Pair
         (Lawv.Hazen_Williams_Loss_Rhw
            (Q.Value, Length.Value, Diameter.Value, C.Value),
          [Q.Value, Length.Value, Diameter.Value, C.Value],
          [Q.Std_Dev, Length.Std_Dev, Diameter.Std_Dev, C.Std_Dev],
          Rhw_Exps,
          [[Zero]],
          False));

   function Hazen_Williams_Loss_Rhw
     (Q, Length, Diameter, C : Measured; Corr : Matrix) return Output_Result
   is (Power_Pair
         (Lawv.Hazen_Williams_Loss_Rhw
            (Q.Value, Length.Value, Diameter.Value, C.Value),
          [Q.Value, Length.Value, Diameter.Value, C.Value],
          [Q.Std_Dev, Length.Std_Dev, Diameter.Std_Dev, C.Std_Dev],
          Rhw_Exps,
          Corr,
          True));

   function Lag
     (Co, Cn, K, Tt, T : Measured; Corr : Matrix; Linked : Boolean)
      return Single_Result;
   function Lag
     (Co, Cn, K, Tt, T : Measured; Corr : Matrix; Linked : Boolean)
      return Single_Result
   is
      Base  : constant Scalar_Result :=
        Qual.Pipe_Step_Outlet_Lag
          (Co.Value, Cn.Value, K.Value, Tt.Value, T.Value);
      Sigma : constant Real_Array :=
        [Co.Std_Dev, Cn.Std_Dev, K.Std_Dev, Tt.Std_Dev, T.Std_Dev];
      Vals  : constant Real_Array :=
        [Co.Value, Cn.Value, K.Value, Tt.Value, T.Value];
      Out_1 : Output;
      Ok    : Boolean;
   begin
      for I in Sigma'Range loop
         if not (Is_Finite (Sigma (I)) and then Sigma (I) >= Zero) then
            return (Kind => Errors.Invalid_Input, Error => Std_Error);
         end if;
      end loop;
      if Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
      end if;
      declare
         function Ex (A : Real) return Real
         is (Exp (-(K.Value * A)));
         Left  : constant Real_Array (0 .. 4) :=
           [Ex (T.Value),
            Zero,
            -(T.Value * Co.Value * Ex (T.Value)),
            Zero,
            -(K.Value * Co.Value * Ex (T.Value))];
         Right : constant Real_Array (0 .. 4) :=
           [Zero,
            Ex (Tt.Value),
            -(Tt.Value * Cn.Value * Ex (Tt.Value)),
            -(K.Value * Cn.Value * Ex (Tt.Value)),
            Zero];
         Rho   : constant Real := (if Linked then Corr (3, 4) else Zero);
         Var_D : constant Real :=
           Sigma (3)
           * Sigma (3)
           + Sigma (4) * Sigma (4)
           - Two * Sigma (3) * Sigma (4) * Rho;
         Sd_D  : constant Real := Sqrt (if Var_D > Zero then Var_D else Zero);
         D     : constant Real := T.Value - Tt.Value;
         Near  : constant Boolean := Sd_D > Zero and then abs D <= Two * Sd_D;
         Early : constant Boolean := T.Value < Tt.Value;
      begin
         Combine
           (Base.Value,
            Sigma,
            (if Early then Left else Right),
            (if Early then Right else Left),
            Near,
            abs (Cn.Value - Co.Value) * Ex (Tt.Value),
            5,
            Corr,
            Linked,
            First_Near (Vals, Sigma, "11011"),
            Out_1,
            Ok);
      end;
      if not Ok then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
      end if;
      return (Kind => Errors.Success, Value => [0 => Out_1]);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Lag;

   function Pipe_Step_Outlet_Lag
     (C_Old, C_New, K, Travel_Time, Time : Measured) return Single_Result
   is (Lag (C_Old, C_New, K, Travel_Time, Time, [[Zero]], False));

   function Pipe_Step_Outlet_Lag
     (C_Old, C_New, K, Travel_Time, Time : Measured; Corr : Matrix)
      return Single_Result
   is (Lag (C_Old, C_New, K, Travel_Time, Time, Corr, True));

   function Pump_One
     (Flow, Head : Measured; Corr : Matrix; Linked : Boolean)
      return Output_Triple_Result;
   function Pump_One
     (Flow, Head : Measured; Corr : Matrix; Linked : Boolean)
      return Output_Triple_Result
   is
      Base   : constant Triples.Result :=
        Pmp.Pump_Curve_One_Point (Flow.Value, Head.Value);
      Q      : constant Real := Flow.Value;
      H      : constant Real := Head.Value;
      C      : Real := Zero;
      Grads  : Real_Array (0 .. 5) := [others => Zero];
      Result : Output_Triple;
   begin
      if Base.Kind = Errors.Success then
         C := Base.Value (1);
         Grads := [Zero, 4.0 / 3.0, -Two * C / Q, C / H, Zero, Zero];
      end if;
      for K in 0 .. 2 loop
         declare
            Item     : constant Real :=
              (if Base.Kind = Errors.Success then Base.Value (K) else Zero);
            One_Base : constant Scalar_Result :=
              (case Base.Kind is
                 when Errors.Success       =>
                   (Kind => Errors.Success, Value => Item),
                 when Errors.Invalid_Input =>
                   (Kind => Errors.Invalid_Input, Error => Base.Error),
                 when others               =>
                   (Kind  => Errors.No_Value,
                    Error => (Errors.No_Value, Overflow_Reason'Access)));
            Single   : constant Single_Result :=
              Single_Out
                (One_Base,
                 [Q, H],
                 [Flow.Std_Dev, Head.Std_Dev],
                 [0 => Grads (2 * K), 1 => Grads (2 * K + 1)],
                 "11",
                 Corr,
                 Linked);
         begin
            if Single.Kind = Errors.Invalid_Input then
               return (Kind => Errors.Invalid_Input, Error => Single.Error);
            elsif Single.Kind /= Errors.Success then
               return
                 (Kind  => Errors.No_Value,
                  Error => (Errors.No_Value, Overflow_Reason'Access));
            end if;
            Result (K) := Single.Value (0);
         end;
      end loop;
      return (Kind => Errors.Success, Value => Result);
   end Pump_One;

   function Pump_Curve_One_Point
     (Flow, Head : Measured) return Output_Triple_Result
   is (Pump_One (Flow, Head, [[Zero]], False));

   function Pump_Curve_One_Point
     (Flow, Head : Measured; Corr : Matrix) return Output_Triple_Result
   is (Pump_One (Flow, Head, Corr, True));

   function Gain
     (Curve    : Measured_Triple;
      Speed, Q : Measured;
      Corr     : Matrix;
      Linked   : Boolean) return Output_Result;
   function Gain
     (Curve    : Measured_Triple;
      Speed, Q : Measured;
      Corr     : Matrix;
      Linked   : Boolean) return Output_Result
   is
      Base : constant Pair_Result :=
        Pmp.Pump_Gain
          ([Curve (0).Value, Curve (1).Value, Curve (2).Value],
           Speed.Value,
           Q.Value);
      Sd   : constant Real_Array :=
        [Curve (0).Std_Dev,
         Curve (1).Std_Dev,
         Curve (2).Std_Dev,
         Speed.Std_Dev,
         Q.Std_Dev];
      X    : constant Real_Array :=
        [Curve (0).Value,
         Curve (1).Value,
         Curve (2).Value,
         Speed.Value,
         Q.Value];
   begin
      for I in Sd'Range loop
         if not (Is_Finite (Sd (I)) and then Sd (I) >= Zero) then
            return (Kind => Errors.Invalid_Input, Error => Std_Error);
         end if;
      end loop;
      if Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return Overflow;
      end if;
      declare
         A     : constant Real := X (0);
         B     : constant Real := X (1);
         E     : constant Real := X (2);
         V     : constant Real := X (3);
         F     : constant Real := X (4);
         U     : constant Real := Powf (V, Two - E);
         Qe    : constant Real := Powf (F, E);
         Qe1   : constant Real := Powf (F, E - One);
         Ratio : constant Real := Ln (F) - Ln (V);
         Vp    : constant Real := Powf (V, One - E);
      begin
         return
           Build
             (Values => [Base.Value (0), Base.Value (1)],
              Sigma  => Sd,
              Rows   =>
                [V * V,
                 -(U * Qe),
                 -(B * U * (Qe * Ratio)),
                 Two * V * A - B * (Two - E) * Vp * Qe,
                 -(B * E * U * Qe1),
                 Zero,
                 -(E * U * Qe1),
                 -(B * U * (Qe1 * (One + E * Ratio))),
                 -(B * E * (Two - E) * Vp * Qe1),
                 -(E * (E - One) * (B * U) * Powf (F, E - Two))],
              Corr   => Corr,
              Linked => Linked,
              Near   => First_Near (X, Sd, "11111"));
      end;
   exception
      when Constraint_Error =>
         return Overflow;
   end Gain;

   function Pump_Gain
     (Curve : Measured_Triple; Speed, Q : Measured) return Output_Result
   is (Gain (Curve, Speed, Q, [[Zero]], False));

   function Pump_Gain
     (Curve : Measured_Triple; Speed, Q : Measured; Corr : Matrix)
      return Output_Result
   is (Gain (Curve, Speed, Q, Corr, True));

   function Inverse
     (Curve       : Measured_Triple;
      Speed, Head : Measured;
      Corr        : Matrix;
      Linked      : Boolean) return Output_Result;
   function Inverse
     (Curve       : Measured_Triple;
      Speed, Head : Measured;
      Corr        : Matrix;
      Linked      : Boolean) return Output_Result
   is
      Base : constant Pair_Result :=
        Pmp.Pump_Flow_At_Head
          ([Curve (0).Value, Curve (1).Value, Curve (2).Value],
           Speed.Value,
           Head.Value);
      Sd   : constant Real_Array :=
        [Curve (0).Std_Dev,
         Curve (1).Std_Dev,
         Curve (2).Std_Dev,
         Speed.Std_Dev,
         Head.Std_Dev];
      X    : constant Real_Array :=
        [Curve (0).Value,
         Curve (1).Value,
         Curve (2).Value,
         Speed.Value,
         Head.Value];
   begin
      for I in Sd'Range loop
         if not (Is_Finite (Sd (I)) and then Sd (I) >= Zero) then
            return (Kind => Errors.Invalid_Input, Error => Std_Error);
         end if;
      end loop;
      if Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return Overflow;
      end if;
      declare
         A    : constant Real := X (0);
         B    : constant Real := X (1);
         E    : constant Real := X (2);
         V    : constant Real := X (3);
         Q    : constant Real := Base.Value (0);
         G    : constant Real := Base.Value (1);
         D    : constant Real := V * V * A - X (4);
         Dd   : constant Real_Array := [V * V, Zero, Zero, Two * V * A, -One];
         Ln_R : constant Real := Ln (V) - Ln (Q);
         Rows : Real_Array (0 .. 9);
         Near : Natural := First_Near (X, Sd, "11111");
      begin
         for I in 0 .. 4 loop
            declare
               Di : constant Real := Dd (I);
               Dq : Real := Q * Di / (E * D);
               Dl : constant Real := (if I = 2 then One / E else Zero);
            begin
               case I is
                  when 1      =>
                     Dq := Dq - Q / (E * B);

                  when 2      =>
                     Dq := Dq + Q * Ln_R / E;

                  when 3      =>
                     Dq := Dq - Q * (Two - E) / (E * V);

                  when others =>
                     null;
               end case;
               Rows (I) := Dq;
               Rows (5 + I) := G * (Dq / Q - Dl - Di / D);
            end;
         end loop;
         if Near = 0 then
            declare
               Sd_D : constant Real := Sqrt (Variance (Dd, Sd));
            begin
               if Sd_D > Zero and then D <= Two * Sd_D then
                  Near := 5;
               end if;
            end;
         end if;
         return
           Build
             (Values => [Q, G],
              Sigma  => Sd,
              Rows   => Rows,
              Corr   => Corr,
              Linked => Linked,
              Near   => Near);
      end;
   exception
      when Constraint_Error =>
         return Overflow;
   end Inverse;

   function Pump_Flow_At_Head
     (Curve : Measured_Triple; Speed, Head : Measured) return Output_Result
   is (Inverse (Curve, Speed, Head, [[Zero]], False));

   function Pump_Flow_At_Head
     (Curve : Measured_Triple; Speed, Head : Measured; Corr : Matrix)
      return Output_Result
   is (Inverse (Curve, Speed, Head, Corr, True));

   --  Gradient of the outflow concentration: with b = inflow dt / v,
   --  x = (inflow - outflow) dt / v and w (x) = ln (1 + x) / x the ratio is
   --  exp (-b w (x)); the formula is analytic across inflow = outflow.
   function Cmix_Gradient (P : Real_Array) return Real_Array;
   function Cmix_Gradient (P : Real_Array) return Real_Array is
      V      : constant Real := P (0);
      Inflow : constant Real := P (3);
      Dt     : constant Real := P (5);
      Net    : constant Real := Inflow - P (4);
      Xx     : constant Real := Net * Dt / V;
      Small  : constant Boolean := abs Xx < 1.0E-4;
      W      : constant Real :=
        (if Small
         then One - Xx / Two + Xx * Xx / 3.0 - Xx * Xx * Xx / 4.0
         else Ln_1p (Xx) / Xx);
      Dw     : constant Real :=
        (if Small
         then -0.5 + Two * Xx / 3.0 - 0.75 * Xx * Xx
         else (Xx / (One + Xx) - Ln_1p (Xx)) / (Xx * Xx));
      B      : constant Real := Inflow * Dt / V;
      Ratio  : constant Real := Exp (-(B * W));
      Diff   : constant Real := P (1) - P (2);

      function D_Ratio (Db, Dx : Real) return Real
      is (-(Ratio * (W * Db + B * Dw * Dx)));
   begin
      return
        [Diff * D_Ratio (-B / V, -Xx / V),
         Ratio,
         One - Ratio,
         Diff * D_Ratio (Dt / V, Dt / V),
         Diff * D_Ratio (Zero, -Dt / V),
         Diff * D_Ratio (Inflow / V, Net / V)];
   end Cmix_Gradient;

   function Cmix
     (X : Real_Array; Sd : Real_Array; Corr : Matrix; Linked : Boolean)
      return Single_Result;
   function Cmix
     (X : Real_Array; Sd : Real_Array; Corr : Matrix; Linked : Boolean)
      return Single_Result
   is
      Base : constant Scalar_Result :=
        Qual.Tank_Cmix_Step (X (0), X (1), X (2), X (3), X (4), X (5));
   begin
      if Base.Kind /= Errors.Success then
         return
           Single_Out
             (Base,
              [Zero, Zero, Zero, Zero, Zero, Zero],
              Sd,
              [Zero, Zero, Zero, Zero, Zero, Zero],
              "000000",
              Corr,
              Linked);
      end if;
      declare
         Res   : Single_Result :=
           Single_Out (Base, X, Sd, Cmix_Gradient (X), "111111", Corr, Linked);
         Rho   : constant Real := (if Linked then Corr (3, 4) else Zero);
         Var_N : constant Real :=
           Sd (3) * Sd (3) + Sd (4) * Sd (4) - Two * Sd (3) * Sd (4) * Rho;
         Sd_N  : constant Real := Sqrt (if Var_N > Zero then Var_N else Zero);
      begin
         if Res.Kind = Errors.Success
           and then Sd_N > Zero
           and then abs (X (3) - X (4)) <= Two * Sd_N
           and then Res.Value (0).Kind = None
         then
            Res.Value (0).Kind := Near_Limit;
            Res.Value (0).Pos := 4;
         end if;
         return Res;
      end;
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Cmix;

   function Tank_Cmix_Step
     (Volume, Conc, C_In, Inflow, Outflow, Dt : Measured) return Single_Result
   is (Cmix
         ([Volume.Value,
           Conc.Value,
           C_In.Value,
           Inflow.Value,
           Outflow.Value,
           Dt.Value],
          [Volume.Std_Dev,
           Conc.Std_Dev,
           C_In.Std_Dev,
           Inflow.Std_Dev,
           Outflow.Std_Dev,
           Dt.Std_Dev],
          [[Zero]],
          False));

   function Tank_Cmix_Step
     (Volume, Conc, C_In, Inflow, Outflow, Dt : Measured; Corr : Matrix)
      return Single_Result
   is (Cmix
         ([Volume.Value,
           Conc.Value,
           C_In.Value,
           Inflow.Value,
           Outflow.Value,
           Dt.Value],
          [Volume.Std_Dev,
           Conc.Std_Dev,
           C_In.Std_Dev,
           Inflow.Std_Dev,
           Outflow.Std_Dev,
           Dt.Std_Dev],
          Corr,
          True));

   function Valid_Low (V, Sd : Real) return Boolean
   is (Sd > Zero and then V - Two * Sd < Zero);

   --  Pressure_Demand. A region is the value and gradient of [q, slope].
   type Region is record
      V : Real_Array (0 .. 1);
      G : Matrix (0 .. 1, 0 .. 4);
   end record;
   type Region_List is array (Natural range 0 .. 2) of Region;

   function Ln0 (X : Real) return Real
   is (if X > Zero then Ln (X) else Real'Invalid_Value);

   --  The middle region (p_min < p < p_required) at pressure P.
   function Demand_Mid (R, G, Pmin, Pre, P : Real) return Region;
   function Demand_Mid (R, G, Pmin, Pre, P : Real) return Region is
      W      : constant Real := Pre - Pmin;
      X      : constant Real := (P - Pmin) / W;
      T      : constant Real := Pow0 (X, G - One);
      T2     : constant Real := Pow0 (X, G - Two);
      Q      : constant Real := Mul (R, Mul (T, X));
      Slope  : constant Real := Mul (Mul (G, R), T) / W;
      Lx     : constant Real := Ln0 (X);
      Dx     : constant Real_Array (0 .. 4) :=
        [Zero, (X - One) / W, -X / W, One / W, Zero];
      Dw     : constant Real_Array (0 .. 4) :=
        [Zero, One / (W * W), -One / (W * W), Zero, Zero];
      Result : Region;
   begin
      Result.V := [Q, Slope];
      for I in 0 .. 4 loop
         Result.G (0, I) := Mul (Mul (G, R), Mul (T, Dx (I)));
         Result.G (1, I) :=
           Mul (Mul (G * (G - One), R), Mul (T2, Dx (I)))
           / W
           + Mul (Mul (G, R), Mul (T, Dw (I)));
      end loop;
      Result.G (0, 0) := Result.G (0, 0) + Pow0 (X, G);
      Result.G (1, 0) := Result.G (1, 0) + Mul (G, T) / W;
      Result.G (0, 4) := Result.G (0, 4) + Mul (Q, Lx);
      Result.G (1, 4) := Result.G (1, 4) + Mul (Mul (R, T) / W, One + G * Lx);
      return Result;
   end Demand_Mid;

   function Row_Of (Item : Region; K : Natural) return Real_Array;
   function Row_Of (Item : Region; K : Natural) return Real_Array is
      Result : Real_Array (0 .. 4);
   begin
      for I in Result'Range loop
         Result (I) := Item.G (K, I);
      end loop;
      return Result;
   end Row_Of;

   function Sigma_Diff
     (Sd : Real_Array; Corr : Matrix; Linked : Boolean; A, B : Natural)
      return Real;
   function Sigma_Diff
     (Sd : Real_Array; Corr : Matrix; Linked : Boolean; A, B : Natural)
      return Real
   is
      Rho : constant Real := (if Linked then Corr (A, B) else Zero);
      Var : constant Real :=
        Sd (A) * Sd (A) + Sd (B) * Sd (B) - Two * Rho * Sd (A) * Sd (B);
   begin
      return (if Var > Zero then Sqrt (Var) else Zero);
   end Sigma_Diff;

   --  Output K of Pressure_Demand from the regions that are near.
   procedure Demand_Output
     (Value  : Real;
      Sigma  : Real_Array;
      Sides  : Region_List;
      Count  : Positive;
      K      : Natural;
      Step   : Real;
      Seam   : Natural;
      Warn   : Natural;
      Corr   : Matrix;
      Linked : Boolean;
      Result : out Output;
      Ok     : out Boolean);
   procedure Demand_Output
     (Value  : Real;
      Sigma  : Real_Array;
      Sides  : Region_List;
      Count  : Positive;
      K      : Natural;
      Step   : Real;
      Seam   : Natural;
      Warn   : Natural;
      Corr   : Matrix;
      Linked : Boolean;
      Result : out Output;
      Ok     : out Boolean)
   is
      Best : Natural := 0;
      Top  : Real := Zero;
   begin
      for S in 0 .. Count - 1 loop
         declare
            G : constant Real_Array := Row_Of (Sides (S), K);
            V : constant Real :=
              (if Linked
               then Variance (G, Sigma, Corr)
               else Variance (G, Sigma));
         begin
            for I in G'Range loop
               if (Sigma (I) > Zero or else Linked)
                 and then not Is_Finite (G (I))
               then
                  Ok := True;
                  Result := Unavailable_Output (I + 1);
                  return;
               end if;
            end loop;
            if Sqrt (V) > Top then
               Top := Sqrt (V);
               Best := S;
            end if;
         end;
      end loop;
      declare
         G : constant Real_Array := Row_Of (Sides (Best), K);
      begin
         Combine
           (Value,
            Sigma,
            G,
            G,
            Count > 1,
            Step,
            Seam,
            Corr,
            Linked,
            Warn,
            Result,
            Ok);
      end;
   end Demand_Output;

   --  The regions that the demand output combines: the nominal region first,
   --  then each other region that is near.
   procedure Pick_Regions
     (Nominal            : Natural;
      Near_Min, Near_Max : Boolean;
      Low, Mid, High     : Region;
      Pick               : out Region_List;
      Count              : out Positive);
   procedure Pick_Regions
     (Nominal            : Natural;
      Near_Min, Near_Max : Boolean;
      Low, Mid, High     : Region;
      Pick               : out Region_List;
      Count              : out Positive) is
   begin
      Pick := [others => Low];
      Count := 1;
      Pick (0) :=
        (case Nominal is
           when 0      => Low,
           when 1      => Mid,
           when others => High);
      for Kind in 0 .. 2 loop
         if Kind /= Nominal
           and then (case Kind is
                       when 0      => Near_Min,
                       when 1      => Near_Min or else Near_Max,
                       when others => Near_Max)
         then
            Pick (Count) :=
              (case Kind is
                 when 0      => Low,
                 when 1      => Mid,
                 when others => High);
            Count := Count + 1;
         end if;
      end loop;
   end Pick_Regions;

   --  The corner step at the seams, for each of the two outputs.
   function Seam_Steps
     (X                  : Real_Array;
      Near_Min, Near_Max : Boolean;
      High               : Region) return Real_Array;
   function Seam_Steps
     (X                  : Real_Array;
      Near_Min, Near_Max : Boolean;
      High               : Region) return Real_Array
   is
      Req  : constant Real := X (0);
      Pmin : constant Real := X (1);
      Pre  : constant Real := X (2);
      Step : Real_Array (0 .. 1) := [Zero, Zero];
   begin
      if Near_Min then
         for K in 0 .. 1 loop
            Step (K) :=
              Real'Max
                (Step (K),
                 abs (Demand_Mid (Req, X (4), Pmin, Pre, Pmin).V (K)));
         end loop;
      end if;
      if Near_Max then
         for K in 0 .. 1 loop
            Step (K) :=
              Real'Max
                (Step (K),
                 abs (High.V (K)
                      - Demand_Mid (Req, X (4), Pmin, Pre, Pre).V (K)));
         end loop;
      end if;
      return Step;
   end Seam_Steps;

   function Demand
     (X, Sd : Real_Array; Corr : Matrix; Linked : Boolean)
      return Output_Result;
   function Demand
     (X, Sd : Real_Array; Corr : Matrix; Linked : Boolean) return Output_Result
   is
      Base     : constant Pair_Result :=
        Dem.Pressure_Demand (X (0), X (1), X (2), X (3), X (4));
      Req      : constant Real := X (0);
      Pmin     : constant Real := X (1);
      Pre      : constant Real := X (2);
      P        : constant Real := X (3);
      Near_Min : Boolean;
      Near_Max : Boolean;
      Warn     : Natural := 0;
      Low      : Region;
      High     : Region;
      Mid      : Region;
      Pick     : Region_List;
      Count    : Positive;
      Nominal  : Natural;
      Result   : Output_Pair;
      Ok       : Boolean;
      Step     : Real_Array (0 .. 1);
      Seam     : Natural;
   begin
      if not (for all I in 0 .. 4 =>
                Sd (I) >= Zero and then Is_Finite (Sd (I)))
      then
         return (Kind => Errors.Invalid_Input, Error => Std_Error);
      elsif Base.Kind = Errors.Invalid_Input then
         return (Kind => Errors.Invalid_Input, Error => Base.Error);
      elsif Base.Kind /= Errors.Success then
         return Overflow;
      end if;
      declare
         Sm : constant Real := Sigma_Diff (Sd, Corr, Linked, 3, 1);
         Sx : constant Real := Sigma_Diff (Sd, Corr, Linked, 3, 2);
      begin
         Near_Min := Sm > Zero and then abs (P - Pmin) <= Two * Sm;
         Near_Max := Sx > Zero and then abs (P - Pre) <= Two * Sx;
      end;
      Low.V := [Zero, Zero];
      Low.G := [others => [others => Zero]];
      High := Low;
      High.V := [Req, Zero];
      High.G (0, 0) := One;
      Mid :=
        Demand_Mid (Req, X (4), Pmin, Pre, Real'Min (Real'Max (P, Pmin), Pre));
      Nominal := (if P <= Pmin then 0 elsif P >= Pre then 2 else 1);
      Pick_Regions (Nominal, Near_Min, Near_Max, Low, Mid, High, Pick, Count);
      Step := Seam_Steps (X, Near_Min, Near_Max, High);
      Seam := (if Near_Min then 2 else 3);
      if Valid_Low (Req, Sd (0)) then
         Warn := 1;
      elsif Valid_Low (X (4), Sd (4)) then
         Warn := 5;
      end if;
      for K in 0 .. 1 loop
         Demand_Output
           (Base.Value (K),
            Sd,
            Pick,
            Count,
            K,
            Step (K),
            Seam,
            Warn,
            Corr,
            Linked,
            Result (K),
            Ok);
         if not Ok then
            return Overflow;
         end if;
      end loop;
      return (Kind => Errors.Success, Value => Result);
   exception
      when Constraint_Error =>
         return Overflow;
   end Demand;

   function Pressure_Demand
     (Required, P_Min, P_Required, Pressure, Exponent : Measured)
      return Output_Result
   is (Demand
         ([Required.Value,
           P_Min.Value,
           P_Required.Value,
           Pressure.Value,
           Exponent.Value],
          [Required.Std_Dev,
           P_Min.Std_Dev,
           P_Required.Std_Dev,
           Pressure.Std_Dev,
           Exponent.Std_Dev],
          [[Zero]],
          False));

   function Pressure_Demand
     (Required, P_Min, P_Required, Pressure, Exponent : Measured;
      Corr                                            : Matrix)
      return Output_Result
   is (Demand
         ([Required.Value,
           P_Min.Value,
           P_Required.Value,
           Pressure.Value,
           Exponent.Value],
          [Required.Std_Dev,
           P_Min.Std_Dev,
           P_Required.Std_Dev,
           Pressure.Std_Dev,
           Exponent.Std_Dev],
          Corr,
          True));
end Ricemath_Fluid_Network.Uncertain;
