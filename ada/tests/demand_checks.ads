generic
   type Real is digits <>;
package Demand_Checks with SPARK_Mode => Off is
   --  Tests replay the demand fixture rows and port the Rust tests of the
   --  demand and linalg modules.
   procedure Run;
end Demand_Checks;
