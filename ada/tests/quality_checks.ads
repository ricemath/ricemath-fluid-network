generic
   type Real is digits <>;
package Quality_Checks with SPARK_Mode => Off is
   --  Closed-form tests use float arithmetic.
   procedure Run;
end Quality_Checks;
