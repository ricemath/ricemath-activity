with AUnit.Test_Fixtures;

package Activity_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Version (T : in out Test);
   procedure Check_Errors (T : in out Test);
   procedure Check_Constants (T : in out Test);
end Activity_Tests;

