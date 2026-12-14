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
   package Checks is
      type Case_Type is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version (Test : in out Case_Type);
      procedure Errors (Test : in out Case_Type);
      procedure Constants (Test : in out Case_Type);
   end Checks;

   package body Checks is
      package F32 is new Ricemath_Fluid_Network (Float);
      package F64 is new Ricemath_Fluid_Network (Long_Float);
      use F32.Errors;
      function Equal (Left, Right : String) return Boolean
      is (Left = Right);
      use AUnit.Assertions;

      Name   : constant F32.Errors.Text_Access := new String'("l");
      Reason : constant F32.Errors.Text_Access := new String'("r");
      procedure Version (Test : in out Case_Type) is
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
                    (Line = "version = """ & F32.Version & """",
                     "Ada version differs from Cargo.toml");
                  Found := True;
                  exit;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert
           (Found and then Equal (F32.Version, F64.Version),
            "version missing or instances differ");
      end Version;

      procedure Errors (Test : in out Case_Type) is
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
      end Errors;

      generic
         type Real is digits <>;
         Pi, Epsilon, Minimum, Maximum : Real;
         Bits : Positive;
      procedure Check_Constants;
      procedure Check_Constants is
         package Model is new Ricemath_Fluid_Network (Real);
         use Model;
         procedure Check (Actual, Expected : Real) is
         begin
            Assert (Actual = Expected, "constant differs from Rust");
         end Check;
      begin
         Check (Zero, 0.0);
         Check (One, 1.0);
         Check (Two, 2.0);
         Check (Half, 0.5);
         Check (Model.Pi, Pi);
         Check (Model.Epsilon, Epsilon);
         Check (Min_Positive, Minimum);
         Check (Max, Maximum);
         Check (Gravity, Real (Long_Float'(9.806_65)));
         Check (Real (Mantissa_Digits), Real (Bits));
      end Check_Constants;

      procedure Constants (Test : in out Case_Type) is
         pragma Unreferenced (Test);
         procedure Check_F32 is new
           Check_Constants
             (Float,
              16#3.243F6C#,
              2.0**(-23),
              2.0**(-126),
              16#F.FFFFF#E31,
              24);
         procedure Check_F64 is new
           Check_Constants
             (Long_Float,
              16#3.243F6A8885A3#,
              2.0**(-52),
              2.0**(-1022),
              16#F.FFFFFFFFFFFF8#E255,
              53);
      begin
         --  Given each float type, when constants are read, Rust bits match.
         Check_F32;
         Check_F64;
      end Constants;
   end Checks;
   package Caller is new AUnit.Test_Caller (Checks.Case_Type);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Version matches Cargo", Checks.Version'Access));
      Result.Add_Test
        (Caller.Create ("Errors match Rust", Checks.Errors'Access));
      Result.Add_Test
        (Caller.Create ("Constants match Rust", Checks.Constants'Access));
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
