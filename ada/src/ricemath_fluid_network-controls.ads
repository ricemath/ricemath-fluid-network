generic
package Ricemath_Fluid_Network.Controls with SPARK_Mode => Off is
   --  Simple controls and rules over link states. A link is a number into
   --  the caller's link states. Comparisons are strict.
   type Cmp is (Above, Below);
   type Command_Kind is (Open_Link, Close_Link, Set_Setting);
   type Link_State is record
      Open    : Boolean;
      Setting : Real;
   end record;
   type Link_State_Array is array (Natural range <>) of Link_State;
   --  Value is read for Set_Setting only.
   type Link_Action is record
      Link  : Natural;
      Kind  : Command_Kind;
      Value : Real;
   end record;
   type Link_Action_Array is array (Natural range <>) of Link_Action;
   type Condition_Kind is
     (Cond_Pressure, Cond_Head, Cond_Time, Cond_Status, Cond_Setting);
   --  Node is read for Cond_Pressure and Cond_Head, Link for Cond_Status
   --  and Cond_Setting.
   --  Compare is read for all but Cond_Status, Open for Cond_Status only.
   type Condition is record
      Kind    : Condition_Kind;
      Node    : Natural;
      Link    : Natural;
      Compare : Cmp;
      Value   : Real;
      Open    : Boolean;
   end record;
   --  A simple trigger is a pressure, head or time condition; time fires
   --  once at Value.
   type Simple_Control is record
      Action  : Link_Action;
      Trigger : Condition;
   end record;
   type Simple_Control_Array is array (Natural range <>) of Simple_Control;
   type Join_Kind is (Join_And, Join_Or);
   type Premise is record
      Join : Join_Kind;
      Test : Condition;
   end record;
   type Premise_Array is array (Natural range <>) of Premise;
   --  IF premises THEN actions ELSE actions; without priority is lowest.
   type Rule is record
      Premises     : not null access constant Premise_Array;
      Then_Actions : not null access constant Link_Action_Array;
      Else_Actions : not null access constant Link_Action_Array;
      Has_Priority : Boolean;
      Priority     : Natural;
   end record;
   type Rule_Array is array (Natural range <>) of Rule;
   type Controls_Set is record
      Junctions : not null access constant Junction_Array;
      Fixed     : not null access constant Fixed_Head_Array;
      Links     : Natural;
      Simple    : not null access constant Simple_Control_Array;
      Rules     : not null access constant Rule_Array;
   end record;
   package Sets is new Results (Controls_Set);
   package Flags is new Results (Boolean);
   subtype Set_Result is Sets.Result;
   subtype Flag_Result is Flags.Result;
   --  Checks links, nodes and values; Invalid_Input names simple or rules.
   function Create
     (Junctions : not null access constant Junction_Array;
      Fixed     : not null access constant Fixed_Head_Array;
      Links     : Natural;
      Simple    : not null access constant Simple_Control_Array;
      Rules     : not null access constant Rule_Array) return Set_Result;
   --  Fires time controls with previous < t <= time (t <= time at the
   --  first step). Success value: some link changed. Links change only
   --  on success.
   procedure Apply_Time
     (Set          : Controls_Set;
      Has_Previous : Boolean;
      Previous     : Real;
      Time         : Real;
      Links        : in out Link_State_Array;
      Result       : out Flag_Result);
   --  Applies pressure and head controls for the junction heads (m).
   procedure Apply_Pressure
     (Set    : Controls_Set;
      Heads  : Real_Array;
      Links  : in out Link_State_Array;
      Result : out Flag_Result);
   --  Evaluates the rules on Links and writes the new states to Next.
   --  Status and setting of a link resolve apart by highest priority;
   --  on a tie the first rule wins.
   procedure Apply_Rules
     (Set    : Controls_Set;
      Heads  : Real_Array;
      Time   : Real;
      Links  : Link_State_Array;
      Next   : in out Link_State_Array;
      Result : out Flag_Result);
end Ricemath_Fluid_Network.Controls;
