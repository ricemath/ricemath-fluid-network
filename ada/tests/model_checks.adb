with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Model;

package body Model_Checks
  with SPARK_Mode => Off
is
   --  Tests use float arithmetic and nonfinite inputs.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package M is new Support.Model.Model;
   function Twice (X : Real) return Real
   is (X + X);
   Inf : constant Real := Twice (Real'Last);
   Nan : constant Real := Inf - Inf;
   procedure Match
     (Got    : Support.Model.Error_Status;
      Name   : String := "";
      Reason : String := "");
   procedure Match
     (Got    : Support.Model.Error_Status;
      Name   : String := "";
      Reason : String := "") is
   begin
      Assert
        ((if Name = ""
          then Got.Kind = Success
          else Got.Kind = Invalid_Input and then Got.Name.all = Name),
         "model error: " & Name);
      if Reason /= "" then
         Assert
           (Support.Model.Text (Got) = "invalid input " & Name & ": " & Reason,
            "model error text");
      end if;
   end Match;
   J   : aliased Junction_Array := [7 => (10.0, 0.01)];
   F   : aliased Fixed_Head_Array := [(Head => 50.0), (Head => -10.0)];
   P   : aliased Pipe_Array := [(1, 0, 100.0, 0.2, 120.0, 0.0, True)];
   EJ  : aliased Junction_Array := [1 .. 0 => (0.0, 0.0)];
   EF  : aliased Fixed_Head_Array := [1 .. 0 => (Head => 0.0)];
   EP  : aliased Pipe_Array := [1 .. 0 => (0, 0, 0.0, 0.0, 0.0, 0.0, False)];
   Net : Network := (J'Access, F'Access, P'Access);
   W   : constant Real_Array (3 .. 10) := [others => Nan];
   H   : constant Real_Array := [Nan];
   Q   : constant Real_Array := [Inf];
   procedure Network_Checks;
   procedure Network_Checks is
   begin
      Assert (M.Nodes (Net) = 3, "node count");
      Match (M.Check (Net));
      J (7).Elevation := Nan;
      Net.Fixed := EF'Access;
      Match
        (M.Check (Net), "junctions", "elevation and demand must be finite");
      J (7) := (-10.0, Inf);
      Match (M.Check (Net), "junctions");
      J (7).Demand := -0.01;
      Match
        (M.Check (Net),
         "fixed",
         "must hold at least one node, each with a finite head");
      Net.Fixed := F'Access;
      F (0).Head := Nan;
      Match (M.Check (Net), "fixed");
      F (0).Head := 50.0;
      Net.Pipes := EP'Access;
      Match
        (M.Check (Net),
         "pipes",
         "must hold at least one pipe; nodes in range and different; "
         & "length, diameter, roughness > 0; minor_loss >= 0");
      Net.Pipes := P'Access;
      for Bad of
        Pipe_Array'
          [(0, 0, 100.0, 0.2, 120.0, 0.0, False),
           (0, 3, 100.0, 0.2, 120.0, 0.0, False),
           (3, 0, 100.0, 0.2, 120.0, 0.0, False),
           (1, 0, 0.0, 0.2, 120.0, 0.0, False),
           (1, 0, 100.0, -1.0, 120.0, 0.0, False),
           (1, 0, 100.0, 0.2, Inf, 0.0, False),
           (1, 0, 100.0, 0.2, 120.0, -1.0, False),
           (1, 0, Nan, 0.2, 120.0, 0.0, False),
           (1, 0, 100.0, Inf, 120.0, 0.0, False),
           (1, 0, 100.0, 0.2, 120.0, Nan, False)]
      loop
         P (0) := Bad;
         Match (M.Check (Net), "pipes");
      end loop;
      P (0) := (1, 0, 100.0, 0.2, 120.0, 0.0, False);
      Match (M.Check (Net));
   end Network_Checks;
   procedure Slice_Checks;
   procedure Slice_Checks is
   begin
      Assert
        (M.Work_Len (1, 1) = 4
         and M.Work_Len (2, 3) = 12
         and M.Work_Len (0, 0) = 0,
         "scratch size");
      Match
        (M.Check_Slices (Net, W (3 .. 5), H, Q),
         "work",
         "must hold at least work_len values");
      Match
        (M.Check_Slices (Net, W, W (1 .. 0), Q),
         "heads",
         "must hold one value per junction");
      Match (M.Check_Slices (Net, W, W (3 .. 4), Q), "heads");
      Match
        (M.Check_Slices (Net, W, H, W (1 .. 0)),
         "flows",
         "must hold one value per pipe");
      Match (M.Check_Slices (Net, W, H, W (3 .. 4)), "flows");
      Match (M.Check_Slices (Net, W, H, Q));
      Net.Junctions := EJ'Access;
      Match (M.Check (Net));
      Match (M.Check_Slices (Net, W, W (1 .. 0), Q));
      Net.Fixed := EF'Access;
      Net.Pipes := EP'Access;
      Assert (M.Nodes (Net) = 0, "empty node count");
      Match (M.Check_Slices (Net, W (1 .. 0), W (1 .. 0), W (1 .. 0)));
   end Slice_Checks;
   procedure Tank_Options;
   procedure Tank_Options is
      Good : constant Tank := (30.0, 2.0, 0.5, 5.0, 10.0);
      T    : Tank;
      O    : Options := M.Standard;
   begin
      Match (M.Check (Good));
      T := (Nan, -2.0, -1.0, -3.0, 0.0);
      Match (M.Check (T), "elevation", "must be finite");
      T.Elevation := 0.0;
      Match (M.Check (T), "min_level", "must be finite and not less than 0");
      T.Min_Level := 0.0;
      Match (M.Check (T), "init_level", "must not be less than min_level");
      T.Init_Level := 0.0;
      Match (M.Check (T), "max_level", "must not be less than init_level");
      T.Max_Level := 0.0;
      Match (M.Check (T), "diameter", "must be finite and greater than 0");
      T.Diameter := 1.0;
      Match (M.Check (T));
      Match (M.Check (Tank'(30.0, 0.1, 0.5, 5.0, 10.0)), "init_level");
      Match (M.Check (Tank'(30.0, 2.0, 0.5, 1.0, 10.0)), "max_level");
      Match (M.Check (Tank'(30.0, 2.0, -1.0, 5.0, 10.0)), "min_level");
      Match (M.Check (Tank'(30.0, 2.0, 0.5, 5.0, 0.0)), "diameter");
      Match (M.Check (Tank'(Nan, 2.0, 0.5, 5.0, 10.0)), "elevation");
      Match (M.Check (Tank'(30.0, 2.0, Inf, 5.0, 10.0)), "min_level");
      Match (M.Check (Tank'(30.0, Nan, 0.5, 5.0, 10.0)), "init_level");
      Match (M.Check (Tank'(30.0, 2.0, 0.5, Nan, 10.0)), "max_level");
      Match (M.Check (Tank'(30.0, 2.0, 0.5, 5.0, Inf)), "diameter");
      Assert
        (O.Max_Iterations = 100 and O.Tolerance = Sqrt (Epsilon),
         "standard options");
      Match (M.Check (O));
      O.Max_Iterations := 0;
      Match
        (M.Check (O),
         "options",
         "tolerance must be finite and > 0, max_iterations >= 1");
      for V of Real_Array'[0.0, -1.0, Nan, Inf] loop
         Match (M.Check (Options'(V, 1)), "options");
      end loop;
      Assert (abs (M.Area (2.0) - Pi) <= Epsilon * Pi, "circle area");
   end Tank_Options;
   procedure Run is
      Path  : constant String :=
        (if Real'Machine_Mantissa = 24
         then "values_f32.tsv"
         else "values.tsv");
      Table : constant Fixture_Table := Read ("tests/fixtures/" & Path);
      Count : Natural := 0;
   begin
      Network_Checks;
      Slice_Checks;
      Tank_Options;
      --  No direct model rows exist. Tank area rows exercise Tank::check.
      --  Validation has no numeric tolerance; compare kind and field exactly.
      for Row of Table loop
         if Row.Data (1) = "tank_area" then
            declare
               A        : constant Fields.Vector := Split (Row.Data (2), ',');
               function V (I : Positive) return Real
               is (if Number (A (I), Row.Line).Kind = Not_A_Number
                   then Nan
                   else Real (Number (A (I), Row.Line).Value));
               Got      : constant Support.Model.Error_Status :=
                 M.Check (Tank'(V (1), V (2), V (3), V (4), V (5)));
               Raw      : constant String := Row.Data (3);
               Expected : constant String (1 .. Raw'Length) := Raw;
            begin
               if Expected'Length > 13
                 and then Expected (1 .. 13) = "InvalidInput:"
               then
                  Match (Got, Expected (14 .. Expected'Last));
               else
                  Match (Got);
               end if;
               Count := Count + 1;
            end;
         end if;
      end loop;
      Assert (Count = 8, "all tank validation fixture rows replayed");
   end Run;
end Model_Checks;
