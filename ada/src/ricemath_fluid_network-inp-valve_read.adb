separate (Ricemath_Fluid_Network.Inp)
function Valve_Read (Text : String; Index : Natural) return Valve_Result is
   Seen  : Natural := 0;
   Found : Inp_Valve;
   function Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status;
   function Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status
   is
      Pos   : Natural := Data.First;
      Code  : Text_Slice;
      Word  : Text_Slice;
      Fault : Error_Status;
      Item  : Inp_Valve;
   begin
      if Section /= 11 then
         return (Kind => Success);
      end if;
      Seen := Seen + 1;
      if Seen /= Index + 1 then
         return (Kind => Success);
      end if;
      Next_Word (Text, Data, Pos, Item.Id);
      Next_Word (Text, Data, Pos, Item.Node1);
      Next_Word (Text, Data, Pos, Item.Node2);
      Next_Word (Text, Data, Pos, Word);
      To_Real (Text, Word, Item.Diameter, Fault, Line);
      if Fault.Kind /= Success then
         return Fault;
      end if;
      Next_Word (Text, Data, Pos, Code);
      if Code.Last < Code.First then
         return Few_Fields (Line);
      end if;
      declare
         Name : constant String :=
           Ada.Characters.Handling.To_Upper (Text (Code.First .. Code.Last));
      begin
         if Name = "PRV" then
            Item.Kind := PRV;
         elsif Name = "PSV" then
            Item.Kind := PSV;
         elsif Name = "PBV" then
            Item.Kind := PBV;
         elsif Name = "FCV" then
            Item.Kind := FCV;
         elsif Name = "TCV" then
            Item.Kind := TCV;
         elsif Name = "GPV" then
            Item.Kind := GPV;
         else
            return (Parse, Valve_Reason'Access, Line);
         end if;
      end;
      Next_Word (Text, Data, Pos, Word);
      To_Real (Text, Word, Item.Setting, Fault, Line);
      if Fault.Kind /= Success then
         return Fault;
      end if;
      Next_Word (Text, Data, Pos, Word);
      if Word.Last >= Word.First then
         To_Real (Text, Word, Item.Minor_Loss, Fault, Line);
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end if;
      Item.Found := True;
      Found := Item;
      return (Kind => Success);
   end Row;
   Fault : constant Error_Status := Visit (Text, Row'Access);
begin
   if Fault.Kind /= Success then
      return (Parse, Fault);
   end if;
   return (Success, Found);
end Valve_Read;
