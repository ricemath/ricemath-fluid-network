with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network.Model;
with Ricemath_Fluid_Network.Tank_Ops;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Eps
  with SPARK_Mode => Off
is
   --  Float checks must accept nonfinite values for validation.
   pragma Validity_Checks (Off);
   use type Errors.Status_Kind;
   package C is new Ricemath_Fluid_Network.Checks;
   package Geometry is new Ricemath_Fluid_Network.Model;
   package Tnk is new Ricemath_Fluid_Network.Tank_Ops;
   use Ricemath_Fluid_Network_Texts;

   Tanks_Name       : aliased constant String := "tanks";
   Pattern_Name     : aliased constant String := "pattern";
   Hydraulic_Name   : aliased constant String := "hydraulic_step";
   Pattern_Step_Nm  : aliased constant String := "pattern_step";
   Steps_Name       : aliased constant String := "steps";
   Levels_Name      : aliased constant String := "levels";
   Tanks_Reason     : aliased constant String :=
     "each tank must pass Tank::check";
   Network_Junction : aliased constant String :=
     "elevation and demand must be finite";
   Network_Fixed    : aliased constant String :=
     "needs a node, each with a finite head";
   Network_Pipes    : aliased constant String :=
     "needs a pipe, each with valid fields";
   Pattern_Reason   : aliased constant String :=
     "needs values, finite and not below 0";
   Steps_Reason     : aliased constant String := "must be at least 1";
   Length_Reason    : aliased constant String := "wrong length";
   Curves_Name      : aliased constant String := "curves";
   Curves_Reason    : aliased constant String :=
     "needs one per tank, empty or valid over its level limits";

   function Bad
     (Name, Reason : not null Errors.Text_Access) return Error_Status
   is (Errors.Invalid_Input, Reason, Name);

   Ok : constant Error_Status := (Kind => Errors.Success);

   function Overflow return Error_Status
   is (Errors.No_Value, Overflow_Reason'Access);

   --  The error of a failed scalar result, unchanged.
   function Lift (Item : Scalar_Result) return Error_Status
   is (case Item.Kind is
         when Errors.Success       => Ok,
         when Errors.Invalid_Input => Item.Error,
         when Errors.No_Value      => Item.Error,
         when others               => Overflow);

   function Check_Network (Model : Eps_Model) return Error_Status;
   function Check_Model
     (Model : Eps_Model; Opts : Options) return Error_Status;
   function Check_Lengths
     (Model : Eps_Model; Buffers : Eps_Buffers; Results : Eps_Results)
      return Error_Status;
   function Inflow_Of
     (Model : Eps_Model; Flows : Real_Array; Node : Natural) return Real;
   function Prepare
     (Model   : Eps_Model;
      Buffers : Eps_Buffers;
      Levels  : Real_Array;
      Counter : Real) return Error_Status;
   function Advance
     (Model     : Eps_Model;
      Flows     : Real_Array;
      End_Flows : Real_Array;
      Mean      : Boolean;
      Points    : Curve_Points;
      Counts    : Count_Array;
      Levels    : in out Real_Array;
      From      : Natural) return Error_Status;
   function Check_Curves
     (Model : Eps_Model; Points : Curve_Points; Counts : Count_Array)
      return Error_Status;
   function Run_Core
     (Model   : Eps_Model;
      Points  : Curve_Points;
      Counts  : Count_Array;
      Curved  : Boolean;
      Trap    : Boolean;
      Opts    : Options;
      Buffers : Eps_Buffers;
      Results : Eps_Results) return Error_Status;

   --  The rules of the network check for step 0, applied before the
   --  buffer that joins reservoirs and tanks is filled.
   function Check_Network (Model : Eps_Model) return Error_Status is
      Fixed : constant Natural := Model.Reservoirs'Length + Model.Tanks'Length;
      Nodes : constant Natural := Model.Junctions'Length + Fixed;
   begin
      for J of Model.Junctions.all loop
         if not Is_Finite (J.Elevation) or else not Is_Finite (J.Demand) then
            return Bad (Junctions_Name'Access, Network_Junction'Access);
         end if;
      end loop;
      if Fixed = 0 then
         return Bad (Fixed_Name'Access, Network_Fixed'Access);
      end if;
      for R of Model.Reservoirs.all loop
         if not Is_Finite (R.Head) then
            return Bad (Fixed_Name'Access, Network_Fixed'Access);
         end if;
      end loop;
      for T of Model.Tanks.all loop
         if not Is_Finite (T.Elevation + T.Init_Level) then
            return Bad (Fixed_Name'Access, Network_Fixed'Access);
         end if;
      end loop;
      if Model.Pipes'Length = 0 then
         return Bad (Pipes_Name'Access, Network_Pipes'Access);
      end if;
      for P of Model.Pipes.all loop
         if P.Start >= Nodes
           or else P.End_Node >= Nodes
           or else P.Start = P.End_Node
           or else not C.Positive (P.Length)
           or else not C.Positive (P.Diameter)
           or else not C.Positive (P.Roughness)
           or else not C.Non_Negative (P.Minor_Loss)
         then
            return Bad (Pipes_Name'Access, Network_Pipes'Access);
         end if;
      end loop;
      return Ok;
   end Check_Network;

   --  The input rules of the model and the options, in the documented order.
   function Check_Model (Model : Eps_Model; Opts : Options) return Error_Status
   is
      Status : Error_Status;
   begin
      for T of Model.Tanks.all loop
         if Geometry.Check (T).Kind /= Errors.Success then
            return Bad (Tanks_Name'Access, Tanks_Reason'Access);
         end if;
      end loop;
      Status := Check_Network (Model);
      if Status.Kind /= Errors.Success then
         return Status;
      end if;
      if Model.Pattern'Length = 0 then
         return Bad (Pattern_Name'Access, Pattern_Reason'Access);
      end if;
      for F of Model.Pattern.all loop
         if not C.Non_Negative (F) then
            return Bad (Pattern_Name'Access, Pattern_Reason'Access);
         end if;
      end loop;
      if not C.Positive (Model.Hydraulic_Step) then
         return Bad (Hydraulic_Name'Access, Positive_Reason'Access);
      elsif not C.Positive (Model.Pattern_Step) then
         return Bad (Pattern_Step_Nm'Access, Positive_Reason'Access);
      elsif Model.Steps = 0 then
         return Bad (Steps_Name'Access, Steps_Reason'Access);
      end if;
      return Geometry.Check (Opts);
   end Check_Model;

   --  The buffer and result lengths, by field name. Products use a wide
   --  type so they cannot overflow.
   function Check_Lengths
     (Model : Eps_Model; Buffers : Eps_Buffers; Results : Eps_Results)
      return Error_Status
   is
      subtype Wide is Long_Long_Integer;
      Nj    : constant Wide := Wide (Model.Junctions'Length);
      Nt    : constant Wide := Wide (Model.Tanks'Length);
      Np    : constant Wide := Wide (Model.Pipes'Length);
      Steps : constant Wide := Wide (Model.Steps);
   begin
      if Wide (Buffers.Work'Length) < Nj * (Nj + 1) + 2 * Np then
         return Bad (Work_Name'Access, Length_Reason'Access);
      elsif Wide (Buffers.Junctions'Length) /= Nj then
         return Bad (Junctions_Name'Access, Length_Reason'Access);
      elsif Wide (Buffers.Fixed'Length) /= Wide (Model.Reservoirs'Length) + Nt
      then
         return Bad (Fixed_Name'Access, Length_Reason'Access);
      elsif Wide (Results.Heads'Length) /= Steps * Nj then
         return Bad (Heads_Name'Access, Length_Reason'Access);
      elsif Wide (Results.Flows'Length) /= Steps * Np then
         return Bad (Flows_Name'Access, Length_Reason'Access);
      elsif Wide (Results.Levels'Length) /= (Steps + 1) * Nt then
         return Bad (Levels_Name'Access, Length_Reason'Access);
      end if;
      return Ok;
   end Check_Lengths;

   --  Net flow into a node, summed over the pipes in order.
   function Inflow_Of
     (Model : Eps_Model; Flows : Real_Array; Node : Natural) return Real
   is
      Sum : Real := Zero;
      Q   : Real;
      Pos : Natural := Flows'First;
   begin
      for P of Model.Pipes.all loop
         Q := Flows (Pos);
         if P.End_Node = Node then
            Sum := Sum + Q;
         end if;
         if P.Start = Node then
            Sum := Sum - Q;
         end if;
         Pos := Pos + 1;
      end loop;
      return Sum;
   end Inflow_Of;

   --  Fills the junctions with the scaled demands and the fixed heads with
   --  the reservoir heads and the tank heads (elevation + level).
   function Prepare
     (Model   : Eps_Model;
      Buffers : Eps_Buffers;
      Levels  : Real_Array;
      Counter : Real) return Error_Status
   is
      Time   : constant Real := Model.Hydraulic_Step * Counter;
      Nr     : constant Natural := Model.Reservoirs'Length;
      Factor : Scalar_Result;
      Out_J  : Natural := Buffers.Junctions'First;
      Out_F  : Natural := Buffers.Fixed'First;
   begin
      if not Is_Finite (Time) then
         return Overflow;
      end if;
      Factor :=
        Tnk.Pattern_Factor (Model.Pattern.all, Model.Pattern_Step, Time);
      if Factor.Kind /= Errors.Success then
         return Lift (Factor);
      end if;
      for Base of Model.Junctions.all loop
         if not Is_Finite (Base.Demand * Factor.Value) then
            return Overflow;
         end if;
         Buffers.Junctions (Out_J) :=
           (Elevation => Base.Elevation, Demand => Base.Demand * Factor.Value);
         Out_J := Out_J + 1;
      end loop;
      for R of Model.Reservoirs.all loop
         Buffers.Fixed (Out_F) := (Head => R.Head);
         Out_F := Out_F + 1;
      end loop;
      for I in 0 .. Model.Tanks'Length - 1 loop
         declare
            Head : constant Real :=
              Model.Tanks (Model.Tanks'First + I).Elevation
              + Levels (Levels'First + I);
         begin
            if not Is_Finite (Head) then
               return Overflow;
            end if;
            Buffers.Fixed (Buffers.Fixed'First + Nr + I) := (Head => Head);
         end;
      end loop;
      return Ok;
   end Prepare;

   --  Moves each tank level one step. Levels holds the row of this step
   --  and then the row of the next step, starting at From. A tank with
   --  points moves along its volume curve, within its level limits. Mean
   --  uses the mean of the inflows of Flows and End_Flows.
   function Advance
     (Model     : Eps_Model;
      Flows     : Real_Array;
      End_Flows : Real_Array;
      Mean      : Boolean;
      Points    : Curve_Points;
      Counts    : Count_Array;
      Levels    : in out Real_Array;
      From      : Natural) return Error_Status
   is
      Nt    : constant Natural := Model.Tanks'Length;
      First : constant Natural :=
        Model.Junctions'Length + Model.Reservoirs'Length;
      Start : Natural := Points'First;
   begin
      for I in 0 .. Nt - 1 loop
         declare
            Item   : constant Tank := Model.Tanks (Model.Tanks'First + I);
            Count  : constant Natural :=
              (if Counts'Length > I then Counts (Counts'First + I) else 0);
            Inflow : Real := Inflow_Of (Model, Flows, First + I);
            Next   : Scalar_Result;
         begin
            if Mean and then Is_Finite (Inflow) then
               declare
                  Last : constant Real :=
                    Inflow_Of (Model, End_Flows, First + I);
               begin
                  Inflow :=
                    (if Is_Finite (Last)
                     then 0.5 * Inflow + 0.5 * Last
                     else Last);
               end;
            end if;
            if not Is_Finite (Inflow) then
               return Overflow;
            end if;
            if Count = 0 then
               Next :=
                 Tnk.Tank_Step
                   (Item, Levels (From + I), Inflow, Model.Hydraulic_Step);
            else
               Next :=
                 Tnk.Curve_Tank_Step
                   (Tnk.Curve (Points (Start .. Start + Count - 1)),
                    Levels (From + I),
                    Inflow,
                    Model.Hydraulic_Step);
               if Next.Kind = Errors.Success then
                  Next.Value :=
                    Real'Max
                      (Item.Min_Level, Real'Min (Item.Max_Level, Next.Value));
               end if;
               Start := Start + Count;
            end if;
            if Next.Kind /= Errors.Success then
               return Lift (Next);
            end if;
            Levels (From + Nt + I) := Next.Value;
         end;
      end loop;
      return Ok;
   end Advance;

   --  One curve for each tank, empty or valid at both level limits.
   function Check_Curves
     (Model : Eps_Model; Points : Curve_Points; Counts : Count_Array)
      return Error_Status
   is
      Start : Natural := Points'First;
      Total : Long_Long_Integer := 0;
   begin
      if Counts'Length /= Model.Tanks'Length then
         return Bad (Curves_Name'Access, Curves_Reason'Access);
      end if;
      for Count of Counts loop
         Total := Total + Long_Long_Integer (Count);
      end loop;
      if Total /= Long_Long_Integer (Points'Length) then
         return Bad (Curves_Name'Access, Curves_Reason'Access);
      end if;
      for I in 0 .. Counts'Length - 1 loop
         declare
            Count : constant Natural := Counts (Counts'First + I);
            Item  : constant Tank := Model.Tanks (Model.Tanks'First + I);
         begin
            if Count > 0 then
               declare
                  Table : constant Tnk.Curve :=
                    Tnk.Curve (Points (Start .. Start + Count - 1));
               begin
                  if Tnk.Curve_Tank_Volume (Table, Item.Min_Level).Kind
                    /= Errors.Success
                    or else Tnk.Curve_Tank_Volume (Table, Item.Max_Level).Kind
                            /= Errors.Success
                  then
                     return Bad (Curves_Name'Access, Curves_Reason'Access);
                  end if;
               end;
               Start := Start + Count;
            end if;
         end;
      end loop;
      return Ok;
   end Check_Curves;

   function Run_Core
     (Model   : Eps_Model;
      Points  : Curve_Points;
      Counts  : Count_Array;
      Curved  : Boolean;
      Trap    : Boolean;
      Opts    : Options;
      Buffers : Eps_Buffers;
      Results : Eps_Results) return Error_Status
   is
      Status  : Error_Status := Ok;
      Nj      : constant Natural := Model.Junctions'Length;
      Nt      : constant Natural := Model.Tanks'Length;
      Np      : constant Natural := Model.Pipes'Length;
      Split   : constant Natural := Nj * (Nj + 1) + 2 * Np;
      Counter : Real := Zero;
   begin
      if Curved then
         Status := Check_Curves (Model, Points, Counts);
      end if;
      if Status.Kind /= Errors.Success then
         return Status;
      end if;
      Status := Check_Model (Model, Opts);
      if Status.Kind /= Errors.Success then
         return Status;
      end if;
      Status := Check_Lengths (Model, Buffers, Results);
      if Status.Kind /= Errors.Success then
         return Status;
      end if;
      if Trap and then Buffers.Work'Length < Split + Nj + Np then
         return Bad (Work_Name'Access, Length_Reason'Access);
      end if;
      for I in 0 .. Nt - 1 loop
         Results.Levels (Results.Levels'First + I) :=
           Model.Tanks (Model.Tanks'First + I).Init_Level;
      end loop;
      for S in 0 .. Model.Steps - 1 loop
         declare
            Row  : constant Natural := Results.Levels'First + S * Nt;
            Hs   : constant Natural := Results.Heads'First + S * Nj;
            Fs   : constant Natural := Results.Flows'First + S * Np;
            Wf   : constant Natural := Buffers.Work'First;
            Main : constant Natural :=
              (if Trap then Split else Buffers.Work'Length);
            Net  : constant Network :=
              (Junctions => Buffers.Junctions,
               Fixed     => Buffers.Fixed,
               Pipes     => Model.Pipes);
         begin
            Status :=
              Prepare
                (Model,
                 Buffers,
                 Results.Levels (Row .. Row + Nt - 1),
                 Counter);
            if Status.Kind = Errors.Success then
               Status :=
                 Solve
                   (Net,
                    Model.Loss_Law,
                    Opts,
                    Buffers.Work (Wf .. Wf + Main - 1),
                    Results.Heads (Hs .. Hs + Nj - 1),
                    Results.Flows (Fs .. Fs + Np - 1));
            end if;
            if Status.Kind = Errors.Success and then Trap then
               --  The next row holds the predicted levels until the last
               --  Advance of the step overwrites it.
               Status :=
                 Advance
                   (Model,
                    Results.Flows (Fs .. Fs + Np - 1),
                    Results.Flows (Fs .. Fs + Np - 1),
                    False,
                    Points,
                    Counts,
                    Results.Levels.all,
                    Row);
               if Status.Kind = Errors.Success then
                  Status :=
                    Prepare
                      (Model,
                       Buffers,
                       Results.Levels (Row + Nt .. Row + 2 * Nt - 1),
                       Counter);
               end if;
               if Status.Kind = Errors.Success then
                  Status :=
                    Solve
                      (Net,
                       Model.Loss_Law,
                       Opts,
                       Buffers.Work (Wf .. Wf + Main - 1),
                       Buffers.Work (Wf + Split .. Wf + Split + Nj - 1),
                       Buffers.Work
                         (Wf + Split + Nj .. Wf + Split + Nj + Np - 1));
               end if;
            end if;
            if Status.Kind = Errors.Success then
               Status :=
                 Advance
                   (Model,
                    Results.Flows (Fs .. Fs + Np - 1),
                    (if Trap
                     then
                       Buffers.Work
                         (Wf + Split + Nj .. Wf + Split + Nj + Np - 1)
                     else Results.Flows (Fs .. Fs + Np - 1)),
                    Trap,
                    Points,
                    Counts,
                    Results.Levels.all,
                    Row);
            end if;
            if Status.Kind /= Errors.Success then
               return Status;
            end if;
         end;
         Counter := Counter + One;
      end loop;
      return Ok;
   end Run_Core;

   function Run
     (Model   : Eps_Model;
      Opts    : Options;
      Buffers : Eps_Buffers;
      Results : Eps_Results) return Error_Status
   is (Run_Core
         (Model,
          Curve_Points'(1 .. 0 => [0.0, 0.0]),
          Count_Array'(1 .. 0 => 0),
          False,
          False,
          Opts,
          Buffers,
          Results));

   function Run_Curve_Euler
     (Model   : Eps_Model;
      Points  : Curve_Points;
      Counts  : Count_Array;
      Opts    : Options;
      Buffers : Eps_Buffers;
      Results : Eps_Results) return Error_Status
   is (Run_Core (Model, Points, Counts, True, False, Opts, Buffers, Results));

   function Run_Curve_Trap
     (Model   : Eps_Model;
      Points  : Curve_Points;
      Counts  : Count_Array;
      Opts    : Options;
      Buffers : Eps_Buffers;
      Results : Eps_Results) return Error_Status
   is (Run_Core (Model, Points, Counts, True, True, Opts, Buffers, Results));
end Ricemath_Fluid_Network.Eps;
