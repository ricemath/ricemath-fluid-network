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
   type Output is record
      Raw_Value, Raw_Std_Dev : Real := Zero;
      Kind                   : Note_Kind := None;
      Pos                    : Natural := 0;
   end record;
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
   function Minor_Loss (Q, Diameter, K : Measured) return Output_Result;
   function Minor_Loss
     (Q, Diameter, K : Measured; Corr : Matrix) return Output_Result;
   --  [h, dh/dq] with the plain Minor_Loss values.
   --  Std_Dev below 0, infinite or NaN is Invalid_Input named std_dev.
   --  An input within two Std_Dev of its limit gives note Near_Limit.
end Ricemath_Fluid_Network.Uncertain;
