with Ada.Strings.Fixed;
with Ada.Text_IO;
with Fixture_Support;
with Ricemath_Fluid_Network.Inp;
with Ricemath_Fluid_Network.Uncertain;

package body Inp_Sections_Checks
  with SPARK_Mode => Off
is
   --  Values are test numbers; the pump reference rows come from the oracle.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support.Model;
   use Support.Model.Errors;
   procedure Assert (Ok : Boolean; Message : String);
   procedure Assert (Ok : Boolean; Message : String) is
   begin
      if not Ok then
         Ada.Text_IO.Put_Line ("FAILED: " & Message);
      end if;
   end Assert;
   package Input is new Support.Model.Inp;
   use type Input.Valve_Kind;
   package Unc is new Support.Model.Uncertain;
   use Unc;
   Tol : constant Real :=
     (if Real'Machine_Mantissa = 24 then 1.0E-4 else 1.0E-10);
   function Close (A, B : Real) return Boolean
   is (abs (A - B) <= 1000.0 * Tol * Real'Max (abs B, 1.0E-30));
   function Num (Text : String) return Real
   is (Real (Support.Number (Text, 1).Value));

   Jid    : aliased Id_Array := [0 => (1, 2)];
   Rid    : aliased Id_Array := [0 => (4, 5)];
   Tid    : aliased Id_Array := [0 => (7, 8)];
   Pid    : aliased Id_Array := [0 => (10, 11)];
   Bad_Id : aliased Id_Array := [0 => (1, 0)];
   Jn     : aliased Junction_Array := [0 => (10.0, 2.0)];
   Rs     : aliased Fixed_Head_Array := [0 => (Head => 100.0)];
   Tk     : aliased Tank_Array := [0 => (1.0, 2.0, 0.5, 4.0, 10.0)];
   Pp     : aliased Pipe_Array :=
     [0 => (0, 1, 1000.0, 12.0, 100.0, 0.0, True)];
   Tables : Inp_Tables :=
     (Junction_Ids  => Jid'Access,
      Reservoir_Ids => Rid'Access,
      Tank_Ids      => Tid'Access,
      Pipe_Ids      => Pid'Access,
      Junctions     => Jn'Access,
      Reservoirs    => Rs'Access,
      Tanks         => Tk'Access,
      Pipes         => Pp'Access);

   --  Given pump rows, when read, then the fields, defaults and errors agree
   --  with the Rust function.
   procedure Pumps;
   procedure Pumps is
      Text : constant String :=
        "[PUMPS]" & ASCII.LF
        & "PU1 A B HEAD C1 SPEED 0.9" & ASCII.LF
        & "PU2 B C power 20" & ASCII.LF
        & "[BAD]" & ASCII.LF & "x y z" & ASCII.LF;
      R1   : constant Input.Pump_Result := Input.Pump_Read (Text, 0);
      R2   : constant Input.Pump_Result := Input.Pump_Read (Text, 1);
      R3   : constant Input.Pump_Result := Input.Pump_Read (Text, 2);
      Bad  : constant Input.Pump_Result :=
        Input.Pump_Read ("[PUMPS]" & ASCII.LF & "P A B FLOW 3", 0);
      Few  : constant Input.Pump_Result :=
        Input.Pump_Read ("[PUMPS]" & ASCII.LF & "P A", 0);
      Key  : constant Input.Pump_Result :=
        Input.Pump_Read ("[PUMPS]" & ASCII.LF & "P A B SPEED", 0);
      Numb : constant Input.Pump_Result :=
        Input.Pump_Read ("[PUMPS]" & ASCII.LF & "P A B SPEED x", 0);
   begin
      Assert
        (R1.Kind = Success
         and then R1.Value.Found
         and then Text (R1.Value.Id.First .. R1.Value.Id.Last) = "PU1"
         and then Text (R1.Value.Curve.First .. R1.Value.Curve.Last) = "C1"
         and then not R1.Value.Has_Power
         and then Close (R1.Value.Speed, 0.9),
         "pump 1");
      Assert
        (R2.Kind = Success
         and then R2.Value.Curve.Last < R2.Value.Curve.First
         and then R2.Value.Has_Power
         and then R2.Value.Power = 20.0
         and then R2.Value.Speed = 1.0,
         "pump 2 defaults");
      Assert (R3.Kind = Success and then not R3.Value.Found, "no pump 3");
      Assert (Bad.Kind = Parse, "unknown keyword");
      Assert (Few.Kind = Parse, "too few fields");
      Assert (Key.Kind = Parse, "keyword without value");
      Assert (Numb.Kind = Parse, "bad number");
   end Pumps;

   procedure Valves;
   procedure Valves is
      Text : constant String :=
        "[VALVES]" & ASCII.LF
        & "V1 A B 300 PRV 40" & ASCII.LF
        & "V2 B C 100 tcv 2 0.5" & ASCII.LF;
      V1   : constant Input.Valve_Result := Input.Valve_Read (Text, 0);
      V2   : constant Input.Valve_Result := Input.Valve_Read (Text, 1);
      V3   : constant Input.Valve_Result := Input.Valve_Read (Text, 2);
      Bad  : constant Input.Valve_Result :=
        Input.Valve_Read ("[VALVES]" & ASCII.LF & "V A B 1 XYZ 2", 0);
      Few  : constant Input.Valve_Result :=
        Input.Valve_Read ("[VALVES]" & ASCII.LF & "V A B 1 PRV", 0);
   begin
      Assert
        (V1.Kind = Success
         and then V1.Value.Found
         and then V1.Value.Kind = Input.PRV
         and then V1.Value.Setting = 40.0
         and then V1.Value.Minor_Loss = 0.0
         and then V1.Value.Diameter = 300.0,
         "valve 1");
      Assert
        (V2.Kind = Success
         and then V2.Value.Kind = Input.TCV
         and then V2.Value.Minor_Loss = 0.5,
         "valve 2");
      Assert (V3.Kind = Success and then not V3.Value.Found, "no valve 3");
      Assert (Bad.Kind = Parse, "unknown valve type");
      Assert (Few.Kind = Parse, "valve too few fields");
   end Valves;

   procedure Convert_And_Write;
   procedure Convert_And_Write is
      Text   : constant String := "J1 R1 T1 P1";
      Buf    : String (1 .. 400) := [others => ' '];
      Tiny   : String (1 .. 10);
      Out_1  : Input.Natural_Result;
      Fault  : Support.Model.Error_Status;
   begin
      Out_1 := Input.Write ((GPM, Hazen_Williams), Tables, Text, Buf);
      Assert (Out_1.Kind = Success, "write ok");
      declare
         Done : constant String := Buf (1 .. Out_1.Value);
      begin
         Assert
           (Ada.Strings.Fixed.Index (Done, "UNITS GPM") > 0, "writes units");
         Assert
           (Ada.Strings.Fixed.Index (Done, "P1 J1 R1") > 0,
            "pipe nodes by index");
      end;
      Assert
        (Input.Write ((GPM, Hazen_Williams), Tables, Text, Tiny).Kind
         = Invalid_Input,
         "out too short");
      Tables.Junction_Ids := Bad_Id'Access;
      Assert
        (Input.Write ((GPM, Hazen_Williams), Tables, Text, Buf).Kind
         = Invalid_Input,
         "id that cannot be read back");
      Tables.Junction_Ids := Jid'Access;
      Pp (0).End_Node := 5;
      Assert
        (Input.Write ((GPM, Hazen_Williams), Tables, Text, Buf).Kind
         = Invalid_Input,
         "node index out of range");
      Pp (0).End_Node := 1;
      Fault := Input.Convert_Si (GPM, Tables);
      Assert (Fault.Kind = Success, "convert ok");
      Assert (Close (Rs (0).Head, 30.48), "reservoir head in m");
      Assert (Close (Pp (0).Diameter, 12.0 * 0.0254), "diameter in m");
      Assert
        (Close (Jn (0).Demand, 2.0 * Input.Flow_Unit_Factor (GPM)), "demand");
      Jn (0).Demand := Real'Last;
      Assert
        (Input.Convert_Si (CFS, Tables).Kind = No_Value,
         "overflow gives no value");
   end Convert_And_Write;

   --  Given the oracle rows, when the uncertain pump forms run with exact
   --  inputs, then the gradients agree with the reference.
   procedure Reference;
   procedure Reference is
      use Ada.Text_IO;
      File : File_Type;
      Rows : Natural := 0;
   begin
      Open (File, In_File, "tests/data/pump_uncertain_reference.tsv");
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  C : constant Support.Fields.Vector :=
                    Support.Split (Line, ASCII.HT);
                  X : constant Support.Fields.Vector :=
                    Support.Split (C.Element (3), ',');
                  D : constant Support.Fields.Vector :=
                    Support.Split (C.Element (4), ',');
                  K : constant Natural := Natural'Value (C.Element (2));
                  Curve : constant Measured_Triple :=
                    [Exact (Num (X.Element (1))),
                     Exact (Num (X.Element (2))),
                     Exact (Num (X.Element (3)))];
                  Speed : constant Measured := Exact (Num (X.Element (4)));
                  Last  : constant Measured := Exact (Num (X.Element (5)));
                  R     : constant Output_Result :=
                    (if C.Element (1) = "pump_gain"
                     then Pump_Gain (Curve, Speed, Last)
                     else Pump_Flow_At_Head (Curve, Speed, Last));
                  G     : constant Real_Array :=
                    (if R.Kind = Success
                     then Gradient (R.Value (K))
                     else [0.0]);
                  Okay  : Boolean := R.Kind = Success and then G'Length = 5;
               begin
                  for I in 1 .. 5 loop
                     Okay :=
                       Okay
                       and then abs (G (I - 1) - Num (D.Element (I)))
                                <= 0.01
                                   * Real'Max (abs Num (D.Element (I)), 1.0);
                  end loop;
                  Assert (Okay, "pump gradient row " & Line (1 .. 12));
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Rows = 48, "all pump reference rows replayed");
   end Reference;

   procedure Invalid_Forms;
   procedure Invalid_Forms is
      Ok    : constant Measured := (1.0, 0.0);
      Curve : constant Measured_Triple := [(4.0, 0.0), (1.0, 0.0), (2.0, 0.0)];
      Neg   : constant Measured := (1.0, -1.0);
   begin
      Assert
        (Pump_Gain (Curve, Neg, Ok).Kind = Invalid_Input,
         "gain std_dev below 0");
      Assert
        (Pump_Gain (Curve, (-1.0, 0.0), Ok).Kind = Invalid_Input,
         "gain speed not positive");
      Assert
        (Pump_Flow_At_Head (Curve, Ok, (5.0, 0.0)).Kind = Invalid_Input,
         "head at or above the shutoff");
      Assert
        (Pump_Flow_At_Head (Curve, Ok, (3.0, 0.5)).Kind = Success
         and then Note (Pump_Flow_At_Head (Curve, Ok, (3.9, 0.1)).Value (0))
                  = Near_Limit,
         "near the shutoff");
   end Invalid_Forms;

   procedure Run is
   begin
      Pumps;
      Valves;
      Convert_And_Write;
      Reference;
      Invalid_Forms;
   end Run;
end Inp_Sections_Checks;
