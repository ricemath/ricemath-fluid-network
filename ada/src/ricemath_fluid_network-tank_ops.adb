with Ada.Numerics;
with Ricemath_Fluid_Network.Model;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Tank_Ops
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order of operations.
   pragma Validity_Checks (Off);
   use type Errors.Status_Kind;
   package Geometry is new Ricemath_Fluid_Network.Model;
   use Ricemath_Fluid_Network_Texts;

   function Invalid
     (Name, Reason : not null Errors.Text_Access) return Scalar_Result;
   function Overflow return Scalar_Result;
   function Finite (Value : Real) return Scalar_Result;
   function Is_Positive (Value : Real) return Boolean;
   function Check_Tank (Item : Tank) return Scalar_Result;
   function Check_Level (Item : Tank; Level : Real) return Scalar_Result;
   function Clamp (New_Level, Low, High : Real) return Real;
   function Factor_At (Factors : Real_Array; Index : Real) return Real;
   function Check_Curve (Item : Curve) return Scalar_Result;
   function Curve_Value
     (Item     : Curve;
      X        : Real;
      By_Level : Boolean;
      Name     : not null Errors.Text_Access) return Scalar_Result;

   function Invalid
     (Name, Reason : not null Errors.Text_Access) return Scalar_Result
   is (Kind  => Errors.Invalid_Input,
       Error => (Errors.Invalid_Input, Reason, Name));

   function Overflow return Scalar_Result
   is (Kind  => Errors.No_Value,
       Error => (Errors.No_Value, Overflow_Reason'Access));

   function Finite (Value : Real) return Scalar_Result
   is (if Is_Finite (Value)
       then (Kind => Errors.Success, Value => Value)
       else Overflow);

   function Is_Positive (Value : Real) return Boolean
   is (Is_Finite (Value) and then Value > Zero);

   --  The tank check as a result; Success means the tank is valid.
   function Check_Tank (Item : Tank) return Scalar_Result is
      Status : constant Error_Status := Geometry.Check (Item);
   begin
      return
        (case Status.Kind is
           when Errors.Invalid_Input => (Errors.Invalid_Input, Status),
           when others               => (Errors.Success, Zero));
   end Check_Tank;

   function Check_Level (Item : Tank; Level : Real) return Scalar_Result
   is (if Is_Finite (Level)
         and then Level >= Item.Min_Level
         and then Level <= Item.Max_Level
       then (Kind => Errors.Success, Value => Zero)
       else Invalid (Level_Name'Access, Level_Reason'Access));

   function Clamp (New_Level, Low, High : Real) return Real
   is (if New_Level < Low
       then Low
       elsif New_Level > High
       then High
       else New_Level);

   --  Walk the slice with a float counter, as the Rust code does.
   function Factor_At (Factors : Real_Array; Index : Real) return Real is
      Left   : Real := Index;
      Chosen : Real := Zero;
   begin
      for Factor of Factors loop
         if Left >= Zero and then Left < One then
            Chosen := Factor;
         end if;
         Left := Left - One;
      end loop;
      return Chosen;
   end Factor_At;

   function Tank_Area (Item : Tank) return Scalar_Result is
      Checked : constant Scalar_Result := Check_Tank (Item);
   begin
      return
        (if Checked.Kind /= Errors.Success
         then Checked
         else Finite (Geometry.Area (Item.Diameter)));
   exception
      when Constraint_Error =>
         return Overflow;
   end Tank_Area;

   function Tank_Volume (Item : Tank; Level : Real) return Scalar_Result is
      Checked : Scalar_Result := Check_Tank (Item);
   begin
      if Checked.Kind /= Errors.Success then
         return Checked;
      end if;
      Checked := Check_Level (Item, Level);
      return
        (if Checked.Kind /= Errors.Success
         then Checked
         else Finite (Geometry.Area (Item.Diameter) * Level));
   exception
      when Constraint_Error =>
         return Overflow;
   end Tank_Volume;

   function Tank_Step
     (Item : Tank; Level, Inflow, Dt : Real) return Scalar_Result
   is
      Checked : Scalar_Result := Check_Tank (Item);
   begin
      if Checked.Kind /= Errors.Success then
         return Checked;
      end if;
      Checked := Check_Level (Item, Level);
      if Checked.Kind /= Errors.Success then
         return Checked;
      elsif not Is_Finite (Inflow) then
         return Invalid (Inflow_Name'Access, Finite_Reason'Access);
      elsif not Is_Positive (Dt) then
         return Invalid (Dt_Name'Access, Positive_Reason'Access);
      end if;
      return
        Finite
          (Clamp
             (Level + Inflow * Dt / Geometry.Area (Item.Diameter),
              Item.Min_Level,
              Item.Max_Level));
   exception
      when Constraint_Error =>
         return Overflow;
   end Tank_Step;

   function Pattern_Factor
     (Factors : Real_Array; Step, Time : Real) return Scalar_Result
   is
      I, N, M : Real;
   begin
      if Factors'Length = 0 then
         return Invalid (Factors_Name'Access, Factors_Reason'Access);
      end if;
      for Factor of Factors loop
         if not (Is_Finite (Factor) and then Factor >= Zero) then
            return Invalid (Factors_Name'Access, Non_Negative_Reason'Access);
         end if;
      end loop;
      if not Is_Positive (Step) then
         return Invalid (Step_Name'Access, Positive_Reason'Access);
      elsif not (Is_Finite (Time) and then Time >= Zero) then
         return Invalid (Time_Name'Access, Non_Negative_Reason'Access);
      end if;
      I := Floor (Time / Step);
      N := Zero;
      for Factor of Factors loop
         N := N + One;
      end loop;
      M := I - N * Floor (I / N);
      if not Is_Finite (M) then
         return Overflow;
      end if;
      return Finite (Factor_At (Factors, M));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Overflow;
   end Pattern_Factor;

   function Check_Curve (Item : Curve) return Scalar_Result is
   begin
      if Item'Length < 2 then
         return Invalid (Curve_Name'Access, Short_Curve_Reason'Access);
      end if;
      for K in Item'Range loop
         for Value of Item (K) loop
            if not (Is_Finite (Value) and then Value >= Zero) then
               return Invalid (Curve_Name'Access, Non_Negative_Reason'Access);
            end if;
         end loop;
         if K > Item'First
           and then (Item (K) (0) <= Item (K - 1) (0)
                     or else Item (K) (1) <= Item (K - 1) (1))
         then
            return Invalid (Curve_Name'Access, Increase_Reason'Access);
         end if;
      end loop;
      return (Kind => Errors.Success, Value => Zero);
   end Check_Curve;

   --  Interpolate y at x; By_Level selects the (level, volume) direction.
   function Curve_Value
     (Item     : Curve;
      X        : Real;
      By_Level : Boolean;
      Name     : not null Errors.Text_Access) return Scalar_Result
   is
      Checked                        : constant Scalar_Result :=
        Check_Curve (Item);
      Have                           : Boolean := False;
      Left_X, Left_Y, Next_X, Next_Y : Real := Zero;
   begin
      if Checked.Kind /= Errors.Success then
         return Checked;
      elsif not Is_Finite (X) then
         return Invalid (Name, Finite_Reason'Access);
      end if;
      for Point of Item loop
         Next_X := (if By_Level then Point (0) else Point (1));
         Next_Y := (if By_Level then Point (1) else Point (0));
         if X < Next_X then
            if not Have then
               return Invalid (Name, Within_Reason'Access);
            end if;
            return
              Finite
                (Left_Y
                 + (X - Left_X) * ((Next_Y - Left_Y) / (Next_X - Left_X)));
         end if;
         Left_X := Next_X;
         Left_Y := Next_Y;
         Have := True;
      end loop;
      if X <= Left_X then
         return Finite (Left_Y);
      end if;
      return Invalid (Name, Within_Reason'Access);
   exception
      when Constraint_Error =>
         return Overflow;
   end Curve_Value;

   function Curve_Tank_Volume (Item : Curve; Level : Real) return Scalar_Result
   is (Curve_Value (Item, Level, True, Level_Name'Access));

   function Curve_Tank_Level (Item : Curve; Volume : Real) return Scalar_Result
   is (Curve_Value (Item, Volume, False, Volume_Name'Access));

   function Tank_Fill_Time
     (Item : Tank; Level, Inflow : Real) return Scalar_Result
   is
      Checked : Scalar_Result := Check_Tank (Item);
      Target  : Real;
   begin
      if Checked.Kind /= Errors.Success then
         return Checked;
      end if;
      Checked := Check_Level (Item, Level);
      if Checked.Kind /= Errors.Success then
         return Checked;
      elsif not Is_Finite (Inflow) then
         return Invalid (Inflow_Name'Access, Finite_Reason'Access);
      end if;
      Target := (if Inflow > Zero then Item.Max_Level else Item.Min_Level);
      return
        Finite
          (abs (Target - Level) * Geometry.Area (Item.Diameter) / abs Inflow);
   exception
      when Constraint_Error =>
         return Overflow;
   end Tank_Fill_Time;

   function Curve_Tank_Fill_Time
     (Item : Curve; Level, Inflow : Real) return Scalar_Result
   is
      Volume : constant Scalar_Result := Curve_Tank_Volume (Item, Level);
      Target : Real;
   begin
      if Volume.Kind /= Errors.Success then
         return Volume;
      elsif not Is_Finite (Inflow) then
         return Invalid (Inflow_Name'Access, Finite_Reason'Access);
      end if;
      Target :=
        (if Inflow > Zero
         then Item (Item'Last) (1)
         else Item (Item'First) (1));
      return Finite (abs (Target - Volume.Value) / abs Inflow);
   exception
      when Constraint_Error =>
         return Overflow;
   end Curve_Tank_Fill_Time;

   function Curve_Tank_Step
     (Item : Curve; Level, Inflow, Dt : Real) return Scalar_Result
   is
      Volume : constant Scalar_Result := Curve_Tank_Volume (Item, Level);
      Next   : Scalar_Result;
   begin
      if Volume.Kind /= Errors.Success then
         return Volume;
      elsif not Is_Finite (Inflow) then
         return Invalid (Inflow_Name'Access, Finite_Reason'Access);
      elsif not Is_Positive (Dt) then
         return Invalid (Dt_Name'Access, Positive_Reason'Access);
      end if;
      Next :=
        Curve_Tank_Level
          (Item,
           Clamp
             (Volume.Value + Inflow * Dt,
              Item (Item'First) (1),
              Item (Item'Last) (1)));
      return
        (if Next.Kind /= Errors.Success then Next else Finite (Next.Value));
   exception
      when Constraint_Error =>
         return Overflow;
   end Curve_Tank_Step;
end Ricemath_Fluid_Network.Tank_Ops;
