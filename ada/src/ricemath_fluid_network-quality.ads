generic
package Ricemath_Fluid_Network.Quality with SPARK_Mode => Off is
   --  Rust quality module. Units: mg/L, s, 1/s, m^3, m^3/s, m. Argument
   --  checks, in order, give Invalid_Input; a result not finite gives No_Value.
   function Bulk_Decay (C0, K, Time : Real) return Scalar_Result;
   function Wall_Rate_First_Order (Kw, Kf, Radius : Real) return Scalar_Result;
   function Node_Mix (Flows, Concs : Real_Array) return Scalar_Result;
   function Pipe_Travel_Time
     (Length, Diameter, Flow : Real) return Scalar_Result;
   function Pipe_Step_Outlet_Lag
     (C_Old, C_New, K, Travel_Time, Time : Real) return Scalar_Result;
   function Tank_Cmix_Step
     (Volume, Conc, C_In, Inflow, Outflow, Dt : Real) return Scalar_Result;
   --  Outflow concentration, oldest segment first (FIFO), newest first (LIFO).
   function Tank_Fifo_Outflow
     (Volumes, Concs : Real_Array; Out_Volume : Real) return Scalar_Result;
   function Tank_Lifo_Outflow
     (Volumes, Concs : Real_Array; Out_Volume : Real) return Scalar_Result;
end Ricemath_Fluid_Network.Quality;
