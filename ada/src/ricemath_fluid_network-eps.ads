generic
   --  One steady solve of the network (the Rust gga_solve with the loss law
   --  of the model). It writes the junction heads and the pipe flows.
   --  Its errors come back from Run unchanged.
   with
     function Solve
       (Net      : Network;
        Loss_Law : Law;
        Item     : Options;
        Work     : in out Real_Array;
        Heads    : in out Real_Array;
        Flows    : in out Real_Array) return Error_Status;
package Ricemath_Fluid_Network.Eps with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust eps module. SI: m, m^3/s, s.
   --  Nodes: junctions, then reservoirs, then tanks. Heads hold
   --  steps * nj values (step s, junction j at s * nj + j), Flows
   --  steps * np, Levels (steps + 1) * nt: the level at the start of each
   --  step, then the final level. Indices start at the first index of each
   --  array.
   --  At step s each demand is its base demand times
   --  Pattern_Factor (pattern, pattern_step, dt * s) and each tank is a
   --  fixed head elevation + level. After the solve,
   --  level' = clamp (level + inflow dt / a, min_level, max_level).
   --  Invalid_Input in order: tanks (a tank check fails); junctions, fixed,
   --  pipes (the network of step 0); pattern (empty, or a value not finite
   --  or below 0); hydraulic_step, pattern_step (finite, > 0); steps
   --  (at least 1); options; then the lengths work, junctions, fixed,
   --  heads, flows, levels. No_Value: a time, demand, tank head or inflow
   --  is not finite. Errors of Solve come back unchanged. After an error
   --  the buffers and results hold partial values.
   function Run
     (Model   : Eps_Model;
      Opts    : Options;
      Buffers : Eps_Buffers;
      Results : Eps_Results) return Error_Status;
end Ricemath_Fluid_Network.Eps;
