generic
   type Real is digits <>;
package Loss_Checks with SPARK_Mode => Off is
   --  Fixture replay and properties compare floating point results.
   procedure Run;
end Loss_Checks;
