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
with Ricemath_Fluid_Network_Errors;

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

      Name   : aliased constant String := "l";
      Reason : aliased constant String := "r";
      function Equal (Left, Right : String) return Boolean;
      function Equal (Left, Right : Float) return Boolean;
      function Equal (Left, Right : Long_Float) return Boolean;
      function Equal (Left, Right : String) return Boolean
      is (Left = Right);
      function Equal (Left, Right : Float) return Boolean
      is (Left = Right);
      function Equal (Left, Right : Long_Float) return Boolean
      is (Left = Right);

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
           (Found and then Equal (Single.Version, Double.Version),
            "version missing or instances differ");
      end Version_Matches_Cargo;

      procedure Error_Text_Matches_Rust (Test : in out Case_Type) is
         pragma Unreferenced (Test);
      begin
         --  Given each error, when formatted, then its Rust text is kept.
         Assert
           (Text
              ((Kind   => Invalid_Input,
                Name   => Name'Access,
                Reason => Reason'Access))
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
           (Text ((Kind => No_Value, Reason => Reason'Access)) = "no value: r",
            "result");
         Assert
           (Text ((Kind => Parse, Line => 3, Reason => Reason'Access))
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

      procedure Constants_Match_Rust (Test : in out Case_Type) is
         pragma Unreferenced (Test);
         C64 : constant Long_Float := 9.806_65;
         S   : constant Single.Scalar_Result :=
           (Kind => Success, Value => 2.0);
         D   : constant Double.Scalar_Result :=
           (Kind => Double.Errors.Success, Value => 2.0);
      begin
         --  Given both types, when Gravity is read, then Rust rounding holds.
         Assert (Equal (Single.Zero, 0.0), "Float zero");
         Assert (Equal (Double.Zero, 0.0), "Long_Float zero");
         Assert (Equal (Single.One, 1.0), "Float one");
         Assert (Equal (Double.One, 1.0), "Long_Float one");
         Assert (Equal (Single.Two, 2.0), "Float two");
         Assert (Equal (Double.Two, 2.0), "Long_Float two");
         Assert (Equal (Single.Half, 0.5), "Float half");
         Assert (Equal (Double.Half, 0.5), "Long_Float half");
         Assert (Equal (Single.Pi, 16#3.243F6C#), "Float pi");
         Assert (Equal (Double.Pi, 16#3.243F6A8885A3#), "Long_Float pi");
         Assert (Equal (Single.Epsilon, 2.0**(-23)), "Float epsilon");
         Assert (Equal (Double.Epsilon, 2.0**(-52)), "Long_Float epsilon");
         Assert (Equal (Single.Min_Positive, 2.0**(-126)), "Float minimum");
         Assert
           (Equal (Double.Min_Positive, 2.0**(-1022)), "Long_Float minimum");
         Assert (Equal (Single.Max, 16#F.FFFFF#E31), "Float maximum");
         Assert
           (Equal (Double.Max, 16#F.FFFFFFFFFFFF8#E255), "Long_Float maximum");
         Assert (Equal (Float (Single.Mantissa_Digits), 24.0), "Float bits");
         Assert
           (Equal (Float (Double.Mantissa_Digits), 53.0), "Long_Float bits");
         Assert (Equal (Single.Gravity, Float (C64)), "Float gravity");
         Assert (Equal (Double.Gravity, C64), "Long_Float gravity");
         Assert
           (Equal (S.Value, 2.0) and Equal (D.Value, 2.0),
            "success result payloads");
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
