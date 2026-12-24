generic
   type Real is digits <>;
package Uncertain_Checks with SPARK_Mode => Off is
   --  Measured overload checks for both float precisions.
   procedure Run;
end Uncertain_Checks;
