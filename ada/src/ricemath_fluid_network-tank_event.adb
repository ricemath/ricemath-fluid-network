with Ricemath_Fluid_Network.Tank_Ops;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Tank_Event
  with SPARK_Mode => Off
is
   --  Float arithmetic keeps Rust order of operations.
   pragma Validity_Checks (Off);
   use type Errors.Status_Kind;
   Event_Name : aliased constant String := "event";
   package Ops is new Ricemath_Fluid_Network.Tank_Ops;
   use Ricemath_Fluid_Network_Texts;

   function Failure (Item : Scalar_Result) return Event_Result
   is (case Item.Kind is
         when Errors.Invalid_Input => (Errors.Invalid_Input, Item.Error),
         when Errors.No_Value      => (Errors.No_Value, Item.Error),
         when others               => raise Program_Error);

   function Overflow return Event_Result
   is (Kind  => Errors.No_Value,
       Error => (Errors.No_Value, Overflow_Reason'Access));

   function Event_Time (Gap, Inflow : Real) return Event_Result;
   function Event_Time (Gap, Inflow : Real) return Event_Result is
      Time : Real;
   begin
      if not Is_Finite (Inflow) then
         return
           (Kind  => Errors.Invalid_Input,
            Error =>
              (Errors.Invalid_Input,
               Finite_Reason'Access,
               Inflow_Name'Access));
      elsif Inflow = Zero or else Gap * Inflow < Zero then
         return (Kind => Errors.Success, Value => (False, Zero));
      end if;
      Time := Gap / Inflow;
      if not Is_Finite (Time) then
         return Overflow;
      end if;
      return (Kind => Errors.Success, Value => (True, Time));
   end Event_Time;

   --  Event time between two volume results, the first failure wins.
   function Between
     (Now, Fin : Scalar_Result; Inflow : Real) return Event_Result
   is (if Now.Kind /= Errors.Success
       then Failure (Now)
       elsif Fin.Kind /= Errors.Success
       then Failure (Fin)
       else Event_Time (Fin.Value - Now.Value, Inflow));

   function Tank_Event_Time_Lin
     (Item : Tank; Level, Target, Inflow : Real) return Event_Result
   is (Between
         (Ops.Tank_Volume (Item, Level),
          Ops.Tank_Volume (Item, Target),
          Inflow));

   function Curve_Tank_Event_Time_Lin
     (Item : Curve; Level, Target, Inflow : Real) return Event_Result
   is
      Shape : constant Ops.Curve (Item'Range) := Ops.Curve (Item);
   begin
      return
        Between
          (Ops.Curve_Tank_Volume (Shape, Level),
           Ops.Curve_Tank_Volume (Shape, Target),
           Inflow);
   end Curve_Tank_Event_Time_Lin;

   function Event_Step (Dt : Real; Item : Event) return Scalar_Result is
   begin
      if not (Is_Finite (Dt) and then Dt > Zero) then
         return
           (Kind  => Errors.Invalid_Input,
            Error =>
              (Errors.Invalid_Input, Positive_Reason'Access, Dt_Name'Access));
      end if;
      if Item.Found and then not Is_Finite (Item.Time) then
         return
           (Kind  => Errors.Invalid_Input,
            Error =>
              (Errors.Invalid_Input,
               Non_Negative_Reason'Access,
               Event_Name'Access));
      elsif Item.Found and then Item.Time < Zero then
         return
           (Kind  => Errors.Invalid_Input,
            Error =>
              (Errors.Invalid_Input,
               Non_Negative_Reason'Access,
               Event_Name'Access));
      end if;
      return
        (Kind  => Errors.Success,
         Value =>
           (if Item.Found and then Item.Time < Dt then Item.Time else Dt));
   end Event_Step;
end Ricemath_Fluid_Network.Tank_Event;
