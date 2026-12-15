with Ada.Characters.Handling;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Inp
  with SPARK_Mode => Off
is
   --  Unit conversion uses f64 arithmetic before rounding to Real.
   use Errors;
   use Ricemath_Fluid_Network_Texts;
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
            Stop     : Natural := First;
            A        : Positive := First;
            B, Close : Natural;
            Fault    : Error_Status;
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
                  Close := A + 1;
                  while Close <= B and then Text (Close) /= ']' loop
                     Close := Close + 1;
                  end loop;
                  if Close > B then
                     return (Parse, Header_Reason'Access, Line);
                  end if;
                  declare
                     Name : constant String :=
                       Ada.Characters.Handling.To_Upper
                         (Text (A + 1 .. Close - 1));
                  begin
                     if Name = "END" then
                        return (Kind => Success);
                     end if;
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
                        else 5);
                  end;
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
end Ricemath_Fluid_Network.Inp;
