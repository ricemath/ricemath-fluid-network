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
   package Option_Results is new Results (Inp_Options);
   subtype Option_Result is Option_Results.Result;
   --  Reads junctions, reservoirs, tanks and pipes into Tables, in the file
   --  units, and returns the options (GPM and H-W when missing). Each table
   --  must have the length of Counts, else Invalid_Input tables. Pass 1
   --  reads all sections but PIPES, pass 2 reads PIPES, so a pipe may name
   --  a node of a later section. Ids are ranges of Text. Parse: bad number,
   --  too few fields, bad status, unknown option value, unknown node. A
   --  failed read can leave the tables partly written.
   function Read
     (Text : String; Tables : in out Inp_Tables) return Option_Result;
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
   --  Pump and valve rows, unit conversion and writer of
   --  docs/expansion/x32-remaining-inp-sections-pumps.md. A Text_Slice is a
   --  range of the caller text; an empty slice (Last < First) is absent.
   type Inp_Pump is record
      Found                   : Boolean := False;
      Id, Node1, Node2, Curve : Text_Slice;
      Has_Power               : Boolean := False;
      Power, Speed            : Real := 0.0;
   end record;
   package Pump_Results is new Results (Inp_Pump);
   subtype Pump_Result is Pump_Results.Result;
   --  Pump at zero-based Index of [PUMPS]: id node1 node2 [HEAD c] [POWER p]
   --  [SPEED s]. Found is False when there are fewer pumps. Speed is 1 when
   --  missing. Parse: too few fields, a keyword without value, an unknown
   --  keyword, a bad number.
   function Pump_Read (Text : String; Index : Natural) return Pump_Result;
   type Valve_Kind is (PRV, PSV, PBV, FCV, TCV, GPV);
   type Inp_Valve is record
      Found                         : Boolean := False;
      Id, Node1, Node2              : Text_Slice;
      Diameter, Setting, Minor_Loss : Real := 0.0;
      Kind                          : Valve_Kind := PRV;
   end record;
   package Valve_Results is new Results (Inp_Valve);
   subtype Valve_Result is Valve_Results.Result;
   --  Valve at zero-based Index of [VALVES]: id node1 node2 diameter type
   --  setting [minor_loss]. Minor_Loss is 0 when missing. Parse: too few
   --  fields, a bad number, an unknown type (not case sensitive).
   function Valve_Read (Text : String; Index : Natural) return Valve_Result;
   --  Converts the tables from file units to SI in place (lengths, tank
   --  levels and diameters, pipe diameters, demands). No_Value when a result
   --  is not finite in Real; the tables are then partly converted.
   function Convert_Si
     (Units : Flow_Units; Tables : in out Inp_Tables) return Error_Status;
   --  Writes the six core sections as text into Item and returns the
   --  length. Ids are ranges of Text. Numbers are the shortest decimal that
   --  reads back to the same Real. Invalid_Input tables: unequal id and
   --  value lengths, a pipe node index out of range, an id that cannot be
   --  read back. Invalid_Input out: Item is too short.
   function Write
     (Options : Inp_Options;
      Tables  : Inp_Tables;
      Text    : String;
      Item    : in out String) return Natural_Result;
private
   --  The reader can reuse this traversal for both parsing passes.
   function Visit
     (Text : String;
      Row  :
        not null access function
          (Line : Positive; Section : Natural; Data : Text_Slice)
           return Error_Status) return Error_Status;
end Ricemath_Fluid_Network.Inp;
