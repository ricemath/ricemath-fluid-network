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
   --  Tank volume curves (the Rust eps_curve module). Counts holds the
   --  number of points of the curve of each tank, in tank order; 0 means
   --  the cylindrical tank. Points holds all (level m, volume m^3) pairs,
   --  curve after curve. A curve has at least 2 points, finite, not
   --  negative, strictly increasing, and covers [min_level, max_level].
   type Curve_Points is array (Natural range <>) of Pair;
   type Count_Array is array (Natural range <>) of Natural;
   --  Run with variable-area tanks and the explicit Euler level step.
   --  Invalid_Input curves (checked first: one count for each tank, the
   --  counts add up to the points, each curve valid at both level limits),
   --  then the errors of Run.
   function Run_Curve_Euler
     (Model   : Eps_Model;
      Points  : Curve_Points;
      Counts  : Count_Array;
      Opts    : Options;
      Buffers : Eps_Buffers;
      Results : Eps_Results) return Error_Status;
   --  Run_Curve_Euler with the trapezoidal level step: it solves at the
   --  start levels, predicts the end levels by Euler, solves again, and
   --  moves each tank by the mean of the two inflows. The results hold the
   --  heads and flows of the first solve. Work needs
   --  nj (nj + 1) + 2 np + nj + np values, else Invalid_Input work.
   function Run_Curve_Trap
     (Model   : Eps_Model;
      Points  : Curve_Points;
      Counts  : Count_Array;
      Opts    : Options;
      Buffers : Eps_Buffers;
      Results : Eps_Results) return Error_Status;
end Ricemath_Fluid_Network.Eps;
