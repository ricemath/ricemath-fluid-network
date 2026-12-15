generic
package Ricemath_Fluid_Network.Model with SPARK_Mode => Off is
   --  Float arithmetic follows Rust model checks. SI: lengths and heads in m,
   --  demands in m^3/s; roughness units follow the caller's loss law.
   --  Tank: finite elevation; 0 <= min <= init <= max, finite; diameter > 0.
   --  Invalid_Input names elevation, min_level, init_level, max_level,
   --  diameter in that order. Equal levels are valid.
   function Check (Item : Tank) return Error_Status;
   --  Count = junctions + fixed heads, dimensionless. No validation errors.
   --  Counts and the sum must fit Natural. Nodes are numbered from zero.
   function Nodes (Net : Network) return Natural;
   --  Invalid_Input: junctions for nonfinite elevation/demand; fixed for
   --  empty/nonfinite heads; pipes for empty pipes, endpoints out of range
   --  or equal, nonfinite/nonpositive length, diameter or roughness, or
   --  nonfinite/negative minor loss. This order includes closed pipes.
   function Check (Net : Network) return Error_Status;
   --  Tolerance = sqrt(epsilon), max_iterations = 100; dimensionless.
   --  No validation errors.
   function Standard return Options;
   --  Invalid_Input options unless tolerance is finite and > 0 and
   --  max_iterations >= 1. Both fields are dimensionless.
   function Check (Item : Options) return Error_Status;
   --  Scratch count = junctions * (junctions + 1) + 2 * pipes.
   --  Dimensionless; expression must fit Natural. No validation errors.
   function Work_Len (Junctions, Pipes : Natural) return Natural;
   --  Invalid_Input in order: work shorter than Work_Len; heads length
   --  differs from junction count; flows length differs from pipe count.
   --  Contents are not checked. Heads in m; flows in m^3/s.
   function Check_Slices
     (Net : Network; Work, Heads, Flows : Real_Array) return Error_Status;
   --  Circle area = pi * d * d / 4, in m^2 for d in m; no checks or errors.
   function Area (D : Real) return Real;
end Ricemath_Fluid_Network.Model;
