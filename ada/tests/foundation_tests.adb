with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Fluid_Network;
with Ricemath_Fluid_Network_Errors;

package body Foundation_Tests is
   package Single is new Ricemath_Fluid_Network (Float);
   package Double is new Ricemath_Fluid_Network (Long_Float);
   use Ricemath_Fluid_Network_Errors;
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
      --  Given Cargo.toml, when Version is read, then both instances match it.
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
      --  Given each error, when formatted, then its Rust Display text is kept.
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
      S   : constant Single.Scalar_Result := (Kind => Success, Value => 2.0);
      D   : constant Double.Scalar_Result := (Kind => Success, Value => 2.0);
   begin
      --  Given both real types, when Gravity is read, then Rust rounding holds.
      Assert (Equal (Single.Gravity, Float (C64)), "Float gravity");
      Assert (Equal (Double.Gravity, C64), "Long_Float gravity");
      Assert
        (Equal (S.Value, 2.0) and Equal (D.Value, 2.0),
         "success result payloads");
   end Constants_Match_Rust;
end Foundation_Tests;
