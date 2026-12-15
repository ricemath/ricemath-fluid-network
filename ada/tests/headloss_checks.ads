generic
   type Real is digits <>;
package Headloss_Checks with SPARK_Mode => Off is
   --  Fixture and property tests use float arithmetic.
   procedure Run;
end Headloss_Checks;
