with Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Strings.Unbounded;

package body Fixture_Support
  with SPARK_Mode => Off
is
   --  Replay uses the fixture arithmetic in Long_Float, as in Rust f64.
   use type Ada.Containers.Count_Type;
   use type Model.Status_Kind;
   use type Fields.Vector;
   procedure Bad (Line : Positive; Reason : String);
   procedure Bad (Line : Positive; Reason : String) is
   begin
      raise Fixture_Error
        with "line " & Model.Errors.Decimal (Line) & ": " & Reason;
   end Bad;
   function Number (Text : String; Line : Positive) return Numeric is
      Token : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Token = "-" then
         return (Kind => Missing);
      elsif Token = "nan" then
         return (Kind => Not_A_Number);
      elsif Token = "inf" or Token = "+inf" then
         return (Kind => Positive_Infinity);
      elsif Token = "-inf" then
         return (Kind => Negative_Infinity);
      end if;
      return (Finite, Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         Bad (Line, "bad number");
         return (Kind => Missing);
   end Number;
   function Split (Text : String; Separator : Character) return Fields.Vector
   is
      Result : Fields.Vector;
      First  : Positive := Text'First;
   begin
      for Index in Text'Range loop
         if Text (Index) = Separator then
            Result.Append (Text (First .. Index - 1));
            First := Index + 1;
         end if;
      end loop;
      Result.Append (Text (First .. Text'Last));
      return Result;
   end Split;
   function Read (Path : String) return Fixture_Table is
      File   : Ada.Text_IO.File_Type;
      Result : Fixture_Table;
      Line   : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Natural :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw'Last - 1
               else Raw'Last);
            Text : constant String := Raw (Raw'First .. Last);
         begin
            Line := Line + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               declare
                  Data : constant Fields.Vector := Split (Text, ASCII.HT);
               begin
                  if Result.Header.Is_Empty then
                     Result.Header := Data;
                  elsif Data.Length /= Result.Header.Length then
                     Bad (Line, "row width");
                  else
                     Result.Rows.Append (Fixture_Row'(Line, Data));
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Header.Is_Empty then
         Bad (Positive'Max (1, Line), "missing header");
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;
   function Column (Table : Fixture_Table; Name : String) return Natural is
   begin
      for Index in Table.Header.First_Index .. Table.Header.Last_Index loop
         if Table.Header (Index) = Name then
            return Index;
         end if;
      end loop;
      return 0;
   end Column;
   function Error_Matches
     (Want : String; Got : Model.Scalar_Result) return Boolean;
   function Error_Matches
     (Want : String; Got : Model.Scalar_Result) return Boolean
   is
      use Model.Errors;
   begin
      case Got.Kind is
         when Invalid_Input =>
            return Want = "InvalidInput:" & Got.Error.Name.all;

         when Parse         =>
            return Want = "Parse:" & Decimal (Got.Error.Line);

         when Singular      =>
            return Want = "Singular";

         when No_Value      =>
            return Want = "NoValue";

         when others        =>
            return False;
      end case;
   end Error_Matches;
   use Ada.Strings.Unbounded;
   type Previous is record
      Group        : Unbounded_String;
      Value, Bound : Long_Float;
   end record;
   package History is new
     Ada.Containers.Indefinite_Vectors (Positive, Previous);
   Last : History.Vector;
   function Num (Row : Fixture_Row; Index : Positive) return Long_Float;
   function Num (Row : Fixture_Row; Index : Positive) return Long_Float is
      Value : constant Numeric := Number (Row.Data (Index), Row.Line);
   begin
      if Value.Kind /= Finite then
         Bad (Row.Line, "expected finite number");
      end if;
      return Value.Value;
   end Num;

   procedure Compare
     (Row    : Fixture_Row;
      Value  : Real;
      Last   : in out History.Vector;
      Result : in out Report);
   procedure Compare
     (Row    : Fixture_Row;
      Value  : Real;
      Last   : in out History.Vector;
      Result : in out Report)
   is
      Y      : constant Long_Float := Long_Float (Value);
      Oracle : constant Long_Float := Num (Row, 4);
      Unit   : constant Long_Float :=
        Long_Float (Model.Epsilon)
        * Num (Row, 5)
        + Long_Float (Model.Min_Positive);
      Bound  : constant Long_Float := Num (Row, 6) * Unit;
      Group  : constant String := Row.Data (9);
      Mono   : constant String := Row.Data (8);
   begin
      if not Model.Is_Finite (Value) or else not (abs (Y - Oracle) <= Bound)
      then
         Bad (Row.Line, "route O");
      end if;
      Result.Worst := Long_Float'Max (Result.Worst, abs (Y - Oracle) / Unit);
      if Row.Data (7) /= "-" then
         Result.X_Rows := Result.X_Rows + 1;
         if not (abs (Y - Num (Row, 7)) <= Bound + abs (Num (Row, 7) - Oracle))
         then
            Bad (Row.Line, "route X");
         end if;
      end if;
      if Mono = "-" then
         return;
      end if;
      for Index in Last.First_Index .. Last.Last_Index loop
         if To_String (Last (Index).Group) = Group then
            declare
               Prior : constant Previous := Last (Index);
               Step  : constant Long_Float :=
                 (if Mono = "up" then Y - Prior.Value else Prior.Value - Y);
            begin
               if not (-Step <= 2.0 * Long_Float'Max (Bound, Prior.Bound)) then
                  Bad (Row.Line, "route P");
               end if;
               Last.Replace_Element
                 (Index, (To_Unbounded_String (Group), Y, Bound));
               return;
            end;
         end if;
      end loop;
      Last.Append (Previous'(To_Unbounded_String (Group), Y, Bound));
   end Compare;
   function Replay
     (Table    : Fixture_Table;
      Name     : String;
      Evaluate :
        not null access function
          (Row : Fixture_Row) return Model.Scalar_Result) return Report
   is
      Result : Report;
      Last   : History.Vector;
   begin
      if Table.Header
        /= Split ("function,args,error,o,scale,k,x,mono,group", ',')
      then
         Bad (1, "column names");
      end if;
      for Row of Table.Rows loop
         if Row.Data (1) = Name then
            Result.Rows := Result.Rows + 1;
            declare
               Got : constant Model.Scalar_Result := Evaluate (Row);
            begin
               if Row.Data (3) /= "-" then
                  Result.Error_Rows := Result.Error_Rows + 1;
                  if not Error_Matches (Row.Data (3), Got) then
                     Bad (Row.Line, "error differs");
                  end if;
               elsif Got.Kind /= Model.Errors.Success then
                  Bad (Row.Line, "unexpected error");
               else
                  Compare (Row, Got.Value, Last, Result);
               end if;
            end;
         end if;
      end loop;
      if Result.Rows = 0 then
         Bad (1, "no rows for function");
      end if;
      return Result;
   end Replay;
end Fixture_Support;
