with Ricemath_Fluid_Network.Minor;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Uncertain
  with SPARK_Mode => Off
is
   pragma Validity_Checks (Off);
   package Plain is new Ricemath_Fluid_Network.Minor;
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
       Pos         => Position);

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

   --  Rows holds two gradients of three entries, row by row.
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
      Result : Output_Pair;
   begin
      for Row in 0 .. 1 loop
         declare
            G   : constant Real_Array (0 .. 2) :=
              [Rows (3 * Row), Rows (3 * Row + 1), Rows (3 * Row + 2)];
            Var : constant Real :=
              (if Linked
               then Variance (G, Sigma, Corr)
               else Variance (G, Sigma));
         begin
            if not Is_Finite (Values (Row))
              or else not Is_Finite (Var)
              or else Var < Zero
            then
               return
                 (Kind  => Errors.No_Value,
                  Error => (Errors.No_Value, Overflow_Reason'Access));
            end if;
            Result (Row) :=
              (Raw_Value   => Values (Row),
               Raw_Std_Dev => Sqrt (Var),
               Kind        => (if Near > 0 then Near_Limit else None),
               Pos         => Near);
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
end Ricemath_Fluid_Network.Uncertain;
