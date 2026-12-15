with AUnit.Assertions;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Wilson;
with Ricemath_Activity.Vle;

package body Vle_Wilson_Tests
--  Tests use floating-point arithmetic outside SPARK proof.
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ricemath_Activity;
   use type Step_Count;
   package S is new Model_Support (Long_Float);
   package W is new Wilson (Long_Float, S);
   package V is new Vle (Long_Float, S);
   use S;
   use type S.Real_Array;

   function View (A : Real_Array) return Values.Real_Array_View
   is (new Real_Array'(A));

   Empty : constant Values.Real_Array_View := View ([1 .. 0 => 0.0]);
   Table : constant Interaction_Result :=
     New_Interaction
       (3,
        View ([0.0, 0.2, -0.1, 0.3, 0.0, 0.05, -0.4, 0.1, 0.0]),
        View ([0.0, -200.0, 100.0, -50.0, 0.0, -300.0, 150.0, -80.0, 0.0]),
        Empty,
        Empty);

   --  Given invalid VLE inputs, when called, then no callback runs.
   procedure Input_Order;
   procedure Input_Order is
      Calls          : Natural := 0;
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
         Assert
           (B.Kind = Invalid_Input and then B.Fault.Name = Name,
            "bubble input order: " & Name);
         Assert
           (D.Kind = Invalid_Input
            and then D.Fault.Name = (if Name = "x" then "y" else Name),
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
           V.Dew_Pressure
             ([1.0, 1.0], [1.0, 1.0], Fail'Access, Work, Out_Data);
      begin
         Assert
           (B.Kind = Not_Converged and then B.Fault.Steps = 0,
            "bubble passes callback error");
         Assert
           (D.Kind = Not_Converged and then D.Fault.Steps = 0,
            "dew passes callback error");
      end;
   end Input_Order;

   --  Given a nonideal liquid, when bubble and dew are composed,
   --  then pressure and both compositions return to their starting values.
   procedure Round_Trips;
   procedure Round_Trips is
      Tau     : constant Interaction_Result :=
        New_Interaction (2, View ([0.0, 0.2, -0.1, 0.0]), Empty, Empty, Empty);
      Scratch : Work_Array (3 .. 4) := [others => 0.0];
      function Gamma (X : Real_Array; Lg : in out Real_Array) return Status
      is (W.Wilson_Ln_Gamma (Tau.Value, 330.0, X, Scratch, Lg));
      type Compositions is array (Positive range <>) of Real_Array (0 .. 1);
   begin
      for X of Compositions'[[0.2, 0.8], [0.0, 1.0], [1.0, 0.0], [0.7, 0.3]]
      loop
         declare
            Y, Back, Vapor : Real_Array (5 .. 6) := [others => 0.0];
            Work           : Real_Array (7 .. 9) := [others => 0.0];
            P              : constant Scalar_Result :=
              V.Bubble_Pressure ([20.0, 80.0], X, Gamma'Access, Y);
            Pd             : constant Scalar_Result :=
              V.Dew_Pressure ([20.0, 80.0], Y, Gamma'Access, Work, Back);
            Pb             : constant Scalar_Result :=
              V.Bubble_Pressure ([20.0, 80.0], Back, Gamma'Access, Vapor);
         begin
            Assert (P.Ok and Pd.Ok and Pb.Ok, "round trip success");
            Assert (abs (Y (5) + Y (6) - 1.0) < 1.0e-15, "vapor sum");
            Assert
              (abs (P.Value - Pd.Value) <= 1.0e-13 * P.Value,
               "bubble to dew pressure");
            Assert
              (abs (Pb.Value - Pd.Value) <= 1.0e-13 * Pd.Value,
               "dew to bubble pressure");
            for I in 0 .. 1 loop
               Assert
                 (abs (Back (5 + I) - X (I)) < 1.0e-12, "liquid round trip");
               Assert
                 (abs (Vapor (5 + I) - Y (5 + I)) < 1.0e-12,
                  "vapor round trip");
            end loop;
            Assert (Work (9) = 0.0, "unused scratch is untouched");
         end;
      end loop;
   end Round_Trips;

   --  Given nonfinite or oscillating callbacks, when VLE runs,
   --  then it returns No_Value or the exact iteration limit.
   procedure Callback_Limits;
   procedure Callback_Limits is
      Calls          : Natural := 0;
      Out_Data, Work : Real_Array (0 .. 1) := [others => 0.0];
      function Bad (X : Real_Array; Lg : in out Real_Array) return Status;
      function Bad (X : Real_Array; Lg : in out Real_Array) return Status is
         pragma Unreferenced (X);
      begin
         Lg := [others => Ops.Infinity_64];
         return Good;
      end Bad;
      function Oscillate
        (X : Real_Array; Lg : in out Real_Array) return Status;
      function Oscillate (X : Real_Array; Lg : in out Real_Array) return Status
      is
         pragma Unreferenced (X);
      begin
         Calls := Calls + 1;
         Lg := [others => (if Calls mod 2 = 0 then 1.0 else -1.0)];
         return Good;
      end Oscillate;
      B              : constant Scalar_Result :=
        V.Bubble_Pressure ([1.0, 1.0], [1.0, 1.0], Bad'Access, Out_Data);
      D              : constant Scalar_Result :=
        V.Dew_Pressure ([1.0, 1.0], [1.0, 1.0], Bad'Access, Work, Out_Data);
      O              : constant Scalar_Result :=
        V.Dew_Pressure
          ([1.0, 1.0], [1.0, 1.0], Oscillate'Access, Work, Out_Data);
   begin
      Assert (B.Kind = No_Value and D.Kind = No_Value, "nonfinite model");
      Assert
        (O.Kind = Not_Converged and then O.Fault.Steps = Dew_Steps,
         "iteration limit");
      Assert (Calls = Dew_Steps, "exact callback count");
   end Callback_Limits;

   type Model_Result is record
      Lg : Real_Array (0 .. 2);
      G  : Long_Float;
   end record;
   function Eval (X : Real_Array) return Model_Result;
   function Eval (X : Real_Array) return Model_Result is
      Work     : Work_Array (0 .. 2) := [others => 0.0];
      Out_Data : Real_Array (0 .. 2) := [others => 0.0];
      F        : constant Status :=
        W.Wilson_Ln_Gamma (Table.Value, 330.0, X, Work, Out_Data);
      G        : constant Scalar_Result :=
        W.Wilson_Gibbs_Excess (Table.Value, 330.0, X);
   begin
      Assert (F.Kind = Success and G.Ok, "Wilson success");
      return (Out_Data, G.Value);
   end Eval;

   --  Given Wilson amounts, when evaluated and differentiated,
   --  then the Gibbs mean, scale invariance and Gibbs-Duhem relation hold.
   procedure Wilson_Properties;
   procedure Wilson_Properties is
      type Compositions is array (Positive range <>) of Real_Array (0 .. 2);
      H : constant Long_Float := 1.0e-6;
   begin
      for X of
        Compositions'[[0.2, 0.3, 0.5], [0.6, 0.0, 0.4], [0.01, 0.98, 0.01]]
      loop
         declare
            R      : constant Model_Result := Eval (X);
            Scaled : Real_Array := X;
            Mean   : Long_Float := 0.0;
         begin
            for I in X'Range loop
               Mean := Mean + X (I) * R.Lg (I);
               Scaled (I) := 2.0 * X (I);
            end loop;
            Assert (abs (Mean - R.G) <= 1.0e-15, "Gibbs mean");
            declare
               R2 : constant Model_Result := Eval (Scaled);
            begin
               Assert (R.Lg = R2.Lg and R.G = R2.G, "scale invariance");
            end;
         end;
      end loop;
      for X0 of Real_Array'[0.1, 0.4, 0.7] loop
         declare
            X    : constant Real_Array := [X0, 0.6 - X0 / 2.0, 0.4 - X0 / 2.0];
            Up   : constant Model_Result :=
              Eval ([X (0) + H, X (1) - H / 2.0, X (2) - H / 2.0]);
            Down : constant Model_Result :=
              Eval ([X (0) - H, X (1) + H / 2.0, X (2) + H / 2.0]);
            Sum  : Long_Float := 0.0;
         begin
            for I in X'Range loop
               Sum := Sum + X (I) * (Up.Lg (I) - Down.Lg (I)) / (2.0 * H);
            end loop;
            Assert (abs Sum < 1.0e-8, "Gibbs-Duhem");
         end;
      end loop;
   end Wilson_Properties;

   --  Given no interactions, when Wilson and bubble are evaluated,
   --  then the liquid is ideal and pressure follows Raoult's law.
   procedure Ideal_Limit;
   procedure Ideal_Limit is
      Tau   : constant Interaction_Result :=
        New_Interaction (3, Empty, Empty, Empty, Empty);
      X     : constant Real_Array := [0.2, 0.3, 0.5];
      Work  : Work_Array (0 .. 2) := [others => 0.0];
      Y, Lg : Real_Array (0 .. 2) := [others => 1.0];
      function Gamma (X : Real_Array; Lg : in out Real_Array) return Status
      is (W.Wilson_Ln_Gamma (Tau.Value, 300.0, X, Work, Lg));
      F     : constant Status := Gamma (X, Lg);
      G     : constant Scalar_Result :=
        W.Wilson_Gibbs_Excess (Tau.Value, 300.0, X);
      P     : constant Scalar_Result :=
        V.Bubble_Pressure ([20.0, 50.0, 80.0], X, Gamma'Access, Y);
   begin
      Assert (F.Kind = Success and G.Ok and P.Ok, "ideal success");
      for L of Lg loop
         Assert (abs L < 1.0e-15, "ideal ln gamma");
      end loop;
      Assert (abs G.Value < 1.0e-15, "ideal Gibbs");
      Assert (abs (P.Value - 59.0) <= 1.0e-15 * 59.0, "Raoult pressure");
      Assert (abs (Y (0) + Y (1) + Y (2) - 1.0) < 1.0e-15, "ideal vapor");
   end Ideal_Limit;

   --  Given a permutation of the components, when Wilson runs,
   --  then the activity logarithms have the same permutation.
   procedure Permutation;
   procedure Permutation is
      P        : constant array (0 .. 2) of Natural := [1, 0, 2];
      A, B     : Real_Array (0 .. 8);
      Work     : Work_Array (0 .. 2) := [others => 0.0];
      Out_Data : Real_Array (0 .. 2) := [others => 0.0];
      Base     : constant Model_Result := Eval ([0.2, 0.3, 0.5]);
   begin
      for I in 0 .. 2 loop
         for J in 0 .. 2 loop
            A (I * 3 + J) := Table.Value.A (P (I) * 3 + P (J));
            B (I * 3 + J) := Table.Value.B (P (I) * 3 + P (J));
         end loop;
      end loop;
      declare
         Tau : constant Interaction_Result :=
           New_Interaction (3, View (A), View (B), Empty, Empty);
         F   : constant Status :=
           W.Wilson_Ln_Gamma
             (Tau.Value, 330.0, [0.3, 0.2, 0.5], Work, Out_Data);
      begin
         Assert (F.Kind = Success, "permutation success");
         for I in 0 .. 2 loop
            Assert
              (abs (Out_Data (I) - Base.Lg (P (I))) < 1.0e-15,
               "permuted logarithms");
         end loop;
      end;
   end Permutation;

   --  Given f32 inputs, when both instances run with those exact inputs,
   --  then the f32 result equals the rounded f64 result.
   procedure Rounding;
   procedure Rounding is
      package S32 is new Model_Support (Float);
      package W32 is new Wilson (Float, S32);
      A, B     : Real_Array (0 .. 8);
      A32, B32 : S32.Real_Array (0 .. 8);
      L32      : S32.Real_Array (0 .. 2) := [others => 0.0];
      L64      : Real_Array (0 .. 2) := [others => 0.0];
      Work     : Work_Array (0 .. 2) := [others => 0.0];
      Work32   : S32.Work_Array (0 .. 2) := [others => 0.0];
   begin
      for I in A'Range loop
         A32 (I) := Float (Table.Value.A (I));
         B32 (I) := Float (Table.Value.B (I));
         A (I) := Long_Float (A32 (I));
         B (I) := Long_Float (B32 (I));
      end loop;
      declare
         E32 : constant S32.Values.Real_Array_View :=
           new S32.Real_Array'(1 .. 0 => 0.0);
         T32 : constant S32.Interaction_Result :=
           S32.New_Interaction
             (3, new S32.Real_Array'(A32), new S32.Real_Array'(B32), E32, E32);
         T64 : constant Interaction_Result :=
           New_Interaction (3, View (A), View (B), Empty, Empty);
         F32 : constant Status :=
           W32.Wilson_Ln_Gamma
             (T32.Value, 330.0, [0.25, 0.25, 0.5], Work32, L32);
         F64 : constant Status :=
           W.Wilson_Ln_Gamma (T64.Value, 330.0, [0.25, 0.25, 0.5], Work, L64);
      begin
         Assert
           (F32.Kind = Success and F64.Kind = Success, "rounding success");
         for I in L32'Range loop
            Assert (L32 (I) = Float (L64 (I)), "rounded Wilson logarithm");
         end loop;
      end;
   end Rounding;

   --  Given invalid buffers, when called, then the first input is named.
   procedure Buffer_Checks;
   procedure Buffer_Checks is
      Work            : Work_Array (0 .. 2) := [others => 0.0];
      Out_Data, Spare : Real_Array (0 .. 2) := [others => 0.0];
      function Gamma (X : Real_Array; Lg : in out Real_Array) return Status
      is (W.Wilson_Ln_Gamma (Table.Value, 330.0, X, Work, Lg));
      procedure Expect (F : Status; Name : String);
      procedure Expect (F : Status; Name : String) is
      begin
         Assert
           (F.Kind = Invalid_Input and then F.Name = Name,
            "first invalid input: " & Name);
      end Expect;
      X               : constant Real_Array := [1.0, 1.0, 1.0];
   begin
      Expect
        (W.Wilson_Ln_Gamma
           (Table.Value,
            0.0,
            [-1.0, 1.0, 1.0],
            Work (1 .. 0),
            Out_Data (1 .. 0)),
         "t");
      Expect
        (W.Wilson_Ln_Gamma
           (Table.Value,
            300.0,
            [-1.0, 1.0, 1.0],
            Work (1 .. 0),
            Out_Data (1 .. 0)),
         "x");
      Expect
        (W.Wilson_Ln_Gamma
           (Table.Value, 300.0, X, Work (0 .. 1), Out_Data (1 .. 0)),
         "work");
      Expect
        (W.Wilson_Ln_Gamma (Table.Value, 300.0, X, Work, Out_Data (0 .. 1)),
         "out");
      Expect (W.Wilson_Gibbs_Excess (Table.Value, Ops.NaN_64, X).Fault, "t");
      Expect
        (V.Bubble_Pressure (X, X, Gamma'Access, Out_Data (1 .. 0)).Fault, "y");
      Expect
        (V.Dew_Pressure (X, X, Gamma'Access, Spare (1 .. 0), Out_Data (1 .. 0))
           .Fault,
         "work");
      Expect
        (V.Dew_Pressure (X, X, Gamma'Access, Spare, Out_Data (1 .. 0)).Fault,
         "x");
   end Buffer_Checks;

   procedure Run is
   begin
      Input_Order;
      Round_Trips;
      Callback_Limits;
      Wilson_Properties;
      Ideal_Limit;
      Permutation;
      Rounding;
      Buffer_Checks;
   end Run;
end Vle_Wilson_Tests;
