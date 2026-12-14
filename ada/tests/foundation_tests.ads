with AUnit.Test_Fixtures;

package Foundation_Tests is
   type Case_Type is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_Matches_Cargo (Test : in out Case_Type);
   procedure Error_Text_Matches_Rust (Test : in out Case_Type);
   procedure Constants_Match_Rust (Test : in out Case_Type);
end Foundation_Tests;
