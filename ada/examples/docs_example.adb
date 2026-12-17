with Ada.Text_IO;
with Ricemath_Fluid_Network;
with Ricemath_Fluid_Network.Demand;
with Ricemath_Fluid_Network.Headloss;

package body Docs_Example with SPARK_Mode => Off is
   package Fluid is new Ricemath_Fluid_Network (Long_Float);
   package Loss is new Fluid.Headloss;
   package Emit is new Fluid.Demand;
   package Long_IO is new Ada.Text_IO.Float_IO (Long_Float);
   LF : constant Character := Character'Val (10);

   function Image (Value : Long_Float) return String;
   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Long_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for First in Buffer'Range loop
         if Buffer (First) /= ' ' then
            return Buffer (First .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   function Output return String is
      Pipe_Loss : constant Fluid.Pair_Result :=
        Loss.Hazen_Williams_Loss (0.05, 100.0, 0.2, 130.0);
      Bad       : constant Fluid.Pair_Result :=
        Emit.Emitter_Flow (-1.0, 0.5, 10.0);
      use type Fluid.Status_Kind;
   begin
      if Pipe_Loss.Kind /= Fluid.Errors.Success
        or else Bad.Kind /= Fluid.Errors.Invalid_Input
      then
         return "unexpected status";
      end if;
      return
        "h=" & Image (Pipe_Loss.Value (0))
        & " dh/dq=" & Image (Pipe_Loss.Value (1)) & LF
        & Fluid.Text (Bad.Error);
   end Output;
end Docs_Example;
