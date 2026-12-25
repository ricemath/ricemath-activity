with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Fixture_Tests;
with Binary_Tests;
with Electrolyte_Tests;
with Model_Tests;
with Temperature_Tests;
with Vle_Wilson_Tests;
with Unifac_Coverage_Tests;
with Unifac_Derivative_Tests;
with Unifac_Support_Tests;
with Unifac_Tests;
with Ricemath_Activity;

procedure Activity_Test_Runner is
   use type AUnit.Status;
   use AUnit.Assertions;
   use Ricemath_Activity;
   generic
      type Item is private;
   procedure Equal (Actual, Expected : Item; Label : String);
   procedure Equal (Actual, Expected : Item; Label : String) is
   begin
      Assert (Actual = Expected, Label);
   end Equal;
   procedure Equal_Float is new Equal (Float);
   procedure Equal_Long is new Equal (Long_Float);
   procedure Equal_Natural is new Equal (Natural);
   procedure Equal_Boolean is new Equal (Boolean);
   package Activity_Tests is
      type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Check_Version (T : in out Test);
      procedure Check_Errors (T : in out Test);
      procedure Check_Constants (T : in out Test);
      procedure Check_Binary (T : in out Test);
      procedure Check_Models (T : in out Test);
      procedure Check_Electrolytes (T : in out Test);
   end Activity_Tests;

   package body Activity_Tests is
      procedure Check_Electrolytes (T : in out Test) is
         pragma Unreferenced (T);
      begin
         Electrolyte_Tests.Run;
      end Check_Electrolytes;
      procedure Check_Binary (T : in out Test) is
         pragma Unreferenced (T);
      begin
         Binary_Tests.Run;
      end Check_Binary;
      procedure Check_Models (T : in out Test) is
         pragma Unreferenced (T);
      begin
         Model_Tests.Run;
         Vle_Wilson_Tests.Run;
         Temperature_Tests.Run;
         Unifac_Derivative_Tests.Run;
         Unifac_Support_Tests.Run;
         Unifac_Tests.Run;
         Unifac_Coverage_Tests.Run;
      end Check_Models;
      --  Given Cargo.toml, when Version is read, then both versions agree.
      procedure Check_Version (T : in out Test) is
         pragma Unreferenced (T);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line = "version = """ & Version & """" then
                  Found := True;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Version must equal Cargo.toml");
      end Check_Version;

      --  Given every Rust error, when formatted, then its Display text agrees.
      procedure Check_Errors (T : in out Test) is
         pragma Unreferenced (T);
         Invalid : constant Status := (Invalid_Input, 1, 1, "x", "r");
         Missing : constant Status := (No_Value, 0, 1, "r");
         Empty   : constant Status := (Invalid_Input, 0, 0, "", "");
      begin
         Assert (Message (Invalid) = "invalid input x: r", "invalid input");
         Assert (Message (Missing) = "no value: r", "no value");
         Assert (Message (Empty) = "invalid input : ", "empty error fields");
         Assert (Message (Status'(Success, 0, 0)) = "", "success");
         Assert
           (Message (Status'(Not_Converged, 0, 0, 200))
            = "not converged after 200 steps",
            "iteration count");
         Assert
           (Message (Status'(Not_Converged, 0, 0, 0))
            = "not converged after 0 steps",
            "zero steps");
         Assert
           (Message (Status'(Not_Converged, 0, 0, Step_Count'Last))
            = "not converged after 4294967295 steps",
            "maximum steps");
         Assert
           (Message (Batch_Error'(1, "x", 3, 2))
            = "x length: expected 3, got 2",
            "batch error");
      end Check_Errors;

      --  Given both float types, when constants are read, then Rust agrees.
      procedure Check_Constants (T : in out Test) is
         pragma Unreferenced (T);
         package F32 renames Ricemath_Activity.Float_32;
         package F64 renames Ricemath_Activity.Float_64;
         C64 : constant Long_Float := 8.314_462_618_153_24;
      begin
         Equal_Float (F32.Gas_Constant, Float (C64), "f32 gas constant");
         Equal_Long (F64.Gas_Constant, C64, "f64 gas constant");
         Equal_Natural (Wilson_Work, 1, "Wilson work");
         Equal_Natural (Nrtl_Work, 2, "NRTL work");
         Equal_Natural (Uniquac_Work, 1, "UNIQUAC work");
         Equal_Natural (Nrtl_Dn_Work, 2, "NRTL derivative work");
         Equal_Natural (Uniquac_Dn_Work, 1, "UNIQUAC derivative work");
         Equal_Natural (Dew_Steps, 200, "dew iteration limit");
         Equal_Boolean
           (F32.Scalar_Result'(False, No_Value, 0, 0, (No_Value, 0, 0, "")).Ok,
            False,
            "f32 error result");
         Equal_Long
           (F64.Scalar_Result'(True, Success, 0, 0, 1.0).Value,
            1.0,
            "f64 value result");
      end Check_Constants;
   end Activity_Tests;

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
      Result.Add_Test (Fixture_Tests.Suite);
      Result.Add_Test
        (Caller.Create
           ("electrolyte replay, errors and page examples",
            Activity_Tests.Check_Electrolytes'Access));
      Result.Add_Test
        (Caller.Create
           ("binary replay and properties",
            Activity_Tests.Check_Binary'Access));
      Result.Add_Test
        (Caller.Create
           ("model replay and UNIFAC support",
            Activity_Tests.Check_Models'Access));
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
