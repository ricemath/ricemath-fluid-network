generic
   type Real is digits <>;
package Eps_Checks with SPARK_Mode => Off is
   --  Tests of the Eps package with a stub solver (the network solver is
   --  not yet in Ada). They use float arithmetic.
   procedure Run;
end Eps_Checks;
