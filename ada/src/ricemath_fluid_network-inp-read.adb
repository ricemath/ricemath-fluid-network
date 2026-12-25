separate (Ricemath_Fluid_Network.Inp)
function Read
  (Text : String; Tables : in out Inp_Tables) return Option_Result
is
   type Word_Array is array (1 .. 8) of Text_Slice;
   Counted : constant Count_Result := Counts (Text);
   Bad     : constant Option_Result :=
     (Invalid_Input, (Invalid_Input, Slice_Reason'Access, Tables_Name'Access));
   Found   : Inp_Options;
   J, R, T, P : Natural := 0;

   function Same (Word : Text_Slice; Id : Text_Slice) return Boolean
   is (Text (Word.First .. Word.Last) = Text (Id.First .. Id.Last));

   function Upper (Word : Text_Slice) return String
   is (Ada.Characters.Handling.To_Upper (Text (Word.First .. Word.Last)));

   procedure Split (Data : Text_Slice; Count : out Natural; W : out Word_Array);
   procedure Split (Data : Text_Slice; Count : out Natural; W : out Word_Array)
   is
      Pos : Natural := Data.First;
   begin
      Count := 0;
      W := [others => (1, 0)];
      for I in W'Range loop
         Next_Word (Text, Data, Pos, W (I));
         exit when W (I).Last < W (I).First;
         Count := Count + 1;
      end loop;
   end Split;

   --  A word that is empty gives the number 0.
   procedure Num
     (Word : Text_Slice; Value : out Real; Fault : out Error_Status; Line : Positive);
   procedure Num
     (Word : Text_Slice; Value : out Real; Fault : out Error_Status; Line : Positive)
   is
   begin
      if Word.Last < Word.First then
         Value := 0.0;
         Fault := (Kind => Success);
      else
         To_Real (Text, Word, Value, Fault, Line);
      end if;
   end Num;

   function Option_Row (Line : Positive; Data : Text_Slice) return Error_Status;
   function Option_Row (Line : Positive; Data : Text_Slice) return Error_Status
   is
      W     : Word_Array;
      Count : Natural;
      Key   : String (1 .. 0);
      pragma Unreferenced (Key, Count);
      N     : Natural;
   begin
      Split (Data, N, W);
      if W (1).Last >= W (1).First and then Upper (W (1)) = "UNITS" then
         if W (2).Last >= W (2).First then
            for U in Flow_Units loop
               if Upper (W (2)) = Flow_Units'Image (U) then
                  Found.Units := U;
                  return (Kind => Success);
               end if;
            end loop;
         end if;
         return (Parse, Option_Reason'Access, Line);
      elsif W (1).Last >= W (1).First and then Upper (W (1)) = "HEADLOSS" then
         if W (2).Last >= W (2).First then
            declare
               Code : constant String := Upper (W (2));
            begin
               if Code = "H-W" then
                  Found.Headloss := Hazen_Williams;
               elsif Code = "D-W" then
                  Found.Headloss := Darcy_Weisbach;
               elsif Code = "C-M" then
                  Found.Headloss := Chezy_Manning;
               else
                  return (Parse, Option_Reason'Access, Line);
               end if;
               return (Kind => Success);
            end;
         end if;
         return (Parse, Option_Reason'Access, Line);
      end if;
      return (Kind => Success);
   end Option_Row;

   function Node_Row
     (Line : Positive; Section : Natural; W : Word_Array) return Error_Status;
   function Node_Row
     (Line : Positive; Section : Natural; W : Word_Array) return Error_Status
   is
      Fault : Error_Status := (Kind => Success);
      A, B, C, D, E : Real := 0.0;
      F1, F2, F3, F4 : Error_Status := (Kind => Success);
      pragma Unreferenced (F1, F2, F3, F4);
   begin
      Num (W (2), A, Fault, Line);
      if Fault.Kind /= Success then
         return Fault;
      end if;
      if Section = 0 then
         Num (W (3), B, Fault, Line);
         if Fault.Kind = Success then
            Tables.Junction_Ids (Tables.Junction_Ids'First + J) := W (1);
            Tables.Junctions (Tables.Junctions'First + J) := (A, B);
            J := J + 1;
         end if;
      elsif Section = 1 then
         Tables.Reservoir_Ids (Tables.Reservoir_Ids'First + R) := W (1);
         Tables.Reservoirs (Tables.Reservoirs'First + R) := (Head => A);
         R := R + 1;
      else
         Num (W (3), B, Fault, Line);
         if Fault.Kind = Success then
            Num (W (4), C, Fault, Line);
         end if;
         if Fault.Kind = Success then
            Num (W (5), D, Fault, Line);
         end if;
         if Fault.Kind = Success then
            Num (W (6), E, Fault, Line);
         end if;
         if Fault.Kind = Success then
            Tables.Tank_Ids (Tables.Tank_Ids'First + T) := W (1);
            Tables.Tanks (Tables.Tanks'First + T) := (A, B, C, D, E);
            T := T + 1;
         end if;
      end if;
      return Fault;
   end Node_Row;

   function First_Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status;
   function First_Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status
   is
      W     : Word_Array;
      Count : Natural;
   begin
      if Section = 4 then
         return Option_Row (Line, Data);
      elsif Section >= 3 then
         return (Kind => Success);
      end if;
      Split (Data, Count, W);
      if Count < (if Section = 2 then 6 else 2) then
         return Few_Fields (Line);
      end if;
      return Node_Row (Line, Section, W);
   end First_Row;

   function Node_Index
     (Id : Text_Slice) return Integer;
   function Node_Index (Id : Text_Slice) return Integer is
      Base : Natural := 0;
   begin
      for K in Tables.Junction_Ids'Range loop
         if Same (Id, Tables.Junction_Ids (K)) then
            return Base + K - Tables.Junction_Ids'First;
         end if;
      end loop;
      Base := Base + Tables.Junction_Ids'Length;
      for K in Tables.Reservoir_Ids'Range loop
         if Same (Id, Tables.Reservoir_Ids (K)) then
            return Base + K - Tables.Reservoir_Ids'First;
         end if;
      end loop;
      Base := Base + Tables.Reservoir_Ids'Length;
      for K in Tables.Tank_Ids'Range loop
         if Same (Id, Tables.Tank_Ids (K)) then
            return Base + K - Tables.Tank_Ids'First;
         end if;
      end loop;
      return -1;
   end Node_Index;

   function Pipe_Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status;
   function Pipe_Row
     (Line : Positive; Section : Natural; Data : Text_Slice)
      return Error_Status
   is
      W     : Word_Array;
      Count : Natural;
      Item  : Pipe := (0, 0, 0.0, 0.0, 0.0, 0.0, True);
      Fault : Error_Status := (Kind => Success);
      S, E  : Integer;
   begin
      if Section /= 3 then
         return (Kind => Success);
      end if;
      Split (Data, Count, W);
      if Count < 6 then
         return Few_Fields (Line);
      end if;
      S := Node_Index (W (2));
      E := Node_Index (W (3));
      if S < 0 or else E < 0 then
         return (Parse, Node_Reason_Unknown'Access, Line);
      end if;
      Item.Start := S;
      Item.End_Node := E;
      To_Real (Text, W (4), Item.Length, Fault, Line);
      if Fault.Kind = Success then
         To_Real (Text, W (5), Item.Diameter, Fault, Line);
      end if;
      if Fault.Kind = Success then
         To_Real (Text, W (6), Item.Roughness, Fault, Line);
      end if;
      if Fault.Kind = Success then
         Num (W (7), Item.Minor_Loss, Fault, Line);
      end if;
      if Fault.Kind /= Success then
         return Fault;
      end if;
      if Count >= 8 then
         Item.Open := Upper (W (8)) = "OPEN";
         if not Item.Open and then Upper (W (8)) /= "CLOSED" then
            return (Parse, Status_Reason'Access, Line);
         end if;
      end if;
      Tables.Pipe_Ids (Tables.Pipe_Ids'First + P) := W (1);
      Tables.Pipes (Tables.Pipes'First + P) := Item;
      P := P + 1;
      return (Kind => Success);
   end Pipe_Row;

   Fault : Error_Status;
begin
   if Counted.Kind /= Success then
      return (Parse, Counted.Error);
   end if;
   if Tables.Junctions'Length /= Counted.Value.Junctions
     or else Tables.Junction_Ids'Length /= Counted.Value.Junctions
     or else Tables.Reservoirs'Length /= Counted.Value.Reservoirs
     or else Tables.Reservoir_Ids'Length /= Counted.Value.Reservoirs
     or else Tables.Tanks'Length /= Counted.Value.Tanks
     or else Tables.Tank_Ids'Length /= Counted.Value.Tanks
     or else Tables.Pipes'Length /= Counted.Value.Pipes
     or else Tables.Pipe_Ids'Length /= Counted.Value.Pipes
   then
      return Bad;
   end if;
   Fault := Visit (Text, First_Row'Access);
   if Fault.Kind /= Success then
      return (Parse, Fault);
   end if;
   Fault := Visit (Text, Pipe_Row'Access);
   if Fault.Kind /= Success then
      return (Parse, Fault);
   end if;
   return (Success, Found);
end Read;
