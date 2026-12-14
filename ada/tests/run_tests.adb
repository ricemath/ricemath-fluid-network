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
   package Tests is
      type Case_Type is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version (Test : in out Case_Type);
      procedure Errors (Test : in out Case_Type);
      procedure Constants (Test : in out Case_Type);
   end Tests;

   package body Tests is
      package F32 is new Ricemath_Fluid_Network (Float);
      package F64 is new Ricemath_Fluid_Network (Long_Float);
      use F32.Errors;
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
                    (Line = "version = """ & F32.Version & """"
                     and then Line = "version = """ & F64.Version & """",
                     "Ada version differs from Cargo.toml");
                  Found := True;
                  exit;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "version missing");
      end Version;

      procedure Match (Error : Error_Status; Expected : String);
      procedure Match (Error : Error_Status; Expected : String) is
      begin
         Assert (Text (Error) = Expected, "error text differs from Rust");
      end Match;
      procedure Errors (Test : in out Case_Type) is
         pragma Unreferenced (Test);
      begin
         --  Given each error, when formatted, then its Rust text is kept.
         Match ((Invalid_Input, Reason, Name), "invalid input l: r");
         Match
           ((Singular, 4),
            "singular: junction 4 has no path to a fixed-head node");
         Match ((No_Convergence, 7), "no convergence after 7 iterations");
         Match ((No_Value, Reason), "no value: r");
         Match ((Parse, Reason, 3), "parse error at line 3: r");
         Match
           ((Singular, 0),
            "singular: junction 0 has no path to a fixed-head node");
         Match
           ((No_Convergence, Natural'Last),
            "no convergence after"
            & Natural'Image (Natural'Last)
            & " iterations");
         Match ((Kind => Success), "");
      end Errors;

      generic
         type Real is digits <>;
         P, E, N, M : Real;
         B : Positive;
      procedure Check;
      procedure Check is
         package Model is new Ricemath_Fluid_Network (Real);
         use Model;
         procedure Compare (Actual, Expected : Real);
         procedure Compare (Actual, Expected : Real) is
         begin
            Assert (Actual = Expected, "constant differs from Rust");
         end Compare;
      begin
         Compare (Zero, 0.0);
         Compare (One, 1.0);
         Compare (Two, 2.0);
         Compare (Half, 0.5);
         Compare (Model.Pi, P);
         Compare (Model.Epsilon, E);
         Compare (Min_Positive, N);
         Compare (Max, M);
         Compare (Gravity, Real (Long_Float'(9.806_65)));
         Compare (Real (Mantissa_Digits), Real (B));
      end Check;

      procedure Constants (Test : in out Case_Type) is
         pragma Unreferenced (Test);
         procedure Test_F32 is new
           Check
             (Float,
              16#3.243F6C#,
              2.0**(-23),
              2.0**(-126),
              16#F.FFFFF#E31,
              24);
         procedure Test_F64 is new
           Check
             (Long_Float,
              16#3.243F6A8885A3#,
              2.0**(-52),
              2.0**(-1022),
              16#F.FFFFFFFFFFFF8#E255,
              53);
      begin
         --  Given each float type, when constants are read, Rust bits match.
         Test_F32;
         Test_F64;
      end Constants;
   end Tests;
   package Caller is new AUnit.Test_Caller (Tests.Case_Type);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Version", Tests.Version'Access));
      Result.Add_Test (Caller.Create ("Errors", Tests.Errors'Access));
      Result.Add_Test (Caller.Create ("Constants", Tests.Constants'Access));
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
