separate (Ricemath_Fluid_Network.Inp)
function Pattern_Read
  (Text : String; Id : String; Values : in out Real_Array)
   return Natural_Result
is
   Count : Natural := 0;
   function Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status;
   function Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status
   is
      Pos   : Natural := Data.First;
      Word  : Text_Slice;
      Fault : Error_Status;
      Any   : Boolean := False;
      Item  : Real;
   begin
      if Section /= 7 then
         return (Kind => Success);
      end if;
      Next_Word (Text, Data, Pos, Word);
      if Text (Word.First .. Word.Last) /= Id then
         return (Kind => Success);
      end if;
      loop
         Next_Word (Text, Data, Pos, Word);
         exit when Word.Last < Word.First;
         if Count >= Values'Length then
            return (Invalid_Input, Short_Reason'Access, Out_Name'Access);
         end if;
         To_Real (Text, Word, Item, Fault, Line);
         if Fault.Kind /= Success then
            return Fault;
         end if;
         Values (Values'First + Count) := Item;
         Count := Count + 1;
         Any := True;
      end loop;
      return (if Any then (Kind => Success) else Few_Fields (Line));
   end Row;
   Fault : constant Error_Status := Visit (Text, Row'Access);
begin
   if Fault.Kind /= Success then
      return
        (if Fault.Kind = Invalid_Input
         then (Invalid_Input, Fault)
         else (Parse, Fault));
   end if;
   return (Success, Count);
end Pattern_Read;
