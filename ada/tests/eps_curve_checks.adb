with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Fluid_Network;
with Ricemath_Fluid_Network.Eps;
with Ricemath_Fluid_Network.Headloss;
with Ricemath_Fluid_Network.Model;

package body Eps_Curve_Checks
  with SPARK_Mode => Off
is
   pragma Validity_Checks (Off);
   package Model is new Ricemath_Fluid_Network (Real);
   use Model;
   use Model.Errors;
   subtype Error_Status is Model.Error_Status;
   package Geo is new Model.Model;
   use AUnit.Assertions;
   package Loss is new Model.Headloss;

   --  The network of the reference rows: a reservoir, a pipe, a junction
   --  without demand, a pipe and a tank in a line. The flow q of both
   --  pipes makes the drop of head 2 h (q); it is found by bisection of
   --  the Hazen-Williams loss, so the test does not use a network solver.
   function Series
     (Net      : Network;
      Loss_Law : Law;
      Item     : Options;
      Work     : in out Real_Array;
      Heads    : in out Real_Array;
      Flows    : in out Real_Array) return Error_Status;
   function Series
     (Net      : Network;
      Loss_Law : Law;
      Item     : Options;
      Work     : in out Real_Array;
      Heads    : in out Real_Array;
      Flows    : in out Real_Array) return Error_Status
   is
      pragma Unreferenced (Loss_Law, Item, Work);
      Drop : constant Real :=
        Net.Fixed (Net.Fixed'First).Head
        - Net.Fixed (Net.Fixed'First + 1).Head;
      P    : constant Pipe := Net.Pipes (Net.Pipes'First);
      Low  : Real := -10.0;
      High : Real := 10.0;
      Mid  : Real;
   begin
      for Round in 1 .. 200 loop
         Mid := 0.5 * (Low + High);
         if 2.0
           * Loss.Hazen_Williams_Loss (Mid, P.Length, P.Diameter, P.Roughness)
               .Value (0)
           < Drop
         then
            Low := Mid;
         else
            High := Mid;
         end if;
      end loop;
      Heads (Heads'First) :=
        Net.Fixed (Net.Fixed'First).Head
        - Loss.Hazen_Williams_Loss (Mid, P.Length, P.Diameter, P.Roughness)
            .Value (0);
      Flows (Flows'First) := Mid;
      Flows (Flows'First + 1) := Mid;
      return (Kind => Success);
   end Series;

   package Runner is new Model.Eps (Series);

   Curve  : constant Runner.Curve_Points (0 .. 3) :=
     [[0.0, 0.0], [2.0, 10.0], [3.0, 30.0], [6.0, 45.0]];
   Short  : constant Runner.Curve_Points (0 .. 1) := [[0.0, 0.0], [5.0, 9.0]];
   Counts : constant Runner.Count_Array (0 .. 0) := [0 => 4];

   --  The arrays sit on the heap: their access values carry the level of
   --  the instance, as the access components of the model need.
   type Junction_Ptr is access Junction_Array;
   type Fixed_Ptr is access Fixed_Head_Array;
   type Tank_Ptr is access Tank_Array;
   type Pipe_Ptr is access Pipe_Array;
   type Real_Ptr is access Real_Array;
   Junctions : constant Junction_Ptr := new Junction_Array (0 .. 0);
   Res       : constant Fixed_Ptr := new Fixed_Head_Array (0 .. 0);
   Tanks     : constant Tank_Ptr := new Tank_Array (0 .. 0);
   Pipes     : constant Pipe_Ptr := new Pipe_Array (0 .. 1);
   Pattern   : constant Real_Ptr := new Real_Array (0 .. 0);
   Work      : constant Real_Ptr := new Real_Array (0 .. 31);
   Step_Jn   : constant Junction_Ptr := new Junction_Array (0 .. 0);
   Fixed     : constant Fixed_Ptr := new Fixed_Head_Array (0 .. 1);
   Heads     : constant Real_Ptr := new Real_Array (0 .. 0);
   Flows     : constant Real_Ptr := new Real_Array (0 .. 1);
   Levels    : constant Real_Ptr := new Real_Array (0 .. 1);

   --  One step of the network of the reference rows; Trap selects the
   --  level step. The final level goes to Level.
   function One_Step
     (Start, Dt : Real;
      Points    : Runner.Curve_Points;
      Trap      : Boolean;
      Level     : out Real) return Error_Status;
   function One_Step
     (Start, Dt : Real;
      Points    : Runner.Curve_Points;
      Trap      : Boolean;
      Level     : out Real) return Error_Status
   is
      Net      : constant Eps_Model :=
        (Junctions      => Junctions,
         Reservoirs     => Res,
         Tanks          => Tanks,
         Pipes          => Pipes,
         Loss_Law       => (Kind => Hazen_Williams),
         Pattern        => Pattern,
         Pattern_Step   => Dt,
         Hydraulic_Step => Dt,
         Steps          => 1);
      Bufs     : constant Eps_Buffers :=
        (Work, Step_Jn, Fixed);
      Out_Rows : constant Eps_Results :=
        (Heads, Flows, Levels);
      Status   : Error_Status;
   begin
      Junctions.all := [others => (0.0, 0.0)];
      Res.all := [others => (Head => 60.0)];
      Tanks.all := [others => (40.0, Start, 0.0, 6.0, 3.0)];
      Pipes.all :=
        [(1, 0, 400.0, 0.3, 120.0, 0.0, True),
         (0, 2, 400.0, 0.3, 120.0, 0.0, True)];
      Pattern.all := [others => 1.0];
      Work.all := [others => 0.0];
      Step_Jn.all := [others => (0.0, 0.0)];
      Fixed.all := [others => (Head => 0.0)];
      Heads.all := [others => 0.0];
      Flows.all := [others => 0.0];
      Levels.all := [others => 0.0];
      if Trap then
         Status :=
           Runner.Run_Curve_Trap
             (Net, Points, Counts, Geo.Standard, Bufs, Out_Rows);
      else
         Status :=
           Runner.Run_Curve_Euler
             (Net, Points, Counts, Geo.Standard, Bufs, Out_Rows);
      end if;
      Level := Levels (1);
      return Status;
   end One_Step;

   function Field (Line : String; Index : Positive) return Long_Float;
   function Field (Line : String; Index : Positive) return Long_Float is
      First : Positive := Line'First;
      Last  : Natural;
   begin
      for Skip in 2 .. Index loop
         First := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, First) + 1;
      end loop;
      Last := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, First) - 1;
      if Last < First then
         Last := Line'Last;
      end if;
      return Long_Float'Value (Line (First .. Last));
   end Field;

   procedure Run is
      --  The rows are those of the Rust test; its tolerance is 1e-8.
      Tolerance : constant Real :=
        (if Real'Digits >= 15 then 1.0E-8 else 1.0E-3);
      File      : Ada.Text_IO.File_Type;
      Rows      : Natural := 0;
      Header    : Boolean := True;
      Level     : Real;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/eps_curve.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if Header then
                  Header := False;
               else
                  --  Given a start level and a step, when the Euler and the
                  --  trapezoidal run go one step, then the final level
                  --  equals the mpmath value.
                  for Trap in Boolean loop
                     Assert
                       (One_Step
                          (Real (Field (Line, 1)),
                           Real (Field (Line, 2)),
                           Curve,
                           Trap,
                           Level)
                          .Kind
                        = Success,
                        "run succeeds");
                     Assert
                       (abs (Level
                             - Real (Field (Line, (if Trap then 4 else 3))))
                        <= Tolerance * abs Level,
                        "level equals the reference");
                  end loop;
                  Rows := Rows + 1;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows = 4, "four reference rows");
      --  Given a curve that does not reach the level limits, when run,
      --  then Invalid_Input curves comes back for both functions.
      for Trap in Boolean loop
         declare
            Status : constant Error_Status :=
              One_Step (2.0, 10.0, Short, Trap, Level);
         begin
            Assert (Status.Kind = Invalid_Input, "short curve kind");
            Assert (Status.Name.all = "curves", "short curve name");
         end;
      end loop;
   end Run;
end Eps_Curve_Checks;
