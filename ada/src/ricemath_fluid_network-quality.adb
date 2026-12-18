with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Quality
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order of operations.
   pragma Validity_Checks (Off);
   use Ricemath_Fluid_Network_Texts;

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

   function Pos (Value : Real) return Boolean
   is (Is_Finite (Value) and then Value > Zero);

   function Non_Neg (Value : Real) return Boolean
   is (Is_Finite (Value) and then Value >= Zero);

   function Bad_Pos (Name : not null Errors.Text_Access) return Scalar_Result
   is (Invalid (Name, Positive_Reason'Access));

   function Bad_Non_Neg
     (Name : not null Errors.Text_Access) return Scalar_Result
   is (Invalid (Name, Non_Negative_Reason'Access));

   function Bulk_Decay (C0, K, Time : Real) return Scalar_Result is
   begin
      if not Non_Neg (C0) then
         return Bad_Non_Neg (C0_Name'Access);
      elsif not Is_Finite (K) then
         return Invalid (K_Name'Access, Finite_Reason'Access);
      elsif not Non_Neg (Time) then
         return Bad_Non_Neg (Time_Name'Access);
      end if;
      return Finite (C0 * Exp (-(K * Time)));
   exception
      when Constraint_Error =>
         return Overflow;
   end Bulk_Decay;

   function Wall_Rate_First_Order
     (Kw, Kf, Radius : Real) return Scalar_Result is
   begin
      if not Non_Neg (Kw) then
         return Bad_Non_Neg (Kw_Name'Access);
      elsif not Pos (Kf) then
         return Bad_Pos (Kf_Name'Access);
      elsif not Pos (Radius) then
         return Bad_Pos (Radius_Name'Access);
      end if;
      return Finite (Two * Kw * Kf / (Radius * (Kw + Kf)));
   exception
      when Constraint_Error =>
         return Overflow;
   end Wall_Rate_First_Order;

   function Node_Mix (Flows, Concs : Real_Array) return Scalar_Result is
      Total : Real := Zero;
      Mass  : Real := Zero;
   begin
      if Flows'Length /= Concs'Length or else Flows'Length = 0 then
         return Invalid (Flows_Name'Access, Mix_Length_Reason'Access);
      end if;
      for I in Flows'Range loop
         declare
            Q : constant Real := Flows (I);
            C : constant Real := Concs (Concs'First + (I - Flows'First));
         begin
            if not Non_Neg (Q) then
               return Bad_Non_Neg (Flow_Name'Access);
            elsif not Non_Neg (C) then
               return Bad_Non_Neg (Conc_Name'Access);
            end if;
            Total := Total + Q;
            Mass := Mass + Q * C;
         end;
      end loop;
      if not Pos (Total) then
         return Bad_Pos (Total_Inflow_Name'Access);
      end if;
      return Finite (Mass / Total);
   exception
      when Constraint_Error =>
         return Overflow;
   end Node_Mix;

   function Pipe_Travel_Time
     (Length, Diameter, Flow : Real) return Scalar_Result
   is
      Quarter_Pi : constant Real :=
        Real (Long_Float'(0.785398163397448309615660845819875721));
   begin
      if not Pos (Length) then
         return Bad_Pos (Length_Name'Access);
      elsif not Pos (Diameter) then
         return Bad_Pos (Diameter_Name'Access);
      elsif not Pos (Flow) then
         return Bad_Pos (Flow_Name'Access);
      end if;
      return Finite (Length * Quarter_Pi * Diameter * Diameter / Flow);
   exception
      when Constraint_Error =>
         return Overflow;
   end Pipe_Travel_Time;

   function Pipe_Step_Outlet_Lag
     (C_Old, C_New, K, Travel_Time, Time : Real) return Scalar_Result is
   begin
      if not Pos (Travel_Time) then
         return Bad_Pos (Travel_Time_Name'Access);
      elsif not Non_Neg (Time) then
         return Bad_Non_Neg (Time_Name'Access);
      elsif Time < Travel_Time then
         return Bulk_Decay (C_Old, K, Time);
      end if;
      return Bulk_Decay (C_New, K, Travel_Time);
   end Pipe_Step_Outlet_Lag;

   function Tank_Cmix_Step
     (Volume, Conc, C_In, Inflow, Outflow, Dt : Real) return Scalar_Result
   is
      Net, End_V, Ratio : Real;
   begin
      if not Pos (Volume) then
         return Bad_Pos (Volume_Name'Access);
      elsif not Non_Neg (Conc) then
         return Bad_Non_Neg (Conc_Name'Access);
      elsif not Non_Neg (C_In) then
         return Bad_Non_Neg (C_In_Name'Access);
      elsif not Non_Neg (Inflow) then
         return Bad_Non_Neg (Inflow_Name'Access);
      elsif not Non_Neg (Outflow) then
         return Bad_Non_Neg (Outflow_Name'Access);
      elsif not Non_Neg (Dt) then
         return Bad_Non_Neg (Dt_Name'Access);
      end if;
      Net := Inflow - Outflow;
      End_V := Volume + Net * Dt;
      if not Pos (End_V) then
         return Bad_Pos (End_Volume_Name'Access);
      end if;
      Ratio :=
        (if Net = Zero
         then Exp (-(Inflow * Dt / Volume))
         else Powf (Volume / End_V, Inflow / Net));
      return Finite (C_In + (Conc - C_In) * Ratio);
   exception
      when Constraint_Error =>
         return Overflow;
   end Tank_Cmix_Step;

   --  Draw Take from the segments, oldest first or newest first.
   function Draw
     (Volumes, Concs : Real_Array; Take : Real; Newest_First : Boolean)
      return Scalar_Result;
   function Draw
     (Volumes, Concs : Real_Array; Take : Real; Newest_First : Boolean)
      return Scalar_Result
   is
      Left : Real := Take;
      Mass : Real := Zero;
      N    : constant Natural := Volumes'Length;
   begin
      if Volumes'Length /= Concs'Length then
         return Invalid (Volumes_Name'Access, Seg_Length_Reason'Access);
      elsif not Pos (Take) then
         return Bad_Pos (Out_Volume_Name'Access);
      end if;
      for J in 0 .. N - 1 loop
         declare
            Off  : constant Natural := (if Newest_First then N - 1 - J else J);
            V    : constant Real := Volumes (Volumes'First + Off);
            C    : constant Real := Concs (Concs'First + Off);
            Part : Real;
         begin
            if not Non_Neg (V) then
               return Bad_Non_Neg (Segment_Volume_Name'Access);
            elsif not Non_Neg (C) then
               return Bad_Non_Neg (Segment_Conc_Name'Access);
            end if;
            Part := (if V < Left then V else Left);
            Mass := Mass + Part * C;
            Left := Left - Part;
            if Left <= Zero then
               return Finite (Mass / Take);
            end if;
         end;
      end loop;
      return Invalid (Out_Volume_Name'Access, Exceeds_Reason'Access);
   exception
      when Constraint_Error =>
         return Overflow;
   end Draw;

   function Tank_Fifo_Outflow
     (Volumes, Concs : Real_Array; Out_Volume : Real) return Scalar_Result
   is (Draw (Volumes, Concs, Out_Volume, False));

   function Tank_Lifo_Outflow
     (Volumes, Concs : Real_Array; Out_Volume : Real) return Scalar_Result
   is (Draw (Volumes, Concs, Out_Volume, True));
end Ricemath_Fluid_Network.Quality;
