with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;

separate (Ricemath_Fluid_Network.Inp)
function Write
  (Options : Inp_Options;
   Tables  : Inp_Tables;
   Text    : String;
   Item    : in out String) return Natural_Result
is
   Full    : exception;
   Last    : Natural := 0;
   N_J     : constant Natural := Tables.Junctions'Length;
   N_R     : constant Natural := Tables.Reservoirs'Length;
   N_T     : constant Natural := Tables.Tanks'Length;
   Bad     : constant Natural_Result :=
     (Invalid_Input, (Invalid_Input, Slice_Reason'Access, Tables_Name'Access));
   Too_Big : constant Natural_Result :=
     (Invalid_Input, (Invalid_Input, Short_Reason'Access, Out_Name'Access));

   procedure Put (S : String);
   procedure Put (S : String) is
   begin
      if Last + S'Length > Item'Length then
         raise Full;
      end if;
      Item (Item'First + Last .. Item'First + Last + S'Length - 1) := S;
      Last := Last + S'Length;
   end Put;

   --  The shortest decimal (1 to 17 digits) that reads back to the value.
   function Image (V : Real) return String;
   function Image (V : Real) return String is
      Wide : constant Long_Float := Long_Float (V);
      Buf  : String (1 .. 40);
   begin
      for Digits_Used in 1 .. 17 loop
         Ada.Long_Float_Text_IO.Put
           (Buf, Wide, Aft => Digits_Used - 1, Exp => 2);
         declare
            Text_Value : constant String :=
              Ada.Strings.Fixed.Trim (Buf, Ada.Strings.Both);
         begin
            if Real (Long_Float'Value (Text_Value)) = V
              or else Digits_Used = 17
            then
               return Text_Value;
            end if;
         end;
      end loop;
      return "0.0";
   end Image;

   function Readable (Id : Text_Slice) return Boolean
   is (Id.First >= Text'First
       and then Id.Last <= Text'Last
       and then Id.Last >= Id.First
       and then (for all C of Text (Id.First .. Id.Last) =>
                   C not in ' ' | ASCII.HT | ';' | '[' | ASCII.CR | ASCII.LF));

   function Id_Text (List : Id_Array; K : Natural) return String
   is (Text (List (List'First + K).First .. List (List'First + K).Last));

   function Ids_Ok (List : Id_Array) return Boolean
   is (for all I in List'Range => Readable (List (I)));

   function Node (K : Natural) return String
   is (if K < N_J
       then Id_Text (Tables.Junction_Ids.all, K)
       elsif K < N_J + N_R
       then Id_Text (Tables.Reservoir_Ids.all, K - N_J)
       else Id_Text (Tables.Tank_Ids.all, K - N_J - N_R));
begin
   if Tables.Junction_Ids'Length /= N_J
     or else Tables.Reservoir_Ids'Length /= N_R
     or else Tables.Tank_Ids'Length /= N_T
     or else Tables.Pipe_Ids'Length /= Tables.Pipes'Length
     or else not Ids_Ok (Tables.Junction_Ids.all)
     or else not Ids_Ok (Tables.Reservoir_Ids.all)
     or else not Ids_Ok (Tables.Tank_Ids.all)
     or else not Ids_Ok (Tables.Pipe_Ids.all)
     or else (for some P of Tables.Pipes.all =>
                P.Start >= N_J + N_R + N_T
                or else P.End_Node >= N_J + N_R + N_T)
   then
      return Bad;
   end if;
   Put ("[JUNCTIONS]" & ASCII.LF);
   for K in 0 .. N_J - 1 loop
      declare
         J : Junction renames Tables.Junctions (Tables.Junctions'First + K);
      begin
         Put
           (Id_Text (Tables.Junction_Ids.all, K)
            & ' '
            & Image (J.Elevation)
            & ' '
            & Image (J.Demand)
            & ASCII.LF);
      end;
   end loop;
   Put ("[RESERVOIRS]" & ASCII.LF);
   for K in 0 .. N_R - 1 loop
      Put
        (Id_Text (Tables.Reservoir_Ids.all, K)
         & ' '
         & Image (Tables.Reservoirs (Tables.Reservoirs'First + K).Head)
         & ASCII.LF);
   end loop;
   Put ("[TANKS]" & ASCII.LF);
   for K in 0 .. N_T - 1 loop
      declare
         T : Tank renames Tables.Tanks (Tables.Tanks'First + K);
      begin
         Put
           (Id_Text (Tables.Tank_Ids.all, K)
            & ' '
            & Image (T.Elevation)
            & ' '
            & Image (T.Init_Level)
            & ' '
            & Image (T.Min_Level)
            & ' '
            & Image (T.Max_Level)
            & ' '
            & Image (T.Diameter)
            & ASCII.LF);
      end;
   end loop;
   Put ("[PIPES]" & ASCII.LF);
   for K in 0 .. Tables.Pipes'Length - 1 loop
      declare
         P : Pipe renames Tables.Pipes (Tables.Pipes'First + K);
      begin
         Put
           (Id_Text (Tables.Pipe_Ids.all, K)
            & ' '
            & Node (P.Start)
            & ' '
            & Node (P.End_Node)
            & ' '
            & Image (P.Length)
            & ' '
            & Image (P.Diameter)
            & ' '
            & Image (P.Roughness)
            & ' '
            & Image (P.Minor_Loss)
            & (if P.Open then " OPEN" else " CLOSED")
            & ASCII.LF);
      end;
   end loop;
   Put
     ("[OPTIONS]"
      & ASCII.LF
      & "UNITS "
      & Flow_Units'Image (Options.Units)
      & ASCII.LF
      & "HEADLOSS "
      & (case Options.Headloss is
           when Hazen_Williams => "H-W",
           when Darcy_Weisbach => "D-W",
           when Chezy_Manning  => "C-M")
      & ASCII.LF
      & "[END]"
      & ASCII.LF);
   return (Success, Last);
exception
   when Full =>
      return Too_Big;
end Write;
