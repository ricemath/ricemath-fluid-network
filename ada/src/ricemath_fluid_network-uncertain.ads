generic
package Ricemath_Fluid_Network.Uncertain with SPARK_Mode => Off is
   --  Measured inputs and outputs with a note. A plain call does not change.
   Binding_Error : exception;
   --  Raised when the value of an unavailable output is read.
   type Measured is record
      Value, Std_Dev : Real;
   end record;
   function Exact (Value : Real) return Measured
   is (Value => Value, Std_Dev => Zero);
   type Note_Kind is (None, Near_Limit, Unavailable);
   type Gradient_Array is array (Natural range 0 .. 5) of Real;
   type Output is record
      Raw_Value, Raw_Std_Dev : Real := Zero;
      Kind                   : Note_Kind := None;
      Pos                    : Natural := 0;
      Raw_Grad               : Gradient_Array := [others => Zero];
      Count                  : Natural := 0;
   end record;
   function Gradient (Item : Output) return Real_Array;
   --  Partial derivative of this output for each input, in call order.
   --  Raises Binding_Error for an unavailable output.
   --  Read Value and Std_Dev, not the raw fields.
   function Note (Item : Output) return Note_Kind;
   function Input_Position (Item : Output) return Natural;
   --  One-based position of the named input, or 0.
   function Value (Item : Output) return Real;
   function Std_Dev (Item : Output) return Real;
   --  Value and Std_Dev raise Binding_Error for an unavailable output.
   function Image (Item : Output) return String;
   function Unavailable_Output (Position : Natural := 0) return Output;
   type Matrix is array (Natural range <>, Natural range <>) of Real;
   function Variance
     (Gradient : Real_Array; Sigma : Real_Array; Corr : Matrix) return Real;
   --  Full sum g(i) g(j) s(i) s(j) C(i,j); Corr is a square matrix.
   function Variance (Gradient : Real_Array; Sigma : Real_Array) return Real;
   --  Identity correlation.
   type Output_Pair is array (Natural range 0 .. 1) of Output;
   package Outputs is new Results (Output_Pair);
   subtype Output_Result is Outputs.Result;
   type Output_Single is array (Natural range 0 .. 0) of Output;
   package Singles is new Results (Output_Single);
   subtype Single_Result is Singles.Result;
   type Output_Triple is array (Natural range 0 .. 2) of Output;
   package Triple_Outputs is new Results (Output_Triple);
   subtype Output_Triple_Result is Triple_Outputs.Result;
   function Minor_Loss (Q, Diameter, K : Measured) return Output_Result;
   function Minor_Loss
     (Q, Diameter, K : Measured; Corr : Matrix) return Output_Result;
   --  [h, dh/dq] with the plain Minor_Loss values.
   --  Std_Dev below 0, infinite or NaN is Invalid_Input named std_dev.
   --  An input within two Std_Dev of its limit gives note Near_Limit.
   function Emitter_Flow
     (Coefficient, Exponent, Pressure : Measured) return Output_Result;
   function Emitter_Flow
     (Coefficient, Exponent, Pressure : Measured; Corr : Matrix)
      return Output_Result;
   --  [q, dq/dp]. Near pressure 0 the two sides of the seam are combined;
   --  a jump gives an unavailable output named pressure (input 3).
   function Hazen_Williams_Resistance
     (Length, Diameter, C : Measured) return Single_Result;
   function Hazen_Williams_Resistance
     (Length, Diameter, C : Measured; Corr : Matrix) return Single_Result;
   --  One output: the resistance. Every input has the limit 0.
   function Hazen_Williams_Loss
     (Q, Length, Diameter, C : Measured) return Output_Result;
   function Hazen_Williams_Loss
     (Q, Length, Diameter, C : Measured; Corr : Matrix) return Output_Result;
   function Manning_Loss
     (Q, Length, Diameter, N : Measured) return Output_Result;
   function Manning_Loss
     (Q, Length, Diameter, N : Measured; Corr : Matrix) return Output_Result;
   --  [h, dh/dq]. Near q = 0 the two sides of the seam are combined (input 1
   --  is q); the slope is then unavailable. Length, Diameter, C and N have
   --  the limit 0.
   function Bulk_Decay (C0, K, Time : Measured) return Single_Result;
   function Bulk_Decay
     (C0, K, Time : Measured; Corr : Matrix) return Single_Result;
   --  C0 and Time have the limit 0; K has no limit.
   function Wall_Rate_First_Order
     (Kw, Kf, Radius : Measured) return Single_Result;
   function Wall_Rate_First_Order
     (Kw, Kf, Radius : Measured; Corr : Matrix) return Single_Result;
   function Pipe_Travel_Time
     (Length, Diameter, Flow : Measured) return Single_Result;
   function Pipe_Travel_Time
     (Length, Diameter, Flow : Measured; Corr : Matrix) return Single_Result;
   --  One output each. Every input has the limit 0.
   function Hazen_Williams_Loss_Rhw
     (Q, Length, Diameter, C : Measured) return Output_Result;
   function Hazen_Williams_Loss_Rhw
     (Q, Length, Diameter, C : Measured; Corr : Matrix) return Output_Result;
   --  The rounded form: [h, dh/dq], same seam rule as Hazen_Williams_Loss.
   function Pipe_Step_Outlet_Lag
     (C_Old, C_New, K, Travel_Time, Time : Measured) return Single_Result;
   function Pipe_Step_Outlet_Lag
     (C_Old, C_New, K, Travel_Time, Time : Measured; Corr : Matrix)
      return Single_Result;
   --  Near Time = Travel_Time the two sides are combined (seam: input 5).
   function Pump_Curve_One_Point
     (Flow, Head : Measured) return Output_Triple_Result;
   function Pump_Curve_One_Point
     (Flow, Head : Measured; Corr : Matrix) return Output_Triple_Result;
   --  [h0, r, c]. The exponent is a constant: its Std_Dev is 0. Both inputs
   --  have the limit 0.
   type Measured_Triple is array (Natural range 0 .. 2) of Measured;
   function Pump_Gain
     (Curve : Measured_Triple; Speed, Q : Measured) return Output_Result;
   function Pump_Gain
     (Curve : Measured_Triple; Speed, Q : Measured; Corr : Matrix)
      return Output_Result;
   --  [h, dh/dq] of the plain Pump_Gain. Inputs in call order: h0, r, c,
   --  speed, q (Corr is 5 by 5). Every input has the limit 0.
   function Pump_Flow_At_Head
     (Curve : Measured_Triple; Speed, Head : Measured) return Output_Result;
   function Pump_Flow_At_Head
     (Curve : Measured_Triple; Speed, Head : Measured; Corr : Matrix)
      return Output_Result;
   --  [q, dq/dh]. Inputs: h0, r, c, speed, head. A head within two Std_Dev
   --  of the shutoff s^2 h0 gives the note Near_Limit (input 5).
   function Tank_Cmix_Step
     (Volume, Conc, C_In, Inflow, Outflow, Dt : Measured) return Single_Result;
   function Tank_Cmix_Step
     (Volume, Conc, C_In, Inflow, Outflow, Dt : Measured; Corr : Matrix)
      return Single_Result;
   --  Every input has the limit 0. Near Inflow = Outflow the output has the
   --  Near_Limit note (input 4) when no other note is set.
   function Pressure_Demand
     (Required, P_Min, P_Required, Pressure, Exponent : Measured)
      return Output_Result;
   function Pressure_Demand
     (Required, P_Min, P_Required, Pressure, Exponent : Measured;
      Corr                                            : Matrix)
      return Output_Result;
   --  [q, dq/dp]. Near p_min or p_required the sides of the seam are
   --  combined (seam: input 2 or 3); a jump gives an unavailable output.
   --  Required and Exponent have the limit 0; the others have none.
   --  Not written (no plain Ada form to share bits with): reynolds,
   --  darcy_friction_factor, churchill_friction_factor,
   --  colebrook_friction_factor, haaland_friction_factor,
   --  darcy_weisbach_loss, darcy_weisbach_loss_cw.
end Ricemath_Fluid_Network.Uncertain;
