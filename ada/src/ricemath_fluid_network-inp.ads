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
   --  Section readers of docs/expansion/x32-remaining-inp-sections-pumps.md.
   package Natural_Results is new Results (Natural);
   subtype Natural_Result is Natural_Results.Result;
   type Inp_Times is record
      Duration, Hydraulic_Step, Pattern_Step : Real;
   end record;
   package Times_Results is new Results (Inp_Times);
   subtype Times_Result is Times_Results.Result;
   --  Multipliers of pattern Id from [PATTERNS] into Values; returns count.
   --  Absent id gives 0. Invalid_Input "out" when Values is too short.
   function Pattern_Read
     (Text : String; Id : String; Values : in out Real_Array)
      return Natural_Result;
   --  Points of curve Id from [CURVES] as x, y pairs in Points; returns the
   --  number of points. Invalid_Input "out" when Points is too short.
   function Curve_Read
     (Text : String; Id : String; Points : in out Real_Array)
      return Natural_Result;
   --  Duration, hydraulic and pattern steps of [TIMES] in seconds.
   --  Defaults: 0, 3600, 3600. H:MM[:SS] or a number with SEC, MIN, HOURS,
   --  DAYS (hours when no unit).
   function Times_Read (Text : String) return Times_Result;
   --  m per file length unit: 0.3048 for CFS, GPM, MGD, IMGD, AFD, else 1.
   function Length_Factor (Units : Flow_Units) return Real;
   --  m per file pipe diameter unit: 0.0254 for US units, else 0.001.
   function Diameter_Factor (Units : Flow_Units) return Real;
private
   --  The reader can reuse this traversal for both parsing passes.
   function Visit
     (Text : String;
      Row  :
        not null access function
          (Line : Positive; Section : Natural; Data : Text_Slice)
           return Error_Status) return Error_Status;
end Ricemath_Fluid_Network.Inp;
