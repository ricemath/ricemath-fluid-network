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
   procedure Match (Got : Support.Model.Error_Status; Name : String := "");
   procedure Match (Got : Support.Model.Error_Status; Name : String := "") is
   begin
      Assert
        ((if Name = ""
          then Got.Kind = Success
          else Got.Kind = Invalid_Input and then Got.Name.all = Name),
         "model error: " & Name);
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
      Match (M.Check (Net), "junctions");
      J (7) := (-10.0, Inf);
      Match (M.Check (Net), "junctions");
      J (7).Demand := -0.01;
      Match (M.Check (Net), "fixed");
      Net.Fixed := F'Access;
      F (0).Head := Nan;
      Match (M.Check (Net), "fixed");
      F (0).Head := 50.0;
      Net.Pipes := EP'Access;
      Match (M.Check (Net), "pipes");
      Net.Pipes := P'Access;
      for I in 0 .. 10 loop
         P (0) := (1, 0, 100.0, 0.2, 120.0, 0.0, False);
         case I is
            when 0      =>
               P (0).Start := 0;

            when 1      =>
               P (0).End_Node := 3;

            when 2      =>
               P (0).Start := 3;

            when 3      =>
               P (0).Length := 0.0;

            when 4      =>
               P (0).Diameter := -1.0;

            when 5      =>
               P (0).Roughness := Inf;

            when 6      =>
               P (0).Minor_Loss := -1.0;

            when 7      =>
               P (0).Length := Nan;

            when 8      =>
               P (0).Diameter := Inf;

            when 9      =>
               P (0).Minor_Loss := Nan;

            when others =>
               P (0).Start := Natural'Last;
         end case;
         Match (M.Check (Net), "pipes");
      end loop;
      P (0) := (1, 0, 100.0, 0.2, 120.0, 0.0, False);
      Match (M.Check (Net));
      Assert
        (M.Work_Len (1, 1) = 4
         and M.Work_Len (2, 3) = 12
         and M.Work_Len (0, 0) = 0,
         "scratch size");
      Match (M.Check_Slices (Net, W (3 .. 5), H, Q), "work");
      Match (M.Check_Slices (Net, W, W (1 .. 0), Q), "heads");
      Match (M.Check_Slices (Net, W, W (3 .. 4), Q), "heads");
      Match (M.Check_Slices (Net, W, H, W (1 .. 0)), "flows");
      Match (M.Check_Slices (Net, W, H, W (3 .. 4)), "flows");
      Match (M.Check_Slices (Net, W, H, Q));
      Net.Junctions := EJ'Access;
      Match (M.Check (Net));
      Match (M.Check_Slices (Net, W, W (1 .. 0), Q));
      Net.Fixed := EF'Access;
      Net.Pipes := EP'Access;
      Assert (M.Nodes (Net) = 0, "empty node count");
      Match (M.Check_Slices (Net, W (1 .. 0), W (1 .. 0), W (1 .. 0)));
   end Network_Checks;
   procedure Tank_Options;
   procedure Tank_Options is
      Good : constant Tank := (30.0, 2.0, 0.5, 5.0, 10.0);
      T    : Tank;
      O    : Options := M.Standard;
   begin
      Match (M.Check (Good));
      T := (Nan, -2.0, -1.0, -3.0, 0.0);
      Match (M.Check (T), "elevation");
      T.Elevation := 0.0;
      Match (M.Check (T), "min_level");
      T.Min_Level := 0.0;
      Match (M.Check (T), "init_level");
      T.Init_Level := 0.0;
      Match (M.Check (T), "max_level");
      T.Max_Level := 0.0;
      Match (M.Check (T), "diameter");
      T.Diameter := 1.0;
      Match (M.Check (T));
      for I in 0 .. 8 loop
         T := Good;
         case I is
            when 0      =>
               T.Init_Level := 0.1;

            when 1      =>
               T.Max_Level := 1.0;

            when 2      =>
               T.Min_Level := -1.0;

            when 3      =>
               T.Diameter := 0.0;

            when 4      =>
               T.Elevation := Nan;

            when 5      =>
               T.Min_Level := Inf;

            when 6      =>
               T.Init_Level := Nan;

            when 7      =>
               T.Max_Level := Nan;

            when others =>
               T.Diameter := Inf;
         end case;
         Match
           (M.Check (T),
            (case I is
               when 0 | 6  => "init_level",
               when 1 | 7  => "max_level",
               when 2 | 5  => "min_level",
               when 3 | 8  => "diameter",
               when others => "elevation"));
      end loop;
      Assert
        (O.Max_Iterations = 100 and O.Tolerance = Sqrt (Epsilon),
         "standard options");
      Match (M.Check (O));
      O.Max_Iterations := 0;
      Match (M.Check (O), "options");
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
               Expected : constant String := Row.Data (3);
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
      Assert (Count > 0, "tank validation fixture rows replayed");
   end Run;
end Model_Checks;
