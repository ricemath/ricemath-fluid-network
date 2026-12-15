with Ada.Command_Line;
with Ada.Containers;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Fluid_Network;
with Fixture_Support;
with Ada.Exceptions;

procedure Run_Tests is
   generic
      type Real is digits <>;
   procedure Check (Bits, Min_Exp, Max_Exp : Integer; P : Real);
   procedure Check (Bits, Min_Exp, Max_Exp : Integer; P : Real) is
      package Model is new Ricemath_Fluid_Network (Real);
      use Model;
      use Model.Errors;
      use AUnit.Assertions;
      Name   : constant Model.Errors.Text_Access := new String'("l");
      Reason : constant Model.Errors.Text_Access := new String'("r");
      File   : Ada.Text_IO.File_Type;
      procedure Match (Error : Model.Error_Status; Expected : String);
      procedure Match (Error : Model.Error_Status; Expected : String) is
      begin
         Assert
           (Model.Text (Error) = Expected, "error text differs from Rust");
      end Match;
      procedure Compare (Actual, Expected : Real);
      procedure Compare (Actual, Expected : Real) is
      begin
         Assert (Actual = Expected, "constant differs from Rust");
      end Compare;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length >= 11 and then Line (1 .. 11) = "version = """ then
               Assert
                 (Line = "version = """ & Model.Version & """",
                  "Ada version differs from Cargo.toml");
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Match ((Invalid_Input, Reason, Name), "invalid input l: r");
      Match
        ((Singular, 4),
         "singular: junction 4 has no path to a fixed-head node");
      Match ((No_Convergence, 7), "no convergence after 7 iterations");
      Match ((No_Value, Reason), "no value: r");
      Match ((Parse, Reason, 3), "parse error at line 3: r");
      Match
        ((No_Convergence, Natural'Last),
         "no convergence after"
         & Natural'Image (Natural'Last)
         & " iterations");
      Compare (Hw_K_Si, Real (Long_Float'(0.849)));
      Compare (Hw_Radius_Exponent, Real (Long_Float'(0.63)));
      Compare (Hw_Exponent, Real (Long_Float'(1.0 / 0.54)));
      Compare (Pivot_Ulps, 1024.0);
      Compare (Zero, 0.0);
      Compare (One, 1.0);
      Compare (Two, 2.0);
      Compare (Half, 0.5);
      Compare (Model.Pi, P);
      Compare (Model.Epsilon, 2.0**(1 - Bits));
      Compare (Min_Positive, 2.0**Min_Exp);
      Compare (Max, (2.0 - 2.0**(1 - Bits)) * 2.0**Max_Exp);
      Compare (Gravity, Real (Long_Float'(9.806_65)));
      Compare (Real (Mantissa_Digits), Real (Bits));
   end Check;
   procedure Verify (Test : in out AUnit.Test_Fixtures.Test_Fixture);
   procedure Verify (Test : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (Test);
      procedure Test_F32 is new Check (Float);
      procedure Test_F64 is new Check (Long_Float);
   begin
      Test_F32 (24, -126, 127, 16#3.243F6C#);
      Test_F64 (53, -1022, 1023, 16#3.243F6A8885A3#);
   end Verify;
   generic
      type Real is digits <>;
   procedure Check_Helpers;
   procedure Check_Helpers is
      package Model is new Ricemath_Fluid_Network (Real);
      use Model;
      use AUnit.Assertions;
      procedure Near (Actual, Expected : Real);
      procedure Near (Actual, Expected : Real) is
      begin
         Assert
           (abs (Actual - Expected)
            <= 16.0 * Epsilon * Real'Max (abs Expected, Min_Positive),
            "helper tolerance");
      end Near;
   begin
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
   end Check_Helpers;
   procedure Verify_Helpers (Test : in out AUnit.Test_Fixtures.Test_Fixture);
   procedure Verify_Helpers (Test : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (Test);
      procedure F32 is new Check_Helpers (Float);
      procedure F64 is new Check_Helpers (Long_Float);
   begin
      F32;
      F64;
   end Verify_Helpers;
   procedure Verify_Reader (Test : in out AUnit.Test_Fixtures.Test_Fixture);
   procedure Verify_Reader (Test : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (Test);
      package Support is new Fixture_Support (Long_Float);
      use Support;
      use AUnit.Assertions;
      File : Ada.Text_IO.File_Type;
      use type Ada.Containers.Count_Type;
      procedure Count (Name : String);
      procedure Count (Name : String) is
         Table : constant Fixture_Table := Read (Name);
         Other : constant Fixture_Table :=
           Read
             ("go/testdata/fixtures/" & Name (Name'First + 15 .. Name'Last));
      begin
         --  Given each fixture, when read, then counts equal the Go copy.
         Assert (Table.Rows.Length = Other.Rows.Length, "Go row count");
         Assert (Column (Table, "function") = 1, "column lookup");
         Assert (Column (Table, "absent") = 0, "absent column");
      end Count;
   begin
      Count ("tests/fixtures/values.tsv");
      Count ("tests/fixtures/values_f32.tsv");
      Assert (Number ("nan", 1).Kind = Not_A_Number, "NaN");
      Assert (Number ("inf", 1).Kind = Positive_Infinity, "infinity");
      Assert (Number ("-inf", 1).Kind = Negative_Infinity, "-infinity");
      Assert (Number ("-", 1).Kind = Missing, "missing value");
      Assert (Number ("1.25", 1).Value = 1.25, "number");
      declare
         Parts : constant Fields.Vector :=
           Split ("a" & ASCII.HT & ASCII.HT, ASCII.HT);
      begin
         Assert
           (Parts.Length = 3 and then Parts (2) = "" and then Parts (3) = "",
            "empty TSV fields");
      end;
      begin
         Assert (Number ("bad", 7).Kind = Missing, "bad number accepted");
         Assert (False, "bad number accepted");
      exception
         when Error : Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (Error) = "line 7: bad number",
               "number line");
      end;
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "short");
      Ada.Text_IO.Close (File);
      begin
         declare
            Table : constant Fixture_Table := Read ("target/ada/bad.tsv");
         begin
            Assert (Table.Rows.Is_Empty, "bad row accepted");
         end;
         Assert (False, "bad row accepted");
      exception
         when Error : Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (Error) = "line 3: row width",
               "bad row must name its line");
      end;
   end Verify_Reader;
   generic
      type Real is digits <>;
   procedure Check_Replay;
   procedure Check_Replay is
      package Support is new Fixture_Support (Real);
      use Support;
      use Support.Model.Errors;
      use AUnit.Assertions;
      Table : Fixture_Table :=
        Read
          (if Real'Machine_Mantissa = 24
           then "tests/fixtures/values_f32.tsv"
           else "tests/fixtures/values.tsv");
      Names : Fields.Vector;
      Total : Natural := 0;
      function Oracle (Row : Fixture_Row) return Model.Scalar_Result;
      function Oracle (Row : Fixture_Row) return Model.Scalar_Result is
         Want   : constant String := Row.Data (3);
         Reason : constant Text_Access := new String'("test");
      begin
         if Want = "-" then
            return (Success, Real (Number (Row.Data (4), Row.Line).Value));
         elsif Want = "NoValue" then
            return (No_Value, (No_Value, Reason));
         elsif Want = "Singular" then
            return (Singular, (Singular, 0));
         elsif Want'Length > 6
           and then Want (Want'First .. Want'First + 5) = "Parse:"
         then
            return
              (Parse,
               (Parse,
                Reason,
                Natural'Value (Want (Want'First + 6 .. Want'Last))));
         else
            return
              (Invalid_Input,
               (Invalid_Input,
                Reason,
                new String'(Want (Want'First + 13 .. Want'Last))));
         end if;
      end Oracle;
      function Wrong (Row : Fixture_Row) return Model.Scalar_Result;
      function Wrong (Row : Fixture_Row) return Model.Scalar_Result is
         pragma Unreferenced (Row);
      begin
         return (Success, 0.0);
      end Wrong;
      procedure Reject (Expected : String; Use_Oracle : Boolean := False);
      procedure Reject (Expected : String; Use_Oracle : Boolean := False) is
      begin
         declare
            Got : constant Report :=
              Replay
                (Table,
                 "probe",
                 (if Use_Oracle then Oracle'Access else Wrong'Access));
         begin
            Assert (Got.Rows = 0, "wrong replay accepted");
         end;
         Assert (False, "wrong replay accepted");
      exception
         when Error : Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (Error) = Expected,
               "wrong replay diagnostic");
      end Reject;
      procedure Guards;
      procedure Guards is
      begin
         --  Given wrong values or errors, when replayed, then checks fail.
         Table.Rows.Clear;
         Table.Rows.Append
           (Fixture_Row'(2, Split ("probe,-,-,1,1,16,-,-,-", ',')));
         Reject ("line 2: route O");
         Table.Rows.Replace_Element
           (1, (2, Split ("probe,-,NoValue,-,-,-,-,-,-", ',')));
         Reject ("line 2: error differs");
         Table.Rows.Replace_Element
           (1, (2, Split ("probe,-,-,0,1,16,1,-,-", ',')));
         declare
            Got : constant Report := Replay (Table, "probe", Wrong'Access);
         begin
            Assert (Got.X_Rows = 1, "route X includes oracle deviation");
         end;
         Table.Rows.Replace_Element
           (1, (2, Split ("probe,-,-,0,1,16,-,up,group", ',')));
         Table.Rows.Append
           (Fixture_Row'(3, Split ("probe,-,-,0,1,16,-,down,group", ',')));
         Table.Rows.Replace_Element
           (1, (2, Split ("probe,-,-,1,1,16,-,up,group", ',')));
         Table.Rows.Replace_Element
           (2, (3, Split ("probe,-,-,0,1,16,-,up,group", ',')));
         Reject ("line 3: route P", True);
         Table.Rows.Replace_Element
           (2, (3, Split ("probe,-,-,0,1,16,-,down,group", ',')));
         begin
            declare
               Got : constant Report := Replay (Table, "probe", Oracle'Access);
            begin
               Assert (Got.Rows = 2, "route P accepts descending group");
            end;
         end;
      end Guards;
   begin
      --  Given oracle rows, when replayed at either precision, all pass.
      for Row of Table.Rows loop
         if not Names.Contains (Row.Data (1)) then
            Names.Append (Row.Data (1));
         end if;
      end loop;
      for Name of Names loop
         Total := Total + Replay (Table, Name, Oracle'Access).Rows;
      end loop;
      Assert (Total = Natural (Table.Rows.Length), "replay row count");
      Guards;
   end Check_Replay;
   procedure Verify_Replay (Test : in out AUnit.Test_Fixtures.Test_Fixture);
   procedure Verify_Replay (Test : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (Test);
      procedure F32 is new Check_Replay (Float);
      procedure F64 is new Check_Replay (Long_Float);
   begin
      F32;
      F64;
   end Verify_Replay;
   package Caller is new AUnit.Test_Caller (AUnit.Test_Fixtures.Test_Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Both float types", Verify'Access));
      Result.Add_Test (Caller.Create ("Float helpers", Verify_Helpers'Access));
      Result.Add_Test (Caller.Create ("Fixture reader", Verify_Reader'Access));
      Result.Add_Test (Caller.Create ("Fixture replay", Verify_Replay'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
