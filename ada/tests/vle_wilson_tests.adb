with AUnit.Assertions;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Wilson;
with Ricemath_Activity.Vle;

package body Vle_Wilson_Tests is
   use AUnit.Assertions;
   use Ricemath_Activity;
   package S is new Model_Support (Long_Float);
   package W is new Wilson (Long_Float, S);
   package V is new Vle (Long_Float, S);
   use S;

   function View (A : Real_Array) return Values.Real_Array_View
   is (new Real_Array'(A));

   Empty : constant Values.Real_Array_View := View ([1 .. 0 => 0.0]);
   Table : constant Interaction_Result :=
     New_Interaction
       (3, View ([0.0, 0.2, -0.1, 0.3, 0.0, 0.05, -0.4, 0.1, 0.0]),
        View ([0.0, -200.0, 100.0, -50.0, 0.0, -300.0, 150.0, -80.0, 0.0]),
        Empty, Empty);

   --  Given invalid VLE inputs, when called, then no callback runs.
   procedure Input_Order;
   procedure Input_Order is
      Calls : Natural := 0;
      Out_Data, Work : Real_Array (0 .. 1) := [others => 0.0];
      function Fail (X : Real_Array; Lg : in out Real_Array) return Status;
      function Fail (X : Real_Array; Lg : in out Real_Array) return Status is
         pragma Unreferenced (X, Lg);
      begin
         Calls := Calls + 1;
         return (Not_Converged, 0, 0, 0);
      end Fail;
      procedure Check (P, Z : Real_Array; Name : String);
      procedure Check (P, Z : Real_Array; Name : String) is
         B : constant Scalar_Result :=
           V.Bubble_Pressure (P, Z, Fail'Access, Out_Data);
         D : constant Scalar_Result :=
           V.Dew_Pressure (P, Z, Fail'Access, Work, Out_Data);
      begin
         Assert (B.Kind = Invalid_Input and then B.Fault.Name = Name,
                 "bubble input order: " & Name);
         Assert (D.Kind = Invalid_Input and then D.Fault.Name =
                   (if Name = "x" then "y" else Name),
                 "dew input order: " & Name);
      end Check;
   begin
      Check ([1 .. 0 => 0.0], [1 .. 0 => 0.0], "psat");
      Check ([0.0, 1.0], [1 .. 0 => 0.0], "psat");
      Check ([Ops.NaN_64, 1.0], [1 .. 0 => 0.0], "psat");
      Check ([Ops.Infinity_64, 1.0], [1 .. 0 => 0.0], "psat");
      Check ([1.0, 1.0], [1 .. 0 => 0.0], "x");
      Check ([1.0, 1.0], [-1.0, 2.0], "x");
      Check ([1.0, 1.0], [0.0, 0.0], "x");
      Check ([1.0, 1.0], [Ops.NaN_64, 1.0], "x");
      Check ([1.0, 1.0], [Long_Float'Last, Long_Float'Last], "x");
      Assert (Calls = 0, "checks precede callback");
      declare
         B : constant Scalar_Result :=
           V.Bubble_Pressure ([1.0, 1.0], [1.0, 1.0], Fail'Access, Out_Data);
         D : constant Scalar_Result :=
           V.Dew_Pressure ([1.0, 1.0], [1.0, 1.0], Fail'Access, Work, Out_Data);
      begin
         Assert (B.Kind = Not_Converged and then B.Fault.Steps = 0,
                 "bubble passes callback error");
         Assert (D.Kind = Not_Converged and then D.Fault.Steps = 0,
                 "dew passes callback error");
      end;
   end Input_Order;

   procedure Run is
   begin
      Input_Order;
   end Run;
end Vle_Wilson_Tests;
