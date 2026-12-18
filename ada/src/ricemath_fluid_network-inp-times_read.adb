separate (Ricemath_Fluid_Network.Inp)
function Times_Read (Text : String) return Times_Result is
   Out_Values : array (0 .. 2) of Long_Float := [0.0, 3600.0, 3600.0];
   --  Seconds of a clock value or of a number with a unit word.
   procedure Clock_Seconds
     (Data    : Text_Slice;
      Pos     : in out Natural;
      Line    : Positive;
      Seconds : out Long_Float;
      Fault   : out Error_Status);
   procedure Clock_Seconds
     (Data    : Text_Slice;
      Pos     : in out Natural;
      Line    : Positive;
      Seconds : out Long_Float;
      Fault   : out Error_Status)
   is
      First, Unit : Text_Slice;
      Part        : Natural;
      Scale       : Long_Float := 3600.0;
      Value       : Long_Float;
      Valid       : Boolean := True;
      Factor      : Long_Float := 3600.0;
   begin
      Seconds := 0.0;
      Fault := (Kind => Success);
      Next_Word (Text, Data, Pos, First);
      if First.Last < First.First then
         Fault := Few_Fields (Line);
         return;
      end if;
      declare
         Word : constant String := Text (First.First .. First.Last);
      begin
         if (for some C of Word => C = ':') then
            Part := Word'First;
            for J in Word'First .. Word'Last + 1 loop
               if J > Word'Last or else Word (J) = ':' then
                  Parse_F64 (Word (Part .. J - 1), Value, Valid);
                  exit when not Valid;
                  Seconds := Seconds + Value * Scale;
                  Scale := Scale / 60.0;
                  Part := J + 1;
               end if;
            end loop;
         else
            Next_Word (Text, Data, Pos, Unit);
            if Unit.Last >= Unit.First then
               declare
                  Name : constant String :=
                    Ada.Characters.Handling.To_Upper
                      (Text (Unit.First .. Unit.Last));
               begin
                  if Name = "SEC" or else Name = "SECONDS" then
                     Factor := 1.0;
                  elsif Name = "MIN" or else Name = "MINUTES" then
                     Factor := 60.0;
                  elsif Name = "DAYS" then
                     Factor := 86400.0;
                  elsif Name /= "HOURS" then
                     Fault := (Parse, Unit_Reason'Access, Line);
                     return;
                  end if;
               end;
            end if;
            Parse_F64 (Word, Value, Valid);
            Seconds := Value * Factor;
         end if;
      end;
      if not Valid
        or else not Seconds'Valid
        or else Seconds < 0.0
        or else abs Seconds > Long_Float'Last
      then
         Fault := Bad_Number (Line);
      end if;
   end Clock_Seconds;
   function Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status;
   function Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status
   is
      Pos     : Natural := Data.First;
      Word    : Text_Slice;
      Second  : Text_Slice;
      Slot    : Integer := -1;
      Seconds : Long_Float;
      Fault   : Error_Status;
   begin
      if Section /= 9 then
         return (Kind => Success);
      end if;
      Next_Word (Text, Data, Pos, Word);
      declare
         Key : constant String :=
           Ada.Characters.Handling.To_Upper (Text (Word.First .. Word.Last));
      begin
         if Key = "DURATION" then
            Slot := 0;
         else
            Next_Word (Text, Data, Pos, Second);
            if Second.Last >= Second.First
              and then Ada.Characters.Handling.To_Upper
                         (Text (Second.First .. Second.Last))
                       = "TIMESTEP"
            then
               Slot :=
                 (if Key = "HYDRAULIC"
                  then 1
                  elsif Key = "PATTERN"
                  then 2
                  else -1);
            end if;
         end if;
      end;
      if Slot < 0 then
         return (Kind => Success);
      end if;
      Clock_Seconds (Data, Pos, Line, Seconds, Fault);
      if Fault.Kind = Success then
         Out_Values (Slot) := Seconds;
      end if;
      return Fault;
   end Row;
   Fault      : constant Error_Status := Visit (Text, Row'Access);
begin
   if Fault.Kind /= Success then
      return
        (if Fault.Kind = Invalid_Input
         then (Invalid_Input, Fault)
         else (Parse, Fault));
   end if;
   return
     (Success,
      (Duration       => Real (Out_Values (0)),
       Hydraulic_Step => Real (Out_Values (1)),
       Pattern_Step   => Real (Out_Values (2))));
end Times_Read;
