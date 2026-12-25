generic
   type Real is digits <>;
package Darcy_Checks with SPARK_Mode => Off is
   --  Fixture and property tests use float arithmetic.
   procedure Run;
end Darcy_Checks;
