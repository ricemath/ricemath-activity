with AUnit.Assertions;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Unifac_Support;
with Ricemath_Activity.Unifac;

package body Unifac_Tests is
   use AUnit.Assertions;
   use Ricemath_Activity;

   generic
      type Real is digits <>;
   package Checks is
      procedure Run;
   end Checks;

   package body Checks is
      package S is new Model_Support (Real);
      package U is new Unifac_Support (Real, S);
      package F is new Unifac (Real, S);
      use S;

      function V (A : Real_Array) return Values.Real_Array_View
      is (new Real_Array'(A));
      function M (A : Values.Index_Array) return Values.Index_Array_View
      is (new Values.Index_Array'(A));
      Nil : constant Values.Real_Array_View := V ([1 .. 0 => 0.0]);
      R   : constant Values.Real_Array_View := V ([1.0, 2.0]);
      Map : constant Values.Index_Array_View := M ([0, 1]);
      Nu  : constant Values.Real_Array_View := V ([1.0, 0.0, 0.0, 1.0]);
      Gr  : constant U.Groups_Result := U.New_Groups (2, 2, R, R, Map, Nu);
      Ps  : constant Interaction_Result :=
        New_Interaction (2, V ([0.0, -0.5, 0.25, 0.0]), Nil, Nil, Nil);
      X   : constant Real_Array := [3.0, 7.0];
      Tol : constant Long_Float := 1.0E-4;

      --  Given two components, when ln gamma and gibbs are computed, then
      --  gibbs equals the mole-weighted sum of ln gamma for both models.
      procedure Check_Consistency (Dortmund : Boolean);
      procedure Check_Consistency (Dortmund : Boolean) is
         Work       : Work_Array (0 .. 7) := [others => 0.0];
         Out_Values : Real_Array (0 .. 1) := [others => 0.0];
         Sum        : Long_Float := 0.0;
      begin
         declare
            Ln_Status : constant Status :=
              (if Dortmund
               then
                 F.Dortmund_Ln_Gamma
                   (Gr.Value, Ps.Value, 330.0, X, Work, Out_Values)
               else
                 F.Unifac_Ln_Gamma
                   (Gr.Value, Ps.Value, 330.0, X, Work, Out_Values));
            G_Result  : constant Scalar_Result :=
              (if Dortmund
               then
                 F.Dortmund_Gibbs_Excess (Gr.Value, Ps.Value, 330.0, X, Work)
               else
                 F.Unifac_Gibbs_Excess (Gr.Value, Ps.Value, 330.0, X, Work));
         begin
            Assert (Ln_Status.Kind = Success, "ln gamma succeeds");
            Assert (G_Result.Ok, "gibbs excess succeeds");
            for I in 0 .. 1 loop
               Sum :=
                 Sum + Long_Float (X (I)) / 10.0 * Long_Float (Out_Values (I));
            end loop;
            Assert
              (abs (Long_Float (G_Result.Value) - Sum) < Tol,
               "gibbs equals the weighted sum of ln gamma");
         end;
      end Check_Consistency;

      --  Given bad inputs, when a new function is called, then the caller
      --  gets Invalid_Input and no value is written.
      procedure Check_Invalid;
      procedure Check_Invalid is
         Work       : Work_Array (0 .. 7) := [others => 0.0];
         Out_Values : Real_Array (0 .. 1) := [others => 0.0];
         Short_Out  : Real_Array (0 .. 0) := [others => 0.0];
         One        : constant Interaction_Result :=
           New_Interaction (1, Nil, Nil, Nil, Nil);
      begin
         Assert
           (F.Unifac_Ln_Gamma (Gr.Value, One.Value, 330.0, X, Work, Out_Values)
              .Kind
            = Invalid_Input,
            "psi count is checked");
         Assert
           (F.Dortmund_Ln_Gamma (Gr.Value, Ps.Value, 330.0, X, Work, Short_Out)
              .Kind
            = Invalid_Input,
            "out length is checked");
         Assert (Out_Values (0) = 0.0, "no output on invalid input");
      end Check_Invalid;

      procedure Run is
      begin
         Check_Consistency (False);
         Check_Consistency (True);
         Check_Invalid;
      end Run;
   end Checks;

   package Small is new Checks (Float);
   package Wide is new Checks (Long_Float);

   procedure Run is
   begin
      Small.Run;
      Wide.Run;
   end Run;
end Unifac_Tests;
