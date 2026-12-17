with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Fluid_Network_Errors;

generic
   type Real is digits <>;
package Ricemath_Fluid_Network with SPARK_Mode => Off is
   --  Arithmetic keeps Rust order; elementary functions use native math.
   package Errors renames Ricemath_Fluid_Network_Errors;
   subtype Status_Kind is Errors.Status_Kind;
   subtype Error_Status is Errors.Error_Status;
   function Text (Error : Error_Status) return String renames Errors.Text;
   Version            : constant String := "0.1.1";
   Gravity_C64        : constant Long_Float := 9.806_65;
   Gravity            : constant Real := Real (Gravity_C64);
   Hw_K_Si_C64        : constant Long_Float := 0.849;
   Hw_K_Si            : constant Real := Real (Hw_K_Si_C64);
   Hw_Radius_C64      : constant Long_Float := 0.63;
   Hw_Radius_Exponent : constant Real := Real (Hw_Radius_C64);
   Hw_Exponent_C64    : constant Long_Float := 1.0 / 0.54;
   Hw_Exponent        : constant Real := Real (Hw_Exponent_C64);
   Pivot_Ulps         : constant Real := 1024.0;
   Zero               : constant Real := 0.0;
   One                : constant Real := 1.0;
   Two                : constant Real := 2.0;
   Half               : constant Real := 0.5;
   Pi_C64             : constant Long_Float := 16#3.243F6A8885A3#;
   Pi                 : constant Real := Real (Pi_C64);
   Epsilon            : constant Real := Real'Model_Epsilon;
   Max                : constant Real := Real'Base'Last;
   Min_Positive       : constant Real :=
     Real (Real'Machine_Radix)**(Real'Machine_Emin - 1);
   Mantissa_Digits    : constant Positive := Real'Machine_Mantissa;
   --  Elementary functions require inputs in their real domains.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function From_F64 (Value : Long_Float) return Real
   is (Real (Value));
   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));
   function Absolute (Value : Real) return Real
   is (abs Value);
   function Sqrt (Value : Real) return Real renames Math.Sqrt;
   function Powf (Value, Power : Real) return Real renames Math."**";
   function Ln (Value : Real) return Real renames Math.Log;
   function Ln_1p (Value : Real) return Real
   is (declare
         Sum : constant Real := 1.0 + Value;
       begin
         (if Sum = 1.0
          then Value
          else Math.Log (Sum) * (Value / (Sum - 1.0))));
   function Log10 (Value : Real) return Real
   is (Math.Log (Value, 10.0));
   function Exp (Value : Real) return Real renames Math.Exp;
   function Floor (Value : Real) return Real
   is (Real'Floor (Value));
   function Is_Finite (Value : Real) return Boolean
   is (Value'Valid);
   type Real_Array is array (Natural range <>) of Real;
   type Pair is array (Natural range 0 .. 1) of Real;
   type Triple is array (Natural range 0 .. 2) of Real;
   generic
      type Value_Type is private;
   package Results is
      type Result (Kind : Status_Kind := Errors.Success) is record
         case Kind is
            when Errors.Success =>
               Value : Value_Type;

            when others =>
               Error : Error_Status (Kind);
         end case;
      end record;
   end Results;
   package Scalars is new Results (Real);
   package Pairs is new Results (Pair);
   package Triples is new Results (Triple);
   subtype Scalar_Result is Scalars.Result;
   subtype Pair_Result is Pairs.Result;
   subtype Triple_Result is Triples.Result;
   type Junction is record
      Elevation, Demand : Real;
   end record;
   type Fixed_Head is record
      Head : Real;
   end record;
   type Pipe is record
      Start, End_Node                         : Natural;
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
