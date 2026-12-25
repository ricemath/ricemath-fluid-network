with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;

package body Doc_Checks
  with SPARK_Mode => Off
is
   package IO renames Ada.Text_IO;
   package U renames Ada.Strings.Unbounded;
   use type U.Unbounded_String;

   Alire : constant String := "ada/alire.toml";
   Page  : constant String := "docs/ada.md";

   function Read (Name : String) return String;
   function Read (Name : String) return String is
      File   : IO.File_Type;
      Result : U.Unbounded_String;
   begin
      IO.Open (File, IO.In_File, Name);
      while not IO.End_Of_File (File) loop
         U.Append (Result, IO.Get_Line (File) & Character'Val (10));
      end loop;
      IO.Close (File);
      return U.To_String (Result);
   end Read;

   function Has (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   --  The one-line description in the Alire file has at most 72 characters.
   procedure Check_Alire;
   procedure Check_Alire is
      Text  : constant String := Read (Alire);
      Start : constant Natural :=
        Ada.Strings.Fixed.Index (Text, "description = """);
      Stop  : Natural;
   begin
      for Key in 1 .. 9 loop
         declare
            Field : constant String :=
              (case Key is
                 when 1      => "description = ",
                 when 2      => "long-description = ",
                 when 3      => "website = ",
                 when 4      => "authors = [""Kevin J. Rice""]",
                 when 5      =>
                   "maintainers = [""Kevin J. Rice <info@ricemath.com>""]",
                 when 6      => "licenses = ",
                 when 7      => "tags = [",
                 when 8      => "maintainers-logins = [""justanyone""]",
                 when others => "https://ricemath.com/fluidnetwork");
         begin
            AUnit.Assertions.Assert
              (Has (Text, Field), "alire.toml lacks " & Field);
         end;
      end loop;
      AUnit.Assertions.Assert (Start > 0, "alire.toml has no description");
      Stop := Ada.Strings.Fixed.Index (Text (Start + 15 .. Text'Last), """");
      AUnit.Assertions.Assert
        (Stop - (Start + 15) <= 72, "description has more than 72 characters");
   end Check_Alire;

   --  Each public subprogram of a package spec has a header in the page.
   procedure Check_Function
     (Page_Text : String; Spec : String; Header : String);
   procedure Check_Function
     (Page_Text : String; Spec : String; Header : String)
   is
      Text : constant String := Read ("ada/src/" & Spec);
   begin
      AUnit.Assertions.Assert
        (Has (Text, " " & Ada.Characters.Handling.To_Lower (Header))
         or else Has (Text, " " & Header),
         Spec & " has no subprogram " & Header);
      AUnit.Assertions.Assert
        (Has (Page_Text, "### " & Header & Character'Val (10)),
         Page & " has no section for " & Header);
   end Check_Function;

   procedure Run is
      Pre  : constant String := "ricemath_fluid_network-";
      Text : constant String := Read (Page);
   begin
      Check_Alire;
      Check_Function (Text, Pre & "headloss.ads", "Hazen_Williams_Loss");
      Check_Function (Text, Pre & "headloss.ads", "Hazen_Williams_Resistance");
      Check_Function (Text, Pre & "manning.ads", "Manning_Loss");
      Check_Function (Text, Pre & "minor.ads", "Minor_Loss");
      Check_Function (Text, Pre & "pump.ads", "Pump_Curve_One_Point");
      Check_Function (Text, Pre & "pump.ads", "Pump_Curve_Three_Points");
      Check_Function (Text, Pre & "pump.ads", "Pump_Gain");
      Check_Function (Text, Pre & "pump.ads", "Pump_Flow_At_Head");
      Check_Function (Text, Pre & "demand.ads", "Emitter_Flow");
      Check_Function (Text, Pre & "demand.ads", "Pressure_Demand");
      Check_Function (Text, Pre & "tank_ops.ads", "Tank_Area");
      Check_Function (Text, Pre & "tank_ops.ads", "Tank_Volume");
      Check_Function (Text, Pre & "tank_ops.ads", "Tank_Step");
      Check_Function (Text, Pre & "tank_ops.ads", "Pattern_Factor");
      Check_Function (Text, Pre & "tank_ops.ads", "Curve_Tank_Volume");
      Check_Function (Text, Pre & "tank_ops.ads", "Curve_Tank_Level");
      Check_Function (Text, Pre & "tank_ops.ads", "Tank_Fill_Time");
      Check_Function (Text, Pre & "tank_ops.ads", "Curve_Tank_Fill_Time");
      Check_Function (Text, Pre & "tank_ops.ads", "Curve_Tank_Step");
      Check_Function (Text, Pre & "inp.ads", "Flow_Unit_Factor");
      Check_Function (Text, Pre & "inp.ads", "Pump_Read");
      Check_Function (Text, Pre & "inp.ads", "Valve_Read");
      Check_Function (Text, Pre & "inp.ads", "Convert_Si");
      Check_Function (Text, Pre & "inp.ads", "Write");
      Check_Function (Text, Pre & "linalg.ads", "Ldlt_Solve");
      Check_Function (Text, Pre & "model.ads", "Work_Len");
      Check_Function (Text, Pre & "model.ads", "Check_Slices");
      AUnit.Assertions.Assert
        (Has (Text, "### Inp_Counts" & Character'Val (10)), "no Inp_Counts");
      AUnit.Assertions.Assert
        (Has (Text, "### Eps_Run" & Character'Val (10)), "no Eps_Run");
   end Run;
end Doc_Checks;
