generic
   type Real is digits <>;
package Eps_Curve_Checks with SPARK_Mode => Off is
   --  Tank volume curves in the extended-period run: the reference rows of
   --  tests/data/eps_curve.tsv, read in place, and the input rules.
   procedure Run;
end Eps_Curve_Checks;
