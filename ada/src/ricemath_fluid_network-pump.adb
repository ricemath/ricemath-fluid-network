with Ada.Numerics;
with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Pump
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order; native powers can raise overflow.
   pragma Validity_Checks (Off);
   use type Errors.Status_Kind;
   package Check is new Ricemath_Fluid_Network.Checks;
   use Ricemath_Fluid_Network_Texts;
   Three      : constant Real := 3.0;
   Four       : constant Real := 4.0;
   Not_Finite : exception;

   function Overflow_Pair return Pair_Result;
   function Overflow_Triple return Triple_Result;
   function Pow (X, Y : Real) return Real;
   function Finite_Triple (Value : Triple) return Triple_Result;
   function Invalid_Triple
     (Name, Reason : not null Errors.Text_Access) return Triple_Result;
   function Check_Points (Item : Points) return Triple_Result;
   function Invalid_Pair
     (Name, Reason : not null Errors.Text_Access) return Pair_Result;

   function Overflow_Pair return Pair_Result
   is (Kind  => Errors.No_Value,
       Error => (Errors.No_Value, Overflow_Reason'Access));

   function Overflow_Triple return Triple_Result
   is (Kind  => Errors.No_Value,
       Error => (Errors.No_Value, Overflow_Reason'Access));

   --  Rust powf: x^0 = 1 and 0^negative is not finite.
   function Pow (X, Y : Real) return Real is
   begin
      if Y = Zero then
         return One;
      elsif X = Zero then
         if Y < Zero then
            raise Not_Finite;
         end if;
         return Zero;
      end if;
      return Powf (X, Y);
   end Pow;

   function Finite_Triple (Value : Triple) return Triple_Result
   is (if Is_Finite (Value (0))
         and then Is_Finite (Value (1))
         and then Is_Finite (Value (2))
       then (Kind => Errors.Success, Value => Value)
       else Overflow_Triple);

   function Invalid_Triple
     (Name, Reason : not null Errors.Text_Access) return Triple_Result
   is (Kind  => Errors.Invalid_Input,
       Error => (Errors.Invalid_Input, Reason, Name));

   function Pump_Curve_One_Point (Flow, Head : Real) return Triple_Result is
   begin
      if not Check.Positive (Flow) then
         return Invalid_Triple (Flow_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (Head) then
         return Invalid_Triple (Head_Name'Access, Positive_Reason'Access);
      end if;
      return
        Finite_Triple ([Four * Head / Three, Head / Flow / Flow / Three, Two]);
   exception
      when Constraint_Error =>
         return Overflow_Triple;
   end Pump_Curve_One_Point;

   function Check_Points (Item : Points) return Triple_Result is
   begin
      for Point of Item loop
         for Value of Point loop
            if not Is_Finite (Value) then
               return
                 Invalid_Triple (Points_Name'Access, Finite_Reason'Access);
            end if;
         end loop;
      end loop;
      if Item (0) (0) = Zero
        and then Item (1) (0) > Zero
        and then Item (1) (0) < Item (2) (0)
        and then Item (0) (1) > Item (1) (1)
        and then Item (1) (1) > Item (2) (1)
        and then Item (2) (1) >= Zero
      then
         return (Kind => Errors.Success, Value => [0.0, 0.0, 0.0]);
      end if;
      return Invalid_Triple (Points_Name'Access, Points_Reason'Access);
   end Check_Points;

   function Pump_Curve_Three_Points (Item : Points) return Triple_Result is
      Checked                                       : constant Triple_Result :=
        Check_Points (Item);
      Head_Ratio, Flow_Ratio, Exponent, Coefficient : Real;
   begin
      if Checked.Kind /= Errors.Success then
         return Checked;
      end if;
      Head_Ratio :=
        (Item (1) (1) - Item (2) (1)) / (Item (0) (1) - Item (1) (1));
      Flow_Ratio := (Item (2) (0) - Item (1) (0)) / Item (1) (0);
      Exponent := Ln_1p (Head_Ratio) / Ln_1p (Flow_Ratio);
      Coefficient :=
        (Item (0) (1) - Item (1) (1)) / Pow (Item (1) (0), Exponent);
      return Finite_Triple ([Item (0) (1), Coefficient, Exponent]);
   exception
      when Constraint_Error | Not_Finite | Ada.Numerics.Argument_Error =>
         return Overflow_Triple;
   end Pump_Curve_Three_Points;

   function Invalid_Pair
     (Name, Reason : not null Errors.Text_Access) return Pair_Result
   is (Check.Invalid (Name, Reason));

   function Pump_Gain (Curve : Triple; Speed, Q : Real) return Pair_Result is
      S2, U, T, Head : Real;
   begin
      if not Check.Positive (Curve (0)) or else not Check.Positive (Curve (2))
      then
         return Invalid_Pair (Curve_Name'Access, Positive_Reason'Access);
      elsif not Check.Non_Negative (Curve (1)) then
         return Invalid_Pair (Curve_Name'Access, Non_Negative_Reason'Access);
      elsif not Check.Positive (Speed) then
         return Invalid_Pair (Speed_Name'Access, Positive_Reason'Access);
      elsif not Check.Non_Negative (Q) then
         return Invalid_Pair (Q_Name'Access, Non_Negative_Reason'Access);
      end if;
      S2 := Speed * Speed;
      U := Pow (Speed, Two - Curve (2));
      T := Pow (Q, Curve (2) - One);
      Head := S2 * Curve (0) - Curve (1) * U * (T * Q);
      return Check.Values ([Head, -(Curve (2) * Curve (1) * U * T)]);
   exception
      when Constraint_Error | Not_Finite | Ada.Numerics.Argument_Error =>
         return Overflow_Pair;
   end Pump_Gain;

   function Pump_Flow_At_Head
     (Curve : Triple; Speed, Head : Real) return Pair_Result
   is
      S2, U, D, Flow : Real;
   begin
      if not Check.Positive (Curve (0))
        or else not Check.Positive (Curve (1))
        or else not Check.Positive (Curve (2))
      then
         return Invalid_Pair (Curve_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (Speed) then
         return Invalid_Pair (Speed_Name'Access, Positive_Reason'Access);
      elsif not Check.Non_Negative (Head) then
         return Invalid_Pair (Head_Name'Access, Non_Negative_Reason'Access);
      end if;
      S2 := Speed * Speed;
      U := Pow (Speed, Two - Curve (2));
      D := S2 * Curve (0) - Head;
      if D <= Zero then
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Shutoff_Reason'Access));
      end if;
      Flow := Pow (D / (Curve (1) * U), One / Curve (2));
      return Check.Values ([Flow, -(Flow / (Curve (2) * D))]);
   exception
      when Constraint_Error | Not_Finite | Ada.Numerics.Argument_Error =>
         return Overflow_Pair;
   end Pump_Flow_At_Head;
end Ricemath_Fluid_Network.Pump;
