generic
package Ricemath_Fluid_Network.Inp with SPARK_Mode => Off is
   --  Unit factors use floating point arithmetic.
   package Count_Results is new Results (Inp_Counts);
   subtype Count_Result is Count_Results.Result;
   --  Count data lines in the four core sections; counts have no units.
   --  Parse: bad section header or data before section, in line order.
   --  Numbers, references and options are not checked.
   function Counts (Text : String) return Count_Result;
   --  m^3/s per file unit, computed in f64 then rounded to Real.
   --  ft = 0.3048 m, US gal = 0.003785411784 m^3,
   --  imperial gal = 0.00454609 m^3; day = 86400 s. No errors.
   function Flow_Unit_Factor (Units : Flow_Units) return Real;
private
   --  The reader can reuse this traversal for both parsing passes.
   function Visit
     (Text : String;
      Row  :
        not null access function
          (Line : Positive; Section : Natural; Data : Text_Slice)
           return Error_Status) return Error_Status;
end Ricemath_Fluid_Network.Inp;
