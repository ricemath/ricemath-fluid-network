generic
   type Real is digits <>;
package Minor_Manning_Checks with SPARK_Mode => Off is
   --  Fixture and property tests use float arithmetic.
   procedure Run;
end Minor_Manning_Checks;
