with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Fluid_Network;

procedure Run_Tests is
   package Foundation_Tests is
      type Case_Type is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version_Matches_Cargo (Test : in out Case_Type);
      procedure Error_Text_Matches_Rust (Test : in out Case_Type);
      procedure Constants_Match_Rust (Test : in out Case_Type);
   end Foundation_Tests;

   package body Foundation_Tests is
      package Single is new Ricemath_Fluid_Network (Float);
      package Double is new Ricemath_Fluid_Network (Long_Float);
      use Single.Errors;
      use AUnit.Assertions;

      Name   : constant Single.Errors.Text_Access := new String'("l");
      Reason : constant Single.Errors.Text_Access := new String'("r");
      procedure Version_Matches_Cargo (Test : in out Case_Type) is
         pragma Unreferenced (Test);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         --  Given Cargo.toml, when Version is read, then both types match.
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Ada.Strings.Fixed.Index (Line, "version = """) = 1 then
                  Assert
                    (Line = "version = """ & Single.Version & """",
                     "Ada version differs from Cargo.toml");
                  Found := True;
                  exit;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert
           (Found and then Single.Version = Double.Version,
            "version missing or instances differ");
      end Version_Matches_Cargo;

      procedure Error_Text_Matches_Rust (Test : in out Case_Type) is
         pragma Unreferenced (Test);
      begin
         --  Given each error, when formatted, then its Rust text is kept.
         Assert
           (Text ((Kind => Invalid_Input, Name => Name, Reason => Reason))
            = "invalid input l: r",
            "input");
         Assert
           (Text ((Kind => Singular, Junction => 4))
            = "singular: junction 4 has no path to a fixed-head node",
            "pivot");
         Assert
           (Text ((Kind => No_Convergence, Iterations => 7))
            = "no convergence after 7 iterations",
            "iterations");
         Assert
           (Text ((Kind => No_Value, Reason => Reason)) = "no value: r",
            "result");
         Assert
           (Text ((Kind => Parse, Line => 3, Reason => Reason))
            = "parse error at line 3: r",
            "parse");
         Assert
           (Text ((Kind => Singular, Junction => 0))
            = "singular: junction 0 has no path to a fixed-head node",
            "zero");
         Assert
           (Text ((Kind => No_Convergence, Iterations => Natural'Last))
            = "no convergence after"
              & Natural'Image (Natural'Last)
              & " iterations",
            "large index");
         Assert (Text ((Kind => Success)) = "", "success");
      end Error_Text_Matches_Rust;

      generic
         type Real is digits <>;
         Pi, Epsilon, Minimum, Maximum : Real;
         Bits : Positive;
      procedure Check_Constants;
      procedure Check_Constants is
         package Model is new Ricemath_Fluid_Network (Real);
         use type Model.Real_Array;
         Actual   : constant Model.Real_Array :=
           (Model.Zero,
            Model.One,
            Model.Two,
            Model.Half,
            Model.Pi,
            Model.Epsilon,
            Model.Min_Positive,
            Model.Max,
            Model.Gravity,
            Real (Model.Mantissa_Digits));
         Expected : constant Model.Real_Array :=
           (0.0,
            1.0,
            2.0,
            0.5,
            Pi,
            Epsilon,
            Minimum,
            Maximum,
            Real (Long_Float'(9.806_65)),
            Real (Bits));
      begin
         Assert (Actual = Expected, "constants differ from Rust");
      end Check_Constants;

      procedure Constants_Match_Rust (Test : in out Case_Type) is
         pragma Unreferenced (Test);
         procedure Check_Single is new
           Check_Constants
             (Float,
              16#3.243F6C#,
              2.0**(-23),
              2.0**(-126),
              16#F.FFFFF#E31,
              24);
         procedure Check_Double is new
           Check_Constants
             (Long_Float,
              16#3.243F6A8885A3#,
              2.0**(-52),
              2.0**(-1022),
              16#F.FFFFFFFFFFFF8#E255,
              53);
      begin
         --  Given each float type, when constants are read, Rust bits match.
         Check_Single;
         Check_Double;
      end Constants_Match_Rust;
   end Foundation_Tests;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Case_Type);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create
           ("Version matches Cargo",
            Foundation_Tests.Version_Matches_Cargo'Access));
      Result.Add_Test
        (Caller.Create
           ("Errors match Rust",
            Foundation_Tests.Error_Text_Matches_Rust'Access));
      Result.Add_Test
        (Caller.Create
           ("Constants match Rust",
            Foundation_Tests.Constants_Match_Rust'Access));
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
