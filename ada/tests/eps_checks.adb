with AUnit.Assertions;
with Ricemath_Fluid_Network;
with Ricemath_Fluid_Network.Eps;
with Ricemath_Fluid_Network.Model;

package body Eps_Checks
  with SPARK_Mode => Off
is
   --  Port of the Rust doc example and the input-rule order of eps_run.
   pragma Validity_Checks (Off);
   package Model is new Ricemath_Fluid_Network (Real);
   package Geo is new Model.Model;
   use Model;
   use Model.Errors;
   subtype Error_Status is Model.Error_Status;
   use AUnit.Assertions;

   --  Stub solver: the first pipe carries the demand of junction 0.
   function Stub
     (Net      : Network;
      Loss_Law : Law;
      Item     : Options;
      Work     : in out Real_Array;
      Heads    : in out Real_Array;
      Flows    : in out Real_Array) return Error_Status;
   function Stub
     (Net      : Network;
      Loss_Law : Law;
      Item     : Options;
      Work     : in out Real_Array;
      Heads    : in out Real_Array;
      Flows    : in out Real_Array) return Error_Status
   is
      pragma Unreferenced (Loss_Law, Item, Work);
   begin
      Heads (Heads'First) := 0.0;
      Flows (Flows'First) := Net.Junctions (Net.Junctions'First).Demand;
      return (Kind => Success);
   end Stub;

   package Runner is new Model.Eps (Stub);

   --  The arrays sit on the heap: their access values carry the level of
   --  the instance, as the access components of the model need.
   type Junction_Ptr is access Junction_Array;
   type Fixed_Ptr is access Fixed_Head_Array;
   type Tank_Ptr is access Tank_Array;
   type Pipe_Ptr is access Pipe_Array;
   type Real_Ptr is access Real_Array;
   Junctions : constant Junction_Ptr := new Junction_Array (0 .. 0);
   Tanks     : constant Tank_Ptr := new Tank_Array (0 .. 0);
   Pipes     : constant Pipe_Ptr := new Pipe_Array (0 .. 0);
   Pattern   : constant Real_Ptr := new Real_Array'[0 => 1.0];
   No_Res    : constant Fixed_Ptr := new Fixed_Head_Array (1 .. 0);
   Step_Jn   : constant Junction_Ptr := new Junction_Array (0 .. 0);
   Fixed     : constant Fixed_Ptr := new Fixed_Head_Array (0 .. 0);
   Work      : constant Real_Ptr := new Real_Array (0 .. 3);
   Heads     : constant Real_Ptr := new Real_Array (0 .. 0);
   Flows     : constant Real_Ptr := new Real_Array (0 .. 0);
   Levels    : constant Real_Ptr := new Real_Array (0 .. 1);

   function Twice (X : Real) return Real
   is (X + X);
   function Fresh return Eps_Model;
   function Fresh return Eps_Model is
   begin
      Junctions (0) := (Elevation => 0.0, Demand => 0.01 * Pi);
      Tanks (0) := (20.0, 3.0, 0.0, 4.0, 2.0);
      Pipes (0) := (1, 0, 100.0, 0.3, 120.0, 0.0, True);
      return
        (Junctions      => Junctions,
         Reservoirs     => No_Res,
         Tanks          => Tanks,
         Pipes          => Pipes,
         Loss_Law       => (Kind => Hazen_Williams),
         Pattern        => Pattern,
         Pattern_Step   => 10.0,
         Hydraulic_Step => 10.0,
         Steps          => 1);
   end Fresh;

   function Go (Item : Eps_Model) return Error_Status;
   function Go (Item : Eps_Model) return Error_Status is
   begin
      return
        Runner.Run
          (Item,
           Geo.Standard,
           (Work, Step_Jn, Fixed),
           (Heads, Flows, Levels));
   end Go;

   procedure Expect (Item : Error_Status; Name : String);
   procedure Expect (Item : Error_Status; Name : String) is
   begin
      Assert (Item.Kind = Invalid_Input, "kind for " & Name);
      Assert (Item.Name.all = Name, "name for " & Name);
   end Expect;

   procedure Run is
      M : Eps_Model := Fresh;
   begin
      --  Given a tank of area pi and a demand of 0.01 pi, when one 10 s
      --  step runs, then the level falls by 0.1 m.
      Assert (Go (M).Kind = Success, "run succeeds");
      Assert (abs (Levels (1) - 2.9) < 1.0E3 * Epsilon, "final level");
      Assert (Levels (0) = 3.0, "first level");
      Assert (Fixed (0).Head = 23.0, "tank head");
      --  Given a bad field, when run, then the first rule in order fails.
      M.Steps := 0;
      Expect (Go (M), "steps");
      M.Steps := 1;
      M.Pattern_Step := 0.0;
      Expect (Go (M), "pattern_step");
      M.Hydraulic_Step := 0.0;
      Expect (Go (M), "hydraulic_step");
      M := Fresh;
      Pattern (0) := -1.0;
      Expect (Go (M), "pattern");
      Pattern (0) := 1.0;
      Pipes (0).Start := 5;
      Expect (Go (M), "pipes");
      Pipes (0).Start := 1;
      Junctions (0).Demand := Twice (Real'Last);
      Expect (Go (M), "junctions");
      Junctions (0).Demand := 0.0;
      Tanks (0).Diameter := 0.0;
      Expect (Go (M), "tanks");
      M := Fresh;
      M.Steps := 2;
      Expect (Go (M), "heads");
   end Run;
end Eps_Checks;
