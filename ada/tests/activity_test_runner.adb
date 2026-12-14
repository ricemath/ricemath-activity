with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Activity_Tests;

procedure Activity_Test_Runner is

   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Activity_Tests.Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("version", Activity_Tests.Check_Version'Access));
      Result.Add_Test
        (Caller.Create ("errors", Activity_Tests.Check_Errors'Access));
      Result.Add_Test
        (Caller.Create ("constants", Activity_Tests.Check_Constants'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Ada.Command_Line.Set_Exit_Status
     (if Run (Reporter) = AUnit.Success
      then Ada.Command_Line.Success
      else Ada.Command_Line.Failure);
end Activity_Test_Runner;
