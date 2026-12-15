with Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Containers.Indefinite_Ordered_Maps;

package body Fixture_Support
  with SPARK_Mode => Off
is
   --  Replay uses the fixture arithmetic in Long_Float, as in Rust f64.
   package IO renames Ada.Text_IO;
   use type Ada.Containers.Count_Type;
   use type Model.Status_Kind;
   use type Fields.Vector;
   procedure Need (Line : Positive; Valid : Boolean; Reason : String);
   procedure Need (Line : Positive; Valid : Boolean; Reason : String) is
   begin
      if not Valid then
         raise Fixture_Error
           with "line " & Model.Errors.Decimal (Line) & ": " & Reason;
      end if;
   end Need;
   function Number (Text : String; Line : Positive) return Numeric is
      Token : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      return
        (if Token = "-"
         then (Missing, 0.0)
         elsif Token = "nan"
         then (Not_A_Number, 0.0)
         elsif Token = "inf" or Token = "+inf"
         then (Positive_Infinity, 0.0)
         elsif Token = "-inf"
         then (Negative_Infinity, 0.0)
         else (Finite, Long_Float'Value (Text)));
   exception
      when Constraint_Error =>
         Need (Line, False, "bad number");
         return (Missing, 0.0);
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
      File   : IO.File_Type;
      Result : Fixture_Table;
      Line   : Natural := 0;
   begin
      IO.Open (File, IO.In_File, Path);
      while not IO.End_Of_File (File) loop
         declare
            Raw  : constant String := IO.Get_Line (File);
            Last : constant Natural :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw'Last - 1
               else Raw'Last);
            Text : constant String := Raw (Raw'First .. Last);
            Data : constant Fields.Vector := Split (Text, ASCII.HT);
         begin
            Line := Line + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               if Result.Header.Is_Empty then
                  Need
                    (Line,
                     Data
                     = Split
                         ("function,args,error,o,scale,k,x,mono,group", ','),
                     "column names");
                  Result.Header := Data;
               else
                  Need (Line, Data.Length = Result.Header.Length, "row width");
                  Result.Rows.Append (Fixture_Row'(Line, Data));
               end if;
            end if;
         end;
      end loop;
      IO.Close (File);
      Need
        (Positive'Max (1, Line), not Result.Header.Is_Empty, "missing header");
      return Result;
   exception
      when others =>
         if IO.Is_Open (File) then
            IO.Close (File);
         end if;
         raise;
   end Read;
   type Previous is record
      Value, Bound : Long_Float;
   end record;
   package History is new
     Ada.Containers.Indefinite_Ordered_Maps (String, Previous);
   function Num (Row : Fixture_Row; Index : Positive) return Long_Float;
   function Num (Row : Fixture_Row; Index : Positive) return Long_Float is
      Value : constant Numeric := Number (Row.Data (Index), Row.Line);
   begin
      Need (Row.Line, Value.Kind = Finite, "expected finite number");
      return Value.Value;
   end Num;
   procedure Compare
     (Row : Fixture_Row; Value : Real; Last : in out History.Map);
   procedure Compare
     (Row : Fixture_Row; Value : Real; Last : in out History.Map)
   is
      Y      : constant Long_Float := Long_Float (Value);
      Oracle : constant Long_Float := Num (Row, 4);
      Unit   : constant Long_Float :=
        Long_Float (Model.Epsilon)
        * Num (Row, 5)
        + Long_Float (Model.Min_Positive);
      Bound  : constant Long_Float := Num (Row, 6) * Unit;
      Group  : constant String := Row.Data (1) & ":" & Row.Data (9);
      Mono   : constant String := Row.Data (8);
   begin
      Need
        (Row.Line,
         Model.Is_Finite (Value) and then abs (Y - Oracle) <= Bound,
         "route O");
      if Row.Data (7) /= "-" then
         Need
           (Row.Line,
            abs (Y - Num (Row, 7)) <= Bound + abs (Num (Row, 7) - Oracle),
            "route X");
      end if;
      if Mono = "-" then
         return;
      end if;
      if Last.Contains (Group) then
         declare
            Prior : constant Previous := Last.Element (Group);
            Step  : constant Long_Float :=
              (if Mono = "up" then Y - Prior.Value else Prior.Value - Y);
         begin
            Need
              (Row.Line,
               -Step <= 2.0 * Long_Float'Max (Bound, Prior.Bound),
               "route P");
         end;
      end if;
      Last.Include (Group, (Y, Bound));
   end Compare;
   function Replay
     (Table    : Fixture_Table;
      Name     : String;
      Evaluate :
        not null access function
          (Row : Fixture_Row) return Model.Scalar_Result) return Natural
   is
      Result : Natural := 0;
      Last   : History.Map;
   begin
      Need
        (1,
         Table.Header
         = Split ("function,args,error,o,scale,k,x,mono,group", ','),
         "column names");
      for Row of Table.Rows loop
         Need (Row.Line, Row.Data.Length = Table.Header.Length, "row width");
         if Name = "" or else Row.Data (1) = Name then
            Result := Result + 1;
            declare
               Got  : constant Model.Scalar_Result := Evaluate (Row);
               use Model.Errors;
               Want : constant String :=
                 (case Got.Kind is
                    when Invalid_Input => "InvalidInput:" & Got.Error.Name.all,
                    when Parse         => "Parse:" & Decimal (Got.Error.Line),
                    when Singular      => "Singular",
                    when No_Value      => "NoValue",
                    when Success       => "-",
                    when others        => "");
            begin
               Need (Row.Line, Row.Data (3) = Want, "error differs");
               if Got.Kind = Model.Errors.Success then
                  Compare (Row, Got.Value, Last);
               end if;
            end;
         end if;
      end loop;
      Need (1, Result /= 0, "no rows for function");
      return Result;
   end Replay;
end Fixture_Support;
