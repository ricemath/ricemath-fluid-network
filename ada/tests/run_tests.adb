with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Foundation_Tests;

procedure Run_Tests is
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Case_Type);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create
           ("Version matches Cargo",
            Foundation_Tests.Version_Matches_Cargo'Access));
      Result.Add_Test
        (Caller.Create
           ("Errors match Rust",
            Foundation_Tests.Error_Text_Matches_Rust'Access));
      Result.Add_Test
        (Caller.Create
           ("Constants match Rust",
            Foundation_Tests.Constants_Match_Rust'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
