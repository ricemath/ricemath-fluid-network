generic
   type Real is digits <>;
package Ricemath_Fluid_Network with SPARK_Mode => On is
   package Errors
     with SPARK_Mode => On
   is
      type Status_Kind is
        (Success, Invalid_Input, Singular, No_Convergence, No_Value, Parse);

      type Text_Access is access constant String;

      --  Text is borrowed from caller storage. It must outlive the error value.
      type Error_Status (Kind : Status_Kind := Success) is record
         case Kind is
            when Success =>
               null;

            when Invalid_Input | No_Value | Parse =>
               Reason : not null Text_Access;
               case Kind is
                  when Invalid_Input =>
                     Name : not null Text_Access;

                  when Parse =>
                     Line : Natural;

                  when others =>
                     null;
               end case;

            when Singular =>
               Junction : Natural;

            when No_Convergence =>
               Iterations : Natural;
         end case;
      end record;

      --  The formatted text must fit in an Ada String.
      function Text (Error : Error_Status) return String
      with
        Pre =>
          (case Error.Kind is
             when Invalid_Input =>
               Error.Reason'Length <= Natural'Last - 16
               and then Error.Name'Length
                        <= Natural'Last - 16 - Error.Reason'Length,
             when No_Value      => Error.Reason'Length <= Natural'Last - 10,
             when Parse         =>
               Error.Reason'Length <= Natural'Last - Natural'Width - 22,
             when others        => True);
   end Errors;
   --  Floating point values follow the Rust rounding and operation order.
   pragma SPARK_Mode (Off);

   subtype Status_Kind is Errors.Status_Kind;
   subtype Error_Status is Errors.Error_Status;
   function Text (Error : Error_Status) return String renames Errors.Text;
   Version     : constant String := "0.1.1";
   Gravity_C64 : constant Long_Float := 9.806_65;
   Gravity     : constant Real := Real (Gravity_C64);

   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_C64          : constant Long_Float :=
     3.14159265358979323846264338327950288;
   Pi              : constant Real := Real (Pi_C64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max             : constant Real := Real'Base'Last;
   Min_Positive    : constant Real :=
     Real (Real'Machine_Radix)**(Real'Machine_Emin - 1);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   type Real_Array is array (Natural range <>) of Real;
   type Pair is array (Natural range 0 .. 1) of Real;
   type Triple is array (Natural range 0 .. 2) of Real;
   type Scalar_Result (Kind : Status_Kind := Errors.Success) is record
      case Kind is
         when Errors.Success =>
            Value : Real;

         when others =>
            Error : Error_Status (Kind);
      end case;
   end record;
   type Pair_Result (Kind : Status_Kind := Errors.Success) is record
      case Kind is
         when Errors.Success =>
            Value : Pair;

         when others =>
            Error : Error_Status (Kind);
      end case;
   end record;
   type Triple_Result (Kind : Status_Kind := Errors.Success) is record
      case Kind is
         when Errors.Success =>
            Value : Triple;

         when others =>
            Error : Error_Status (Kind);
      end case;
   end record;

   type Junction is record
      Elevation, Demand : Real;
   end record;
   type Fixed_Head is record
      Head : Real;
   end record;
   type Pipe is record
      Start, End_Node                         :
        Natural; --  End is an Ada reserved word.
      Length, Diameter, Roughness, Minor_Loss : Real;
      Open                                    : Boolean;
   end record;
   type Tank is record
      Elevation, Init_Level, Min_Level, Max_Level, Diameter : Real;
   end record;
   type Options is record
      Tolerance      : Real;
      Max_Iterations : Natural;
   end record;
   type Stats is record
      Iterations : Natural;
      Change     : Real;
   end record;
   type Junction_Array is array (Natural range <>) of Junction;
   type Fixed_Head_Array is array (Natural range <>) of Fixed_Head;
   type Pipe_Array is array (Natural range <>) of Pipe;
   type Tank_Array is array (Natural range <>) of Tank;
   type Network is record
      Junctions : not null access constant Junction_Array;
      Fixed     : not null access constant Fixed_Head_Array;
      Pipes     : not null access constant Pipe_Array;
   end record;

   type Flow_Units is (CFS, GPM, MGD, IMGD, AFD, LPS, LPM, MLD, CMH, CMD);
   type Headloss_Formula is (Hazen_Williams, Darcy_Weisbach, Chezy_Manning);
   type Law (Kind : Headloss_Formula := Hazen_Williams) is record
      case Kind is
         when Darcy_Weisbach =>
            Viscosity : Real;

         when others =>
            null;
      end case;
   end record;
   type Inp_Counts is record
      Junctions, Reservoirs, Tanks, Pipes : Natural;
   end record;
   type Inp_Options is record
      Units    : Flow_Units := GPM;
      Headloss : Headloss_Formula := Hazen_Williams;
   end record;
   --  IDs are ranges in the caller text. No text is copied or allocated.
   type Text_Slice is record
      First : Positive := 1;
      Last  : Natural := 0;
   end record;
   type Id_Array is array (Natural range <>) of Text_Slice;
   type Inp_Tables is record
      Junction_Ids, Reservoir_Ids, Tank_Ids, Pipe_Ids :
        not null access Id_Array;
      Junctions                                       :
        not null access Junction_Array;
      Reservoirs                                      :
        not null access Fixed_Head_Array;
      Tanks                                           :
        not null access Tank_Array;
      Pipes                                           :
        not null access Pipe_Array;
   end record;
   type Eps_Model is record
      Junctions                    : not null access constant Junction_Array;
      Reservoirs                   : not null access constant Fixed_Head_Array;
      Tanks                        : not null access constant Tank_Array;
      Pipes                        : not null access constant Pipe_Array;
      Loss_Law                     : Law;
      Pattern                      : not null access constant Real_Array;
      Pattern_Step, Hydraulic_Step : Real;
      Steps                        : Natural;
   end record;
   type Eps_Buffers is record
      Work      : not null access Real_Array;
      Junctions : not null access Junction_Array;
      Fixed     : not null access Fixed_Head_Array;
   end record;
   type Eps_Results is record
      Heads, Flows, Levels : not null access Real_Array;
   end record;
end Ricemath_Fluid_Network;
