generic
   type Real is digits <>;
package Demand_Checks with SPARK_Mode => Off is
   --  Float arithmetic in demand replay and demand/linalg unit tests.
   procedure Run;
end Demand_Checks;
