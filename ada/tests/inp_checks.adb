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
   type Id_Ptr is access Id_Array;
   type Junction_Ptr is access Junction_Array;
   type Fixed_Ptr is access Fixed_Head_Array;
   type Tank_Ptr is access Tank_Array;
   type Pipe_Ptr is access Pipe_Array;
   --  Tables on the heap: the test needs access values of a named type.
   function Make (NJ, NR, NT, NP : Natural) return Inp_Tables;
   function Make (NJ, NR, NT, NP : Natural) return Inp_Tables is
      JI : constant Id_Ptr := new Id_Array (0 .. NJ - 1);
      RI : constant Id_Ptr := new Id_Array (0 .. NR - 1);
      TI : constant Id_Ptr := new Id_Array (0 .. NT - 1);
      PI : constant Id_Ptr := new Id_Array (0 .. NP - 1);
      J  : constant Junction_Ptr :=
        new Junction_Array'(0 .. NJ - 1 => (0.0, 0.0));
      R  : constant Fixed_Ptr :=
        new Fixed_Head_Array'(0 .. NR - 1 => (Head => 0.0));
      T  : constant Tank_Ptr :=
        new Tank_Array'(0 .. NT - 1 => (0.0, 0.0, 0.0, 0.0, 0.0));
      P  : constant Pipe_Ptr :=
        new Pipe_Array'(0 .. NP - 1 => (0, 0, 0.0, 0.0, 0.0, 0.0, True));
   begin
      return (JI, RI, TI, PI, J, R, T, P);
   end Make;
   function Pick
     (Tables : Inp_Tables; Options : Inp_Options; Kind, I : Natural)
      return Real;
   function Pick
     (Tables : Inp_Tables; Options : Inp_Options; Kind, I : Natural)
      return Real
   is
   begin
      return
        (case Kind is
           when 0      => Tables.Junctions (I).Elevation,
           when 1      => Tables.Junctions (I).Demand,
           when 2      => Tables.Reservoirs (I).Head,
           when 3      => Tables.Tanks (I).Elevation,
           when 4      => Tables.Tanks (I).Init_Level,
           when 5      => Tables.Tanks (I).Min_Level,
           when 6      => Tables.Tanks (I).Max_Level,
           when 7      => Tables.Tanks (I).Diameter,
           when 8      => Real (Tables.Pipes (I).Start),
           when 9      => Real (Tables.Pipes (I).End_Node),
           when 10     => Tables.Pipes (I).Length,
           when 11     => Tables.Pipes (I).Diameter,
           when 12     => Tables.Pipes (I).Roughness,
           when 13     => Tables.Pipes (I).Minor_Loss,
           when 14     => (if Tables.Pipes (I).Open then 1.0 else 0.0),
           when 15     => Real (Flow_Units'Pos (Options.Units)),
           when others => Real (Headloss_Formula'Pos (Options.Headloss)));
   end Pick;
   function Evaluate_Read (Row : Fixture_Row) return Scalar_Result;
   function Evaluate_Read (Row : Fixture_Row) return Scalar_Result is
      A     : constant Fields.Vector := Split (Row.Data (2), ',');
      Code  : constant Natural := Natural (Number (A (1), Row.Line).Value);
      Text  : constant String := Source (Code);
      Kind  : constant Natural := Natural (Number (A (2), Row.Line).Value);
      Index : constant Natural := Natural (Number (A (3), Row.Line).Value);
      C     : constant Input.Count_Result := Input.Counts (Text);
   begin
      if C.Kind /= Success then
         return (Parse, C.Error);
      end if;
      declare
         Tables : Inp_Tables :=
           Make
             (C.Value.Junctions,
              C.Value.Reservoirs,
              C.Value.Tanks,
              C.Value.Pipes);
         Item   : constant Input.Option_Result := Input.Read (Text, Tables);
      begin
         if Item.Kind /= Success then
            return (Parse, Item.Error);
         end if;
         return (Success, Pick (Tables, Item.Value, Kind, Index));
      end;
   end Evaluate_Read;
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
   procedure Section_Checks;
   procedure Section_Checks is
      LF     : constant String := [ASCII.LF];
      Values : Real_Array (0 .. 3) := [others => 0.0];
      Short  : Real_Array (0 .. 1) := [others => 0.0];
      Count  : Input.Natural_Result;
      Times  : Input.Times_Result;
   begin
      --  Given a pattern on two lines, when read, then values join in order.
      Count :=
        Input.Pattern_Read
          ("[PATTERNS]" & LF & "P1 1.0 0.5" & LF & "P1 2.0", "P1", Values);
      Assert
        (Count.Kind = Success
         and then Count.Value = 3
         and then Values (0) = 1.0
         and then Values (2) = 2.0,
         "pattern joins lines");
      Count :=
        Input.Pattern_Read ("[PATTERNS]" & LF & "P1 1 2 3", "Q", Values);
      Assert (Count.Kind = Success and then Count.Value = 0, "absent id");
      Count :=
        Input.Pattern_Read ("[PATTERNS]" & LF & "P1 1 2 3", "P1", Short);
      Assert (Count.Kind = Invalid_Input, "pattern out too short");
      Count := Input.Pattern_Read ("[PATTERNS]" & LF & "P1 x", "P1", Values);
      Assert
        (Count.Kind = Parse and then Count.Error.Line = 2,
         "pattern bad number");
      --  Given a curve, when read, then points are x, y pairs.
      Count :=
        Input.Curve_Read
          ("[CURVES]" & LF & "C1 0 30" & LF & "C1 10 20", "C1", Values);
      Assert
        (Count.Kind = Success
         and then Count.Value = 2
         and then Values (2) = 10.0
         and then Values (3) = 20.0,
         "curve points");
      Count := Input.Curve_Read ("[CURVES]" & LF & "C1 0", "C1", Values);
      Assert (Count.Kind = Parse, "curve too few fields");
      --  Given times, when read, then seconds follow the clock rules.
      Times :=
        Input.Times_Read
          ("[TIMES]"
           & LF
           & "Duration 24:00"
           & LF
           & "Hydraulic Timestep 15 min");
      Assert
        (Times.Kind = Success
         and then Times.Value.Duration = 86400.0
         and then Times.Value.Hydraulic_Step = 900.0
         and then Times.Value.Pattern_Step = 3600.0,
         "times");
      Times := Input.Times_Read ("[TIMES]" & LF & "Duration 5 years");
      Assert (Times.Kind = Parse, "unknown time unit");
      --  Given each flow unit, when factors are read, then they are exact.
      for U in Flow_Units loop
         Assert
           (Input.Length_Factor (U)
            = (if U <= AFD then Real (0.3048) else 1.0),
            "length factor");
         Assert
           (Input.Diameter_Factor (U)
            = (if U <= AFD then Real (0.0254) else Real (0.001)),
            "diameter factor");
      end loop;
   end Section_Checks;
   procedure Read_Checks;
   procedure Read_Checks is
      Text  : constant String := "[JUNCTIONS]" & ASCII.LF & "j 1" & ASCII.LF;
      Good  : Inp_Tables := Make (1, 0, 0, 0);
      Wrong : Inp_Tables := Make (0, 0, 0, 0);
   begin
      --  Given a valid file, when read, then the options are the defaults.
      declare
         Item : constant Input.Option_Result := Input.Read (Text, Good);
      begin
         Assert
           (Item.Kind = Success
            and then Item.Value = (GPM, Hazen_Williams)
            and then Good.Junctions (0).Elevation = 1.0,
            "read defaults");
      end;
      --  Given a table with the wrong length, when read, then it is refused.
      declare
         Item : constant Input.Option_Result := Input.Read (Text, Wrong);
      begin
         Assert
           (Item.Kind = Invalid_Input
            and then Item.Error.Name.all = "tables",
            "read length");
      end;
   end Read_Checks;
   procedure Run is
   begin
      --  Given generated rows, when replayed, then bounds and errors match.
      Assert
        (Replay (Table, "inp_counts", Evaluate'Access) = 29, "counts rows");
      Assert
        (Replay (Table, "flow_unit_factor", Evaluate'Access) = 11,
         "unit rows");
      Assert
        (Replay (Table, "inp_read", Evaluate_Read'Access) = 60, "read rows");
      Syntax_Checks;
      Section_Checks;
      Read_Checks;
   end Run;
end Inp_Checks;
