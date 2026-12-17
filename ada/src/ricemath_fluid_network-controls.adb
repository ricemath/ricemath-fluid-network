with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Controls
  with SPARK_Mode => Off
is
   --  Same rules as the Rust Controls; strict comparisons.
   package Check is new Ricemath_Fluid_Network.Checks;
   use Ricemath_Fluid_Network_Texts;
   use type Errors.Status_Kind;
   subtype Name_Access is not null Errors.Text_Access;
   Success : constant Error_Status := (Kind => Errors.Success);
   function Bad (Name, Reason : Name_Access) return Error_Status
   is (Errors.Invalid_Input, Reason, Name);
   function Bad_Flag (Name, Reason : Name_Access) return Flag_Result
   is (Kind  => Errors.Invalid_Input,
       Error => (Errors.Invalid_Input, Reason, Name));
   function Has_Node
     (Set : Controls_Set; Node : Natural; Pressure : Boolean) return Boolean
   is (Node < Set.Junctions'Length
       or else (not Pressure
                and then Node - Set.Junctions'Length < Set.Fixed'Length));
   --  Pressure head (junctions only) or total head of a node.
   function Node_Value
     (Set      : Controls_Set;
      Heads    : Real_Array;
      Node     : Natural;
      Pressure : Boolean) return Real;
   function Node_Value
     (Set      : Controls_Set;
      Heads    : Real_Array;
      Node     : Natural;
      Pressure : Boolean) return Real is
   begin
      if Node >= Set.Junctions'Length then
         return
           Set.Fixed (Set.Fixed'First + Node - Set.Junctions'Length).Head;
      elsif Pressure then
         return
           Heads (Heads'First + Node)
           - Set.Junctions (Set.Junctions'First + Node).Elevation;
      end if;
      return Heads (Heads'First + Node);
   end Node_Value;
   function Action_Status
     (Set : Controls_Set; Name : Name_Access; Item : Link_Action)
      return Error_Status
   is (if Item.Link >= Set.Links
       then Bad (Name, Link_Reason'Access)
       elsif Item.Kind = Set_Setting
         and then not Check.Non_Negative (Item.Value)
       then Bad (Name, Non_Negative_Reason'Access)
       else Success);
   function Condition_Status
     (Set    : Controls_Set;
      Name   : Name_Access;
      Simple : Boolean;
      Test   : Condition) return Error_Status;
   function Condition_Status
     (Set    : Controls_Set;
      Name   : Name_Access;
      Simple : Boolean;
      Test   : Condition) return Error_Status is
   begin
      if Test.Kind in Cond_Pressure | Cond_Head
        and then not Has_Node (Set, Test.Node, Test.Kind = Cond_Pressure)
      then
         return Bad (Name, Node_Reason'Access);
      elsif Test.Kind in Cond_Status | Cond_Setting
        and then Test.Link >= Set.Links
      then
         return Bad (Name, Link_Reason'Access);
      elsif Test.Kind = Cond_Status then
         return Success;
      elsif Test.Kind = Cond_Time and then Simple then
         return
           (if Check.Non_Negative (Test.Value)
            then Success
            else Bad (Name, Non_Negative_Reason'Access));
      end if;
      return
        (if Is_Finite (Test.Value)
         then Success
         else Bad (Name, Finite_Reason'Access));
   end Condition_Status;
   function Rule_Status (Set : Controls_Set; Item : Rule) return Error_Status;
   function Rule_Status (Set : Controls_Set; Item : Rule) return Error_Status
   is
      Found : Error_Status;
   begin
      if Item.Premises'Length = 0 then
         return Bad (Rules_Name'Access, Premise_Reason'Access);
      end if;
      for P of Item.Premises.all loop
         Found := Condition_Status (Set, Rules_Name'Access, False, P.Test);
         if Found.Kind /= Errors.Success then
            return Found;
         end if;
      end loop;
      for A of Item.Then_Actions.all loop
         Found := Action_Status (Set, Rules_Name'Access, A);
         if Found.Kind /= Errors.Success then
            return Found;
         end if;
      end loop;
      for A of Item.Else_Actions.all loop
         Found := Action_Status (Set, Rules_Name'Access, A);
         if Found.Kind /= Errors.Success then
            return Found;
         end if;
      end loop;
      return Success;
   end Rule_Status;
   function Problem (Set : Controls_Set) return Error_Status;
   function Problem (Set : Controls_Set) return Error_Status is
      Found : Error_Status;
   begin
      for S of Set.Simple.all loop
         Found := Action_Status (Set, Simple_Name'Access, S.Action);
         if Found.Kind = Errors.Success then
            Found :=
              Condition_Status (Set, Simple_Name'Access, True, S.Trigger);
         end if;
         if Found.Kind /= Errors.Success then
            return Found;
         end if;
      end loop;
      for R of Set.Rules.all loop
         Found := Rule_Status (Set, R);
         if Found.Kind /= Errors.Success then
            return Found;
         end if;
      end loop;
      return Success;
   end Problem;
   function Create
     (Junctions : not null access constant Junction_Array;
      Fixed     : not null access constant Fixed_Head_Array;
      Links     : Natural;
      Simple    : not null access constant Simple_Control_Array;
      Rules     : not null access constant Rule_Array) return Set_Result
   is
      Set   : constant Controls_Set :=
        (Junctions, Fixed, Links, Simple, Rules);
      Found : constant Error_Status := Problem (Set);
   begin
      if Found.Kind /= Errors.Success then
         return (Kind => Errors.Invalid_Input, Error => Found);
      end if;
      return (Kind => Errors.Success, Value => Set);
   end Create;
   function Holds
     (Set   : Controls_Set;
      Test  : Condition;
      Heads : Real_Array;
      Time  : Real;
      Links : Link_State_Array) return Boolean;
   function Holds
     (Set   : Controls_Set;
      Test  : Condition;
      Heads : Real_Array;
      Time  : Real;
      Links : Link_State_Array) return Boolean
   is
      Value : Real := Time;
   begin
      case Test.Kind is
         when Cond_Status               =>
            return
              Test.Link < Links'Length
              and then Links (Links'First + Test.Link).Open = Test.Open;

         when Cond_Pressure | Cond_Head =>
            if not Has_Node (Set, Test.Node, Test.Kind = Cond_Pressure) then
               return False;
            end if;
            Value :=
              Node_Value (Set, Heads, Test.Node, Test.Kind = Cond_Pressure);

         when Cond_Time    =>
            null;

         when Cond_Setting =>
            if Test.Link >= Links'Length then
               return False;
            end if;
            Value := Links (Links'First + Test.Link).Setting;
      end case;
      return
        (Test.Compare = Above and then Value > Test.Value)
        or else (Test.Compare = Below and then Value < Test.Value);
   end Holds;
   procedure Apply (Item : Link_Action; State : in out Link_State);
   procedure Apply (Item : Link_Action; State : in out Link_State) is
   begin
      if Item.Kind = Set_Setting then
         State.Setting := Item.Value;
      else
         State.Open := Item.Kind = Open_Link;
      end if;
   end Apply;
   function Links_Ok
     (Set : Controls_Set; Links : Link_State_Array) return Boolean
   is (Links'Length = Set.Links);
   function Heads_Ok
     (Set : Controls_Set; Heads : Real_Array; Time : Real) return Boolean;
   function Heads_Ok
     (Set : Controls_Set; Heads : Real_Array; Time : Real) return Boolean is
   begin
      if Heads'Length /= Set.Junctions'Length or else not Is_Finite (Time)
      then
         return False;
      end if;
      return (for all H of Heads => Is_Finite (H));
   end Heads_Ok;
   --  Applies per link, in order, the actions whose trigger is active.
   generic
      with function Active (Trigger : Condition) return Boolean;
   procedure Run_Simple
     (Set     : Controls_Set;
      Links   : in out Link_State_Array;
      Changed : out Boolean);
   procedure Run_Simple
     (Set     : Controls_Set;
      Links   : in out Link_State_Array;
      Changed : out Boolean)
   is
      Next : Link_State;
   begin
      Changed := False;
      for K in 0 .. Links'Length - 1 loop
         Next := Links (Links'First + K);
         for S of Set.Simple.all loop
            if S.Action.Link = K and then Active (S.Trigger) then
               Apply (S.Action, Next);
            end if;
         end loop;
         Changed := Changed or else Next /= Links (Links'First + K);
         Links (Links'First + K) := Next;
      end loop;
   end Run_Simple;
   procedure Apply_Time
     (Set          : Controls_Set;
      Has_Previous : Boolean;
      Previous     : Real;
      Time         : Real;
      Links        : in out Link_State_Array;
      Result       : out Flag_Result)
   is
      Before : constant Real := (if Has_Previous then Previous else Zero);
      function Active (Trigger : Condition) return Boolean
      is (Trigger.Kind = Cond_Time
          and then Trigger.Value <= Time
          and then (not Has_Previous or else Before < Trigger.Value));
      procedure Run is new Run_Simple (Active);
      Changed : Boolean;
   begin
      if not Is_Finite (Before) then
         Result := Bad_Flag (Previous_Name'Access, Finite_Reason'Access);
      elsif not Is_Finite (Time) then
         Result := Bad_Flag (Heads_Name'Access, Finite_Reason'Access);
      elsif not Links_Ok (Set, Links) then
         Result := Bad_Flag (Links_Name'Access, Link_Count_Reason'Access);
      else
         Run (Set, Links, Changed);
         Result := (Kind => Errors.Success, Value => Changed);
      end if;
   end Apply_Time;
   procedure Apply_Pressure
     (Set    : Controls_Set;
      Heads  : Real_Array;
      Links  : in out Link_State_Array;
      Result : out Flag_Result)
   is
      function Active (Trigger : Condition) return Boolean
      is (Trigger.Kind /= Cond_Time
          and then Holds (Set, Trigger, Heads, Zero, Links));
      procedure Run is new Run_Simple (Active);
      Changed : Boolean;
   begin
      if not Heads_Ok (Set, Heads, Zero) then
         Result := Bad_Flag (Heads_Name'Access, Head_Count_Reason'Access);
      elsif not Links_Ok (Set, Links) then
         Result := Bad_Flag (Links_Name'Access, Link_Count_Reason'Access);
      else
         Run (Set, Links, Changed);
         Result := (Kind => Errors.Success, Value => Changed);
      end if;
   end Apply_Pressure;
   --  True: the AND of OR groups of the premises holds (THEN is chosen).
   function Chosen
     (Set   : Controls_Set;
      Item  : Rule;
      Heads : Real_Array;
      Time  : Real;
      Links : Link_State_Array) return Boolean;
   function Chosen
     (Set   : Controls_Set;
      Item  : Rule;
      Heads : Real_Array;
      Time  : Real;
      Links : Link_State_Array) return Boolean
   is
      All_Hold, Group, Value : Boolean := True;
   begin
      for I in Item.Premises'Range loop
         Value := Holds (Set, Item.Premises (I).Test, Heads, Time, Links);
         if I = Item.Premises'First then
            Group := Value;
         elsif Item.Premises (I).Join = Join_Or then
            Group := Group or else Value;
         else
            All_Hold := All_Hold and then Group;
            Group := Value;
         end if;
      end loop;
      return All_Hold and then Group;
   end Chosen;
   function Rank (Item : Rule) return Integer
   is (if Item.Has_Priority then Item.Priority else -1);
   procedure Apply_Rules
     (Set    : Controls_Set;
      Heads  : Real_Array;
      Time   : Real;
      Links  : Link_State_Array;
      Next   : in out Link_State_Array;
      Result : out Flag_Result)
   is
      Picks   : array (Set.Rules'Range) of Boolean;
      Staged  : Link_State_Array (0 .. Links'Length - 1);
      Changed : Boolean := False;
      function Actions_Of (R : Natural) return Link_Action_Array
      is (if Picks (R)
          then Set.Rules (R).Then_Actions.all
          else Set.Rules (R).Else_Actions.all);
      --  True when a rule other than I beats action A of rule I.
      function Beaten (A : Link_Action; I : Natural) return Boolean;
      function Beaten (A : Link_Action; I : Natural) return Boolean is
      begin
         for J in Set.Rules'Range loop
            for B of Actions_Of (J) loop
               if A.Link = B.Link
                 and then (A.Kind = Set_Setting) = (B.Kind = Set_Setting)
                 and then (Rank (Set.Rules (J)) > Rank (Set.Rules (I))
                           or else (Rank (Set.Rules (J))
                                    = Rank (Set.Rules (I))
                                    and then J < I))
               then
                  return True;
               end if;
            end loop;
         end loop;
         return False;
      end Beaten;
   begin
      if not Heads_Ok (Set, Heads, Time) then
         Result := Bad_Flag (Heads_Name'Access, Head_Count_Reason'Access);
      elsif not Links_Ok (Set, Links) or else Next'Length /= Links'Length then
         Result := Bad_Flag (Links_Name'Access, Link_Count_Reason'Access);
      else
         for K in Staged'Range loop
            Staged (K) := Links (Links'First + K);
         end loop;
         for I in Set.Rules'Range loop
            Picks (I) := Chosen (Set, Set.Rules (I), Heads, Time, Links);
         end loop;
         for I in Set.Rules'Range loop
            for A of Actions_Of (I) loop
               if not Beaten (A, I) then
                  Apply (A, Staged (A.Link));
               end if;
            end loop;
         end loop;
         for K in Staged'Range loop
            Changed := Changed or else Staged (K) /= Links (Links'First + K);
            Next (Next'First + K) := Staged (K);
         end loop;
         Result := (Kind => Errors.Success, Value => Changed);
      end if;
   end Apply_Rules;
end Ricemath_Fluid_Network.Controls;
