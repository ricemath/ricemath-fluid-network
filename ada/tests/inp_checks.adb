with Ada.Text_IO;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Inp;
with Ricemath_Fluid_Network_Texts;

package body Inp_Checks
  with SPARK_Mode => Off
is
   --  Replay checks both float precisions against generated rows.
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Input is new Support.Model.Inp;
   Path  : constant String :=
     (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv");
   Table : constant Fixture_Table := Read ("tests/fixtures/" & Path);
   function Source (Code : Positive) return String;
   function Source (Code : Positive) return String is
      use Ada.Strings.Unbounded;
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
      function Name return String
      is (case Code is
            when 1      => "net_1",
            when 2      => "net_2",
            when 3      => "bad_node",
            when 4      => "bad_number",
            when 5      => "bad_status",
            when 6      => "before_section",
            when 7      => "few_fields",
            when 8      => "bad_units",
            when others => raise Program_Error);
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/fixtures/" & Name & ".inp");
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Text);
   end Source;
   function Evaluate (Row : Fixture_Row) return Scalar_Result;
   function Evaluate (Row : Fixture_Row) return Scalar_Result is
      A    : constant Fields.Vector := Split (Row.Data (2), ',');
      Code : constant Natural := Natural (Number (A (1), Row.Line).Value);
   begin
      if Row.Data (1) = "flow_unit_factor" then
         if Code > Flow_Units'Pos (Flow_Units'Last) then
            return
              (Invalid_Input,
               (Invalid_Input,
                Ricemath_Fluid_Network_Texts.Finite_Reason'Access,
                Ricemath_Fluid_Network_Texts.Code_Name'Access));
         end if;
         return (Success, Input.Flow_Unit_Factor (Flow_Units'Val (Code)));
      end if;
      declare
         Item  : constant Input.Count_Result := Input.Counts (Source (Code));
         Index : constant Natural := Natural (Number (A (2), Row.Line).Value);
      begin
         if Item.Kind /= Success then
            return (Parse, Item.Error);
         end if;
         return
           (Success,
            Real
              (case Index is
                 when 0      => Item.Value.Junctions,
                 when 1      => Item.Value.Reservoirs,
                 when 2      => Item.Value.Tanks,
                 when 3      => Item.Value.Pipes,
                 when others => raise Program_Error));
      end;
   end Evaluate;
   procedure Syntax_Checks;
   procedure Syntax_Checks is
      LF   : constant String := [ASCII.LF];
      CRLF : constant String := [ASCII.CR, ASCII.LF];
      procedure Bad (Text, Reason : String; Line : Positive);
      procedure Bad (Text, Reason : String; Line : Positive) is
         Item : constant Input.Count_Result := Input.Counts (Text);
      begin
         Assert
           (Item.Kind = Parse
            and then Item.Error.Line = Line
            and then Item.Error.Reason.all = Reason,
            "parse detail");
      end Bad;
   begin
      --  Given malformed text, when counted, then the first format error wins.
      Bad ("data", "data before section", 1);
      Bad ("; comment" & LF & "[bad", "bad section header", 2);
      declare
         Ending : constant String := LF;
      begin
         declare
            Item : constant Input.Count_Result :=
              Input.Counts
                (" ; comment"
                 & Ending
                 & "[jUnCtIoNs] trailing"
                 & Ending
                 & " a not-a-number ; kept"
                 & Ending
                 & "[unknown]"
                 & Ending
                 & "ignored"
                 & Ending
                 & "[PIPES]"
                 & Ending
                 & "p"
                 & Ending
                 & "[END]"
                 & Ending
                 & "[broken");
         begin
            Assert
              (Item.Kind = Success and then Item.Value = (1, 0, 0, 1),
               "counts skip number checks, unknown sections and end");
         end;
      end;
      Assert
        (Input.Counts ("[TANKS]" & CRLF & ASCII.HT & "t" & CRLF).Value.Tanks
         = 1,
         "CRLF and tabs");
      Assert (Input.Counts ("").Value = (0, 0, 0, 0), "empty input");
      Assert
        (Input.Counts ("[TITLE]" & LF & "title").Value = (0, 0, 0, 0),
         "title is ignored");
   end Syntax_Checks;
   procedure Run is
   begin
      --  Given generated rows, when replayed, then bounds and errors match.
      Assert
        (Replay (Table, "inp_counts", Evaluate'Access) = 29, "counts rows");
      Assert
        (Replay (Table, "flow_unit_factor", Evaluate'Access) = 11,
         "unit rows");
      Syntax_Checks;
   end Run;
end Inp_Checks;
