separate (Ricemath_Fluid_Network.Inp)
function Pump_Read (Text : String; Index : Natural) return Pump_Result is
   Seen  : Natural := 0;
   Found : Inp_Pump;
   function Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status;
   function Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status
   is
      Pos   : Natural := Data.First;
      Key   : Text_Slice;
      Value : Text_Slice;
      Fault : Error_Status;
      Item  : Inp_Pump;
   begin
      if Section /= 10 then
         return (Kind => Success);
      end if;
      Seen := Seen + 1;
      if Seen /= Index + 1 then
         return (Kind => Success);
      end if;
      Next_Word (Text, Data, Pos, Item.Id);
      Next_Word (Text, Data, Pos, Item.Node1);
      Next_Word (Text, Data, Pos, Item.Node2);
      if Item.Node2.Last < Item.Node2.First then
         return Few_Fields (Line);
      end if;
      Item.Speed := 1.0;
      Item.Curve := (1, 0);
      loop
         Next_Word (Text, Data, Pos, Key);
         exit when Key.Last < Key.First;
         Next_Word (Text, Data, Pos, Value);
         if Value.Last < Value.First then
            return Few_Fields (Line);
         end if;
         declare
            Name : constant String :=
              Ada.Characters.Handling.To_Upper (Text (Key.First .. Key.Last));
         begin
            if Name = "HEAD" then
               Item.Curve := Value;
            elsif Name = "POWER" then
               To_Real (Text, Value, Item.Power, Fault, Line);
               Item.Has_Power := True;
            elsif Name = "SPEED" then
               To_Real (Text, Value, Item.Speed, Fault, Line);
            else
               return (Parse, Keyword_Reason'Access, Line);
            end if;
         end;
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end loop;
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
end Pump_Read;
