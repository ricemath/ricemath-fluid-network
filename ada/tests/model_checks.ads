generic
   type Real is digits <>;
package Model_Checks with SPARK_Mode => Off is
   --  Tests exercise model checks at both floating point precisions.
   procedure Run;
end Model_Checks;
