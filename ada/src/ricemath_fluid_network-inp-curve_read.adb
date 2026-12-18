separate (Ricemath_Fluid_Network.Inp)
function Curve_Read
  (Text : String; Id : String; Points : in out Real_Array)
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
      X, Y  : Real;
   begin
      if Section /= 8 then
         return (Kind => Success);
      end if;
      Next_Word (Text, Data, Pos, Word);
      if Text (Word.First .. Word.Last) /= Id then
         return (Kind => Success);
      end if;
      Next_Word (Text, Data, Pos, Word);
      To_Real (Text, Word, X, Fault, Line);
      if Fault.Kind /= Success then
         return Fault;
      end if;
      Next_Word (Text, Data, Pos, Word);
      To_Real (Text, Word, Y, Fault, Line);
      if Fault.Kind /= Success then
         return Fault;
      end if;
      if 2 * Count + 2 > Points'Length then
         return (Invalid_Input, Short_Reason'Access, Out_Name'Access);
      end if;
      Points (Points'First + 2 * Count) := X;
      Points (Points'First + 2 * Count + 1) := Y;
      Count := Count + 1;
      return (Kind => Success);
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
end Curve_Read;
