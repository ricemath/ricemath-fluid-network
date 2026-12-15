with Ada.Containers;
with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Support;

package body Fixture_Checks
  with SPARK_Mode => Off
is
   --  Tests parse and compare floating point values at both precisions.
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model.Errors;
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;
   Path   : constant String :=
     (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv");
   Table  : Fixture_Table := Read ("tests/fixtures/" & Path);
   Other  : constant Fixture_Table := Read ("go/testdata/fixtures/" & Path);
   Total  : Natural := 0;
   Wrong  : Boolean := False;
   Offset : Real := 0.0;
   use Model;
   procedure Near (Actual, Expected : Real);
   procedure Near (Actual, Expected : Real) is
   begin
      Assert
        (abs (Actual - Expected)
         <= 16.0 * Epsilon * Real'Max (abs Expected, Min_Positive),
         "helper tolerance");
   end Near;
   function Oracle (Row : Fixture_Row) return Model.Scalar_Result;
   function Oracle (Row : Fixture_Row) return Model.Scalar_Result is
      Want   : constant String (1 .. Row.Data.Element (3)'Length) :=
        Row.Data (3);
      Reason : constant Text_Access := new String'("test");
   begin
      if Wrong then
         return (Success, 0.0);
      elsif Want = "-" then
         return
           (Success, Real (Number (Row.Data (4), Row.Line).Value) + Offset);
      elsif Want = "NoValue" then
         return (No_Value, (No_Value, Reason));
      elsif Want = "Singular" then
         return (Singular, (Singular, 0));
      elsif Want (1 .. 6) = "Parse:" then
         return
           (Parse, (Parse, Reason, Natural'Value (Want (7 .. Want'Last))));
      end if;
      return
        (Invalid_Input,
         (Invalid_Input, Reason, new String'(Want (14 .. Want'Last))));
   end Oracle;
   procedure Reject (Text, Expected : String);
   procedure Reject (Text, Expected : String) is
      Parts : constant Fields.Vector := Split (Text, ',');
      Got   : Natural;
   begin
      if Text = "bad" then
         Assert (Number (Text, 7).Kind = Missing, "bad number accepted");
      elsif Parts.Length = 1 then
         Table := Read (Text);
      else
         Table.Rows.Replace_Element (1, (2, Parts));
         Got := Replay (Table, "probe", Oracle'Access);
         Assert (Got = 0, "wrong replay accepted");
      end if;
      Assert (False, "invalid input accepted");
   exception
      when Error : Fixture_Error =>
         Assert
           (Ada.Exceptions.Exception_Message (Error) = Expected,
            "line diagnostic: " & Expected);
   end Reject;
   procedure Reader_Checks;
   procedure Reader_Checks is
      File  : Ada.Text_IO.File_Type;
      Parts : constant Fields.Vector := Split ("a,,", ',');
   begin
      --  Given fixture files, when read, counts match the Go copy.
      Assert
        (Table.Rows.Length = 1432
         and then Table.Rows.Length = Other.Rows.Length,
         "Go TestFixtureTables row count");
      Assert (Number ("nan", 1).Kind = Not_A_Number, "NaN");
      Assert (Number ("inf", 1).Kind = Positive_Infinity, "infinity");
      Assert (Number ("-inf", 1).Kind = Negative_Infinity, "-infinity");
      Assert (Number ("-", 1).Kind = Missing, "missing value");
      Assert
        (Parts.Length = 3 and then Parts (2) = "" and then Parts (3) = "",
         "empty fields");
      Reject ("bad", "line 7: bad number");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line
        (File,
         "function"
         & ASCII.HT
         & "args"
         & ASCII.HT
         & "error"
         & ASCII.HT
         & "o"
         & ASCII.HT
         & "scale"
         & ASCII.HT
         & "k"
         & ASCII.HT
         & "x"
         & ASCII.HT
         & "mono"
         & ASCII.HT
         & "group");
      Ada.Text_IO.Put_Line (File, "short");
      Ada.Text_IO.Close (File);
      Reject ("target/ada/bad.tsv", "line 3: row width");
      --  Given a bad header, when read, then its source line is named.
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "wrong");
      Ada.Text_IO.Close (File);
      Reject ("target/ada/bad.tsv", "line 2: column names");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# no header");
      Ada.Text_IO.Close (File);
      Reject ("target/ada/bad.tsv", "line 1: missing header");
   end Reader_Checks;
   procedure Run is
   begin
      Reader_Checks;
      --  Given the Go helper probes, when evaluated, then bounds hold.
      Near (Absolute (-2.5), 2.5);
      Near (Sqrt (2.25), 1.5);
      Near (Powf (2.0, 10.0), 1024.0);
      Near (Ln (1.0), 0.0);
      Near (Ln_1p (0.0), 0.0);
      Near (Ln_1p (Epsilon / 8.0), Epsilon / 8.0);
      Near (Log10 (1000.0), 3.0);
      Near (Exp (0.0), 1.0);
      Near (Floor (-1.5), -2.0);
      Near (Floor (2.75), 2.0);
      Near (From_F64 (0.1), Real (Long_Float'(0.1)));
      Assert (To_F64 (0.5) = 0.5 and Is_Finite (Max), "conversion");
      Near (Exp (Ln (2.0)), 2.0);
      Near (Powf (9.0, 0.5), 3.0);
      Near (Ln_1p (-Epsilon / 8.0), -Epsilon / 8.0);
      --  Given oracle rows, when replayed at either precision, all pass.
      Total := Replay (Table, "", Oracle'Access);
      Assert (Total = Natural (Table.Rows.Length), "replay row count");
      Table.Rows.Set_Length (2);
      Table.Rows.Replace_Element
        (2, (3, Split ("probe,-,-,0,1,16,-,up,g", ',')));
      Wrong := True;
      Reject ("probe,-,-,1,1,16,-,-,-", "line 2: route O");
      Reject ("probe,-,NoValue,-,-,-,-,-,-", "line 2: error differs");
      Wrong := False;
      Reject ("probe,-,-,1,1,16,-,up,g", "line 3: route P");
      Reject ("probe,-,-,0,1,16,nan,-,-", "line 2: expected finite number");
      Table.Rows.Replace_Element
        (1, (2, Split ("probe,-,-,1,1,16,2,up,g", ',')));
      Table.Rows.Replace_Element
        (2, (3, Split ("probe,-,-,0,1,16,-,down,g", ',')));
      Total := Replay (Table, "probe", Oracle'Access);
      Assert (Total = 2, "route P accepts descending group");
      --  Given a row bound, when replayed, its boundary is inclusive.
      Table.Rows.Set_Length (1);
      Table.Rows.Replace_Element
        (1, (2, Split ("probe,-,-,0,1,16,-,-,-", ',')));
      Offset := 16.0 * Epsilon;
      Total := Replay (Table, "probe", Oracle'Access);
      Assert (Total = 1, "inclusive fixture bound");
      Offset := 17.0 * Epsilon;
      Reject ("probe,-,-,0,1,16,-,-,-", "line 2: route O");
      Offset := 0.0;
      Reject ("probe,-", "line 2: row width");
   end Run;
end Fixture_Checks;
