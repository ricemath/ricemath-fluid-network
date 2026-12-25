with Ada.Characters.Handling;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Inp
  with SPARK_Mode => Off
is
   --  Unit conversion uses f64 arithmetic before rounding to Real.
   use Errors;
   use Ricemath_Fluid_Network_Texts;
   function Header
     (Text : String; Line : Positive; Section : out Integer)
      return Error_Status;
   function Header
     (Text : String; Line : Positive; Section : out Integer)
      return Error_Status
   is
      Close : Positive := Text'First + 1;
   begin
      Section := 5;
      while Close <= Text'Last and then Text (Close) /= ']' loop
         Close := Close + 1;
      end loop;
      if Close > Text'Last then
         return (Parse, Header_Reason'Access, Line);
      end if;
      declare
         Name : constant String :=
           Ada.Characters.Handling.To_Upper
             (Text (Text'First + 1 .. Close - 1));
      begin
         Section :=
           (if Name = "JUNCTIONS"
            then 0
            elsif Name = "RESERVOIRS"
            then 1
            elsif Name = "TANKS"
            then 2
            elsif Name = "PIPES"
            then 3
            elsif Name = "OPTIONS"
            then 4
            elsif Name = "END"
            then 6
            elsif Name = "PATTERNS"
            then 7
            elsif Name = "CURVES"
            then 8
            elsif Name = "TIMES"
            then 9
            elsif Name = "PUMPS"
            then 10
            elsif Name = "VALVES"
            then 11
            else 5);
      end;
      return (Kind => Success);
   end Header;
   function Visit
     (Text : String;
      Row  :
        not null access function
          (Line : Positive; Section : Natural; Data : Text_Slice)
           return Error_Status) return Error_Status
   is
      First   : Positive := Text'First;
      Line    : Positive := 1;
      Section : Integer := -1;
      function White (C : Character) return Boolean
      is (C = ' ' or C = ASCII.HT);
   begin
      while First <= Text'Last loop
         declare
            Stop  : Natural := First;
            A     : Positive := First;
            B     : Natural;
            Fault : Error_Status;
         begin
            while Stop <= Text'Last and then Text (Stop) /= ASCII.LF loop
               Stop := Stop + 1;
            end loop;
            B := Stop - 1;
            if Stop <= Text'Last and then B >= A and then Text (B) = ASCII.CR
            then
               B := B - 1;
            end if;
            for I in A .. B loop
               if Text (I) = ';' then
                  B := I - 1;
                  exit;
               end if;
            end loop;
            while A <= B and then White (Text (A)) loop
               A := A + 1;
            end loop;
            while B >= A and then White (Text (B)) loop
               B := B - 1;
            end loop;
            if A <= B then
               if Text (A) = '[' then
                  Fault := Header (Text (A .. B), Line, Section);
                  if Fault.Kind /= Success or else Section = 6 then
                     return Fault;
                  end if;
               elsif Section < 0 then
                  return (Parse, Before_Reason'Access, Line);
               else
                  Fault := Row (Line, Section, (A, B));
                  if Fault.Kind /= Success then
                     return Fault;
                  end if;
               end if;
            end if;
            First := Stop + 1;
            Line := Line + 1;
         end;
      end loop;
      return (Kind => Success);
   end Visit;
   function Counts (Text : String) return Count_Result is
      type Counts_Array is array (Natural range 0 .. 3) of Natural;
      C     : Counts_Array := [others => 0];
      function Count_Row
        (Line : Positive; Section : Natural; Data : Text_Slice)
         return Error_Status;
      function Count_Row
        (Line : Positive; Section : Natural; Data : Text_Slice)
         return Error_Status
      is
         pragma Unreferenced (Line, Data);
      begin
         if Section in C'Range then
            C (Section) := C (Section) + 1;
         end if;
         return (Kind => Success);
      end Count_Row;
      Fault : constant Error_Status := Visit (Text, Count_Row'Access);
   begin
      if Fault.Kind /= Success then
         return (Parse, Fault);
      end if;
      return (Success, (C (0), C (1), C (2), C (3)));
   end Counts;
   function Flow_Unit_Factor (Units : Flow_Units) return Real is
      Foot     : constant Long_Float := 0.3048;
      Gallon   : constant Long_Float := 0.003_785_411_784;
      Imperial : constant Long_Float := 0.004_546_09;
      Foot3    : constant Long_Float := Foot * Foot * Foot;
   begin
      return
        Real
          (case Units is
             when CFS  => Foot3,
             when GPM  => Gallon / 60.0,
             when MGD  => Gallon * 1.0E6 / 86400.0,
             when IMGD => Imperial * 1.0E6 / 86400.0,
             when AFD  => 43560.0 * Foot3 / 86400.0,
             when LPS  => 0.001,
             when LPM  => 0.001 / 60.0,
             when MLD  => 1000.0 / 86400.0,
             when CMH  => 1.0 / 3600.0,
             when CMD  => 1.0 / 86400.0);
   end Flow_Unit_Factor;
   function Is_Us (Units : Flow_Units) return Boolean
   is (Units in CFS | GPM | MGD | IMGD | AFD);
   function Length_Factor (Units : Flow_Units) return Real
   is (Real (if Is_Us (Units) then 0.3048 else 1.0));
   function Diameter_Factor (Units : Flow_Units) return Real
   is (Real (if Is_Us (Units) then 0.0254 else 0.001));
   --  Words and numbers of the section readers.
   procedure Next_Word
     (Text : String;
      Data : Text_Slice;
      Pos  : in out Natural;
      Word : out Text_Slice);
   procedure Next_Word
     (Text : String;
      Data : Text_Slice;
      Pos  : in out Natural;
      Word : out Text_Slice)
   is
      function Space (C : Character) return Boolean
      is (C = ' ' or C = ASCII.HT);
   begin
      Word := (1, 0);
      while Pos <= Data.Last and then Space (Text (Pos)) loop
         Pos := Pos + 1;
      end loop;
      if Pos <= Data.Last then
         Word.First := Pos;
         while Pos <= Data.Last and then not Space (Text (Pos)) loop
            Pos := Pos + 1;
         end loop;
         Word.Last := Pos - 1;
      end if;
   end Next_Word;
   --  Decimal number as Rust parses it: sign, digits, point, exponent.
   procedure Parse_F64
     (S : String; Value : out Long_Float; Valid : out Boolean);
   procedure Parse_F64
     (S : String; Value : out Long_Float; Valid : out Boolean)
   is
      I         : Natural := S'First;
      Buffer    : String (1 .. 2 * S'Length + 4);
      N         : Natural := 0;
      Int_Seen  : Natural := 0;
      Frac_Seen : Natural := 0;
      procedure Put (C : Character);
      procedure Put (C : Character) is
      begin
         N := N + 1;
         Buffer (N) := C;
      end Put;
      function Digit (J : Natural) return Boolean
      is (J <= S'Last and then S (J) in '0' .. '9');
      procedure Take_Digits (Seen : in out Natural);
      procedure Take_Digits (Seen : in out Natural) is
      begin
         while Digit (I) loop
            Put (S (I));
            Seen := Seen + 1;
            I := I + 1;
         end loop;
      end Take_Digits;
   begin
      Value := 0.0;
      Valid := False;
      if I <= S'Last and then (S (I) = '+' or S (I) = '-') then
         Put (S (I));
         I := I + 1;
      end if;
      Take_Digits (Int_Seen);
      if Int_Seen = 0 then
         Put ('0');
      end if;
      Put ('.');
      if I <= S'Last and then S (I) = '.' then
         I := I + 1;
         Take_Digits (Frac_Seen);
      end if;
      if Int_Seen + Frac_Seen = 0 then
         return;
      end if;
      if Frac_Seen = 0 then
         Put ('0');
      end if;
      if I <= S'Last and then (S (I) = 'e' or S (I) = 'E') then
         Put ('E');
         I := I + 1;
         if I <= S'Last and then (S (I) = '+' or S (I) = '-') then
            Put (S (I));
            I := I + 1;
         end if;
         if not Digit (I) then
            return;
         end if;
         Take_Digits (Int_Seen);
      end if;
      if I <= S'Last then
         return;
      end if;
      Value := Long_Float'Value (Buffer (1 .. N));
      Valid := Value'Valid and then abs Value < Long_Float'Last;
   exception
      when Constraint_Error =>
         Valid := False;
   end Parse_F64;
   function Bad_Number (Line : Positive) return Error_Status
   is ((Parse, Number_Reason'Access, Line));
   function Few_Fields (Line : Positive) return Error_Status
   is ((Parse, Few_Reason'Access, Line));
   --  Rounds to Real; a value that is not finite in Real is a bad number.
   procedure To_Real
     (Text  : String;
      Word  : Text_Slice;
      Value : out Real;
      Fault : out Error_Status;
      Line  : Positive);
   procedure To_Real
     (Text  : String;
      Word  : Text_Slice;
      Value : out Real;
      Fault : out Error_Status;
      Line  : Positive)
   is
      Wide  : Long_Float;
      Valid : Boolean := False;
   begin
      Value := 0.0;
      if Word.Last < Word.First then
         Fault := Few_Fields (Line);
         return;
      end if;
      Parse_F64 (Text (Word.First .. Word.Last), Wide, Valid);
      Valid := Valid and then abs Wide <= Long_Float (Max);
      if Valid then
         Value := Real (Wide);
         Fault := (Kind => Success);
      else
         Fault := Bad_Number (Line);
      end if;
   end To_Real;
   function Read
     (Text : String; Tables : in out Inp_Tables) return Option_Result
   is separate;
   function Pattern_Read
     (Text : String; Id : String; Values : in out Real_Array)
      return Natural_Result
   is separate;
   function Curve_Read
     (Text : String; Id : String; Points : in out Real_Array)
      return Natural_Result
   is separate;
   function Times_Read (Text : String) return Times_Result is separate;
   function Pump_Read (Text : String; Index : Natural) return Pump_Result
   is separate;
   function Valve_Read (Text : String; Index : Natural) return Valve_Result
   is separate;
   function Convert_Si
     (Units : Flow_Units; Tables : in out Inp_Tables) return Error_Status
   is separate;
   function Write
     (Options : Inp_Options;
      Tables  : Inp_Tables;
      Text    : String;
      Item    : in out String) return Natural_Result
   is separate;
end Ricemath_Fluid_Network.Inp;
