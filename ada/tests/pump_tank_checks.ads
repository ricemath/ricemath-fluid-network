generic
   type Real is digits <>;
package Pump_Tank_Checks with SPARK_Mode => Off is
   --  Fixture and property tests use float arithmetic.
   procedure Run;
end Pump_Tank_Checks;
