with AUnit.Assertions;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Unifac_Support;

package body Unifac_Support_Tests is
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
      use S;
      use U;
      function V (A : Real_Array) return Values.Real_Array_View
      is (new Real_Array'(A));
      function M (A : Values.Index_Array) return Values.Index_Array_View
      is (new Values.Index_Array'(A));
      Empty : constant Values.Real_Array_View := V ([1 .. 0 => 0.0]);
      R     : constant Values.Real_Array_View := V ([1.0, 2.0]);
      Main  : constant Values.Index_Array_View := M ([0, 1]);
      Nu    : constant Values.Real_Array_View := V ([1.0, 0.0, 0.0, 1.0]);
      G     : constant Groups_Result := New_Groups (2, 2, R, R, Main, Nu);
      P     : constant Interaction_Result :=
        New_Interaction (2, V ([0.0, -0.5, 0.25, 0.0]), Empty, Empty, Empty);
      X     : constant Real_Array := [3.0, 7.0];
      Work  : Work_Array (5 .. 14) := [others => 99.0];
      --  Given bad inputs, when constructed, then Rust text and order agree.
      procedure Bad
        (N, Count     : Natural;
         A, B         : Values.Real_Array_View;
         Indices      : Values.Index_Array_View;
         Counts       : Values.Real_Array_View;
         Name, Reason : String);
      procedure Bad
        (N, Count     : Natural;
         A, B         : Values.Real_Array_View;
         Indices      : Values.Index_Array_View;
         Counts       : Values.Real_Array_View;
         Name, Reason : String)
      is
         Got : constant Groups_Result :=
           New_Groups (N, Count, A, B, Indices, Counts);
      begin
         Assert (not Got.Ok, "invalid groups: " & Name);
         Assert
           (Message (Got.Fault) = "invalid input " & Name & ": " & Reason,
            "group error text: " & Name);
      end Bad;
      --  Independent closed-form group excess energy for identity counts.
      function Energy (A, B : Long_Float) return Long_Float;
      function Energy (A, B : Long_Float) return Long_Float is
         D  : constant Long_Float := A + 2.0 * B;
         T0 : constant Long_Float := A / D;
         T1 : constant Long_Float := (2.0 * B) / D;
      begin
         return
           -A * Wide.Log (T0 + T1 * Wide.Exp (0.25))
           - 2.0 * B * Wide.Log (T0 * Wide.Exp (-0.5) + T1);
      end Energy;
      procedure Bad_Count (A : Real_Array; Reason : String);
      procedure Bad_Count (A : Real_Array; Reason : String) is
      begin
         Bad (2, 2, R, R, Main, V (A), "nu", Reason);
      end Bad_Count;
      procedure Inputs;
      procedure Inputs is
      begin
         Assert (G.Ok and then P.Ok, "valid groups and interaction");
         Assert (Unifac_Work_Len (2, 2) = 8, "scratch length");
         Bad
           (0, 0, Empty, Empty, Main, Nu, "n", "needs at least one component");
         Bad
           (2,
            0,
            Empty,
            Empty,
            Main,
            Nu,
            "m",
            "needs at least one main group");
         Bad
           (2, 2, Empty, Empty, Main, Nu, "r", "needs at least one subgroup");
         for Name of String'("rq") loop
            for Value of
              Real_Array'
                ([0.0,
                  -1.0,
                  Ops.From_F64 (Ops.NaN_64),
                  Ops.From_F64 (Ops.Infinity_64)])
            loop
               declare
                  Broken : constant Values.Real_Array_View := V ([1.0, Value]);
               begin
                  Bad
                    (2,
                     2,
                     (if Name = 'r' then Broken else R),
                     (if Name = 'q' then Broken else R),
                     Main,
                     Nu,
                     [1 => Name],
                     "must be finite and greater than 0");
               end;
            end loop;
         end loop;
         Bad (2, 2, R, Empty, Main, Nu, "q", "has the wrong length");
         Bad
           (2, 2, R, R, M ([1 .. 0 => 0]), Nu, "main", "has the wrong length");
         Bad
           (2,
            2,
            R,
            R,
            M ([0, 2]),
            Nu,
            "main",
            "each main group index must be below m");
         Bad (2, 2, R, R, Main, Empty, "nu", "has the wrong length");
         Bad_Count ([1.0, -1.0, 1.0, 0.0], "must be finite and at least 0");
         Bad_Count ([1.0, 0.5, 1.0, 0.0], "each count must be a whole number");
         Bad_Count
           ([1.0, 0.0, 0.0, 0.0], "each component needs at least one group");
      end Inputs;
      procedure Check_Residual;
      procedure Check_Residual is
         H : constant Long_Float := 1.0E-4;
      begin
         --  Given group energy, when differentiated, then residuals agree.
         Residual (G.Value, P.Value, 330.0, X, 10.0, Work);
         Assert
           (abs (Work (11)
                 - (Energy (3.0 + H, 7.0) - Energy (3.0 - H, 7.0)) / (2.0 * H))
            < 1.0E-8,
            "residual 0");
         Assert
           (abs (Work (12)
                 - (Energy (3.0, 7.0 + H) - Energy (3.0, 7.0 - H)) / (2.0 * H))
            < 1.0E-8,
            "residual 1");
         Assert (Work (13) = 99.0 and then Work (14) = 99.0, "scratch tail");
         --  Given one main group, when residual is computed, then it is zero.
         declare
            Single : constant Groups_Result :=
              New_Groups (2, 1, R, R, M ([0, 0]), Nu);
            Ideal  : constant Interaction_Result :=
              New_Interaction (1, Empty, Empty, Empty, Empty);
         begin
            Residual (Single.Value, Ideal.Value, 300.0, X, 10.0, Work);
            Assert
              (abs Work (11) < 1.0E-15 and then abs Work (12) < 1.0E-15,
               "one main group has zero residual");
         end;
      end Check_Residual;
      procedure Run is
      begin
         Inputs;
         Check_Residual;
      end Run;
   end Checks;
   package Small is new Checks (Float);
   package Wide is new Checks (Long_Float);
   procedure Run is
   begin
      Small.Run;
      Wide.Run;
   end Run;
end Unifac_Support_Tests;
