with AUnit.Assertions;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Nrtl;
with Ricemath_Activity.Uniquac;
with Ricemath_Activity.Regular;

package body Model_Properties is
   use AUnit.Assertions;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;
   function Bits32 is new
     Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);
   function Bits64 is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   use Ricemath_Activity;
   type Model is (Nrtl_Form, Regular_Form, Flory_Form, Uniquac_Form);
   generic
      type Real is digits <>;
   package Evaluation is
      package S is new Model_Support (Real);
      package N is new Nrtl (Real, S);
      package U is new Uniquac (Real, S);
      package R is new Regular (Real, S);
      use S;
      A     : constant Real_Array :=
        [0.0, 0.2, -0.1, 0.3, 0.0, 0.05, -0.4, 0.1, 0.0];
      B     : constant Real_Array :=
        [0.0, -200.0, 100.0, -50.0, 0.0, -300.0, 150.0, -80.0, 0.0];
      Alpha : constant Real_Array :=
        [0.0, 0.3, 0.2, 0.3, 0.0, 0.25, 0.2, 0.3, 0.0];
      Ur    : constant Real_Array := [1.2, 1.5, 1.8];
      Uq    : constant Real_Array := [1.1, 1.3, 1.6];
      V     : constant Real_Array := [8.0E-5, 1.1E-4, 5.0E-5];
      D     : constant Real_Array := [18_000.0, 15_000.0, 22_000.0];
      type Result (Last : Natural) is record
         Lg : Real_Array (0 .. Last);
         G  : Real;
      end record;
      procedure Check_Nrtl_Inputs;
      procedure Check_Regular_Inputs;
      procedure Check_Flory_Inputs;
      function Rounded (A : Real_Array) return Real_Array;
      function Eval
        (M         : Model;
         X         : Real_Array;
         Vol       : Real_Array := V;
         Solub     : Real_Array := D;
         Ideal     : Boolean := False;
         Round_F32 : Boolean := False) return Result;
      function Dn
        (M : Model; X : Real_Array; Round_F32 : Boolean := False)
         return Real_Array;
   end Evaluation;

   package body Evaluation is
      function Rounded (A : Real_Array) return Real_Array is
         B : Real_Array := A;
      begin
         for V of B loop
            V := Real (Float (V));
         end loop;
         return B;
      end Rounded;
      function Eval
        (M         : Model;
         X         : Real_Array;
         Vol       : Real_Array := V;
         Solub     : Real_Array := D;
         Ideal     : Boolean := False;
         Round_F32 : Boolean := False) return Result
      is
         function Shape (A : Real_Array; Equal : Real) return Real_Array
         is (if Ideal
             then Real_Array'(A'Range => Equal)
             elsif Round_F32
             then Rounded (A)
             else A);
         Work     : Work_Array (0 .. 5) := [others => 0.0];
         Out_Data : Real_Array (0 .. X'Length - 1) := [others => 0.0];
         Empty    : constant Values.Real_Array_View :=
           new Real_Array'(1 .. 0 => 0.0);
         Tau      : constant Interaction_Result :=
           New_Interaction
             (3,
              (if Ideal
               then Empty
               else new Real_Array'(if Round_F32 then Rounded (A) else A)),
              (if Ideal
               then Empty
               else new Real_Array'(if Round_F32 then Rounded (B) else B)),
              Empty,
              Empty);
      begin
         declare
            Fault : constant Status :=
              (case M is
                 when Uniquac_Form =>
                   U.Uniquac_Ln_Gamma
                     (Shape (Ur, 1.4),
                      Shape (Uq, 1.1),
                      Tau.Value,
                      330.0,
                      X,
                      Work,
                      Out_Data),
                 when Nrtl_Form    =>
                   N.Nrtl_Ln_Gamma
                     (Tau.Value,
                      (if Round_F32 then Rounded (Alpha) else Alpha),
                      330.0,
                      X,
                      Work,
                      Out_Data),
                 when Regular_Form =>
                   R.Regular_Ln_Gamma
                     ((if Round_F32 then Rounded (Vol) else Vol),
                      (if Round_F32 then Rounded (Solub) else Solub),
                      330.0,
                      X,
                      Out_Data),
                 when Flory_Form   =>
                   R.Regular_Flory_Huggins_Ln_Gamma
                     ((if Round_F32 then Rounded (Vol) else Vol),
                      (if Round_F32 then Rounded (Solub) else Solub),
                      330.0,
                      X,
                      Out_Data));
            G     : constant Scalar_Result :=
              (case M is
                 when Uniquac_Form =>
                   U.Uniquac_Gibbs_Excess
                     (Shape (Ur, 1.4), Shape (Uq, 1.1), Tau.Value, 330.0, X),
                 when Nrtl_Form    =>
                   N.Nrtl_Gibbs_Excess
                     (Tau.Value,
                      (if Round_F32 then Rounded (Alpha) else Alpha),
                      330.0,
                      X),
                 when Regular_Form =>
                   R.Regular_Gibbs_Excess
                     ((if Round_F32 then Rounded (Vol) else Vol),
                      (if Round_F32 then Rounded (Solub) else Solub),
                      330.0,
                      X),
                 when Flory_Form   =>
                   R.Regular_Flory_Huggins_Gibbs_Excess
                     ((if Round_F32 then Rounded (Vol) else Vol),
                      (if Round_F32 then Rounded (Solub) else Solub),
                      330.0,
                      X));
         begin
            Assert (Fault.Kind = Success and then G.Ok, "property inputs");
            return (X'Length - 1, Out_Data, G.Value);
         end;
      end Eval;

      function Dn
        (M : Model; X : Real_Array; Round_F32 : Boolean := False)
         return Real_Array
      is
         Empty    : constant Values.Real_Array_View :=
           new Real_Array'(1 .. 0 => 0.0);
         Tau      : constant Interaction_Result :=
           New_Interaction
             (3,
              new Real_Array'(if Round_F32 then Rounded (A) else A),
              new Real_Array'(if Round_F32 then Rounded (B) else B),
              Empty,
              Empty);
         Work     : Work_Array (0 .. 5) := [others => 0.0];
         Out_Data : Real_Array (0 .. 8) := [others => 0.0];
         Fault    : constant Status :=
           (case M is
              when Uniquac_Form =>
                U.Uniquac_Ln_Gamma_Dn
                  ((if Round_F32 then Rounded (Ur) else Ur),
                   (if Round_F32 then Rounded (Uq) else Uq),
                   Tau.Value,
                   330.0,
                   X,
                   Work,
                   Out_Data),
              when Nrtl_Form    =>
                N.Nrtl_Ln_Gamma_Dn
                  (Tau.Value,
                   (if Round_F32 then Rounded (Alpha) else Alpha),
                   330.0,
                   X,
                   Work,
                   Out_Data),
              when Regular_Form =>
                R.Regular_Ln_Gamma_Dn
                  ((if Round_F32 then Rounded (V) else V),
                   (if Round_F32 then Rounded (D) else D),
                   330.0,
                   X,
                   Out_Data),
              when Flory_Form   =>
                R.Regular_Flory_Huggins_Ln_Gamma_Dn
                  ((if Round_F32 then Rounded (V) else V),
                   (if Round_F32 then Rounded (D) else D),
                   330.0,
                   X,
                   Out_Data));
      begin
         Assert (Fault.Kind = Success, "derivative inputs");
         return Out_Data;
      end Dn;
      procedure Expect (Fault : Status; Name, Reason : String);
      procedure Expect (Fault : Status; Name, Reason : String) is
      begin
         Assert (Fault.Kind = Invalid_Input, "expected invalid input " & Name);
         Assert
           (Message (Fault) = "invalid input " & Name & ": " & Reason,
            "error text and order: " & Name);
      end Expect;

      --  Given multiple bad arguments, when checked, then the first error
      --  wins.
      procedure Check_Nrtl_Inputs is
         Empty     : constant Values.Real_Array_View :=
           new Real_Array'(1 .. 0 => 0.0);
         Tau       : constant Interaction_Result :=
           New_Interaction
             (3, new Real_Array'(A), new Real_Array'(B), Empty, Empty);
         Work      : Work_Array (0 .. 5) := [others => 0.0];
         Out_Data  : Real_Array (0 .. 2) := [others => 0.0];
         Bad_Alpha : Real_Array := Alpha;
         Bad       : constant Real := Ops.From_F64 (Ops.NaN_64);
         function Call
           (P : Real_Array;
            T : Real;
            X : Real_Array;
            W : Natural := 6;
            O : Natural := 3) return Status;
         function Call
           (P : Real_Array;
            T : Real;
            X : Real_Array;
            W : Natural := 6;
            O : Natural := 3) return Status is
         begin
            return
              N.Nrtl_Ln_Gamma
                (Tau.Value, P, T, X, Work (0 .. W - 1), Out_Data (0 .. O - 1));
         end Call;
      begin
         Expect
           (Call (Alpha (0 .. 7), 0.0, [-1.0], 0, 0),
            "alpha",
            "has the wrong length");
         Bad_Alpha (1) := -0.1;
         Expect
           (Call (Bad_Alpha, 0.0, [-1.0, 1.0, 1.0], 0, 0),
            "alpha",
            "must be finite and at least 0");
         Bad_Alpha (1) := Bad;
         Expect
           (Call (Bad_Alpha, 300.0, [1.0, 1.0, 1.0]),
            "alpha",
            "must be finite and at least 0");
         Expect
           (Call (Alpha, 0.0, [-1.0, 1.0, 1.0], 0, 0),
            "t",
            "must be finite and greater than 0");
         Expect
           (Call (Alpha, 300.0, [-1.0, 1.0, 1.0], 0, 0),
            "x",
            "must be finite and at least 0");
         Expect
           (Call (Alpha, 300.0, [1.0, 1.0, 1.0], 5, 0),
            "work",
            "is too short");
         Expect
           (Call (Alpha, 300.0, [1.0, 1.0, 1.0], 6, 2),
            "out",
            "has the wrong length");
         Expect
           (N.Nrtl_Gibbs_Excess (Tau.Value, Bad_Alpha, 0.0, [-1.0]).Fault,
            "alpha",
            "must be finite and at least 0");
         Expect
           (N.Nrtl_Gibbs_Excess (Tau.Value, Alpha, Bad, [1.0, 1.0, 1.0]).Fault,
            "t",
            "must be finite and greater than 0");
      end Check_Nrtl_Inputs;

      procedure Check_Regular_Inputs is
         Out_Data : Real_Array (0 .. 2) := [others => 0.0];
         Bad      : constant Real := Ops.From_F64 (Ops.NaN_64);
         Inf      : constant Real := Ops.From_F64 (Ops.Infinity_64);
         function Call
           (Vol, Solub : Real_Array;
            T          : Real;
            X          : Real_Array;
            O          : Natural := 3) return Status;
         function Call
           (Vol, Solub : Real_Array;
            T          : Real;
            X          : Real_Array;
            O          : Natural := 3) return Status is
         begin
            return
              R.Regular_Ln_Gamma (Vol, Solub, T, X, Out_Data (0 .. O - 1));
         end Call;
      begin
         Expect
           (Call ([1 .. 0 => 0.0], [1 .. 0 => 0.0], 0.0, [-1.0]),
            "v",
            "is too short");
         Expect
           (Call ([1.0E-4, 0.0], [1.0, -1.0], 0.0, [-1.0]),
            "v",
            "must be finite and greater than 0");
         Expect
           (Call (V, [10_000.0], 0.0, [-1.0]),
            "delta",
            "has the wrong length");
         for E of Real_Array'[-1.0, Bad] loop
            Expect
              (Call (V, [10_000.0, E, 20_000.0], 0.0, [-1.0]),
               "delta",
               "must be finite and at least 0");
         end loop;
         for T of Real_Array'[0.0, Bad, Inf] loop
            Expect
              (Call (V, D, T, [-1.0], 0),
               "t",
               "must be finite and greater than 0");
         end loop;
         Expect
           (Call (V, D, 300.0, [-1.0, 1.0, 1.0], 0),
            "x",
            "must be finite and at least 0");
         Expect
           (Call (V, D, 300.0, [0.0, 0.0, 0.0]),
            "x",
            "the sum must be finite and greater than 0");
         Expect (Call (V, D, 300.0, [1.0]), "x", "has the wrong length");
         Expect
           (Call (V, D, 300.0, [1.0, Inf, 1.0]),
            "x",
            "must be finite and at least 0");
         Expect
           (Call (V, D, 300.0, [1.0, 1.0, 1.0], 2),
            "out",
            "has the wrong length");
         Expect
           (R.Regular_Gibbs_Excess ([1 .. 0 => 0.0], D, 300.0, [1.0]).Fault,
            "v",
            "is too short");
         Expect
           (R.Regular_Gibbs_Excess
              (V, [-1.0, 1.0, 1.0], 300.0, [1.0, 1.0, 1.0])
              .Fault,
            "delta",
            "must be finite and at least 0");
         Expect
           (R.Regular_Gibbs_Excess (V, D, Inf, [1.0, 1.0, 1.0]).Fault,
            "t",
            "must be finite and greater than 0");
      end Check_Regular_Inputs;

      procedure Check_Flory_Inputs is
         Out_Data : Real_Array (0 .. 2) := [others => 0.0];
         Empty    : constant Values.Real_Array_View :=
           new Real_Array'(1 .. 0 => 0.0);
         Tau      : constant Interaction_Result :=
           New_Interaction (3, Empty, Empty, Empty, Empty);
         W        : Work_Array (0 .. 2) := [others => 0.0];
         Matrix   : Real_Array (0 .. 8) := [others => 1.0];
         F        : constant Status :=
           U.Uniquac_Ln_Gamma_Dn
             ([1.0, 1.0, 1.0],
              [1.0, 1.0, 1.0],
              Tau.Value,
              300.0,
              [0.2, 0.3, 0.5],
              W,
              Matrix);
         Big      : constant Interaction_Result :=
           New_Interaction (Natural'Last, Empty, Empty, Empty, Empty);
      begin
         Assert
           (not Big.Ok and then Big.Kind = Invalid_Input,
            "n whose square overflows is invalid input");
         Assert (F.Kind = Success, "ideal derivative inputs");
         for V of Matrix loop
            Assert (abs Long_Float (V) < 1.0E-15, "ideal derivative");
         end loop;
         Expect
           (R.Regular_Flory_Huggins_Ln_Gamma
              (V, D, -5.0, [1.0, 1.0, 1.0], Out_Data),
            "t",
            "must be finite and greater than 0");
         Expect
           (R.Regular_Flory_Huggins_Ln_Gamma (V, D, 300.0, [1.0], Out_Data),
            "x",
            "has the wrong length");
         Expect
           (R.Regular_Flory_Huggins_Gibbs_Excess ([0.0], [1.0], 300.0, [1.0])
              .Fault,
            "v",
            "must be finite and greater than 0");
         Expect
           (U.Uniquac_Ln_Gamma
              ([1.0], [0.0], Tau.Value, 0.0, [-1.0], W, Out_Data),
            "r",
            "has the wrong length");
         Expect
           (U.Uniquac_Gibbs_Excess
              (Ur, [0.0, 1.0, 1.0], Tau.Value, 0.0, [-1.0])
              .Fault,
            "q",
            "must be finite and greater than 0");
      end Check_Flory_Inputs;
   end Evaluation;

   package Wide is new Evaluation (Long_Float);
   package Small is new Evaluation (Float);
   use Wide.S;
   use type Wide.S.Values.Real_Array;

   --  Given normalized amounts, when evaluated, then gE is the mean of ln
   --  gamma.
   procedure Mean_And_Scale;
   procedure Mean_And_Scale is
      type Samples is array (Positive range <>) of Real_Array (0 .. 2);
      Xs : constant Samples :=
        [[0.2, 0.3, 0.5],
         [0.6, 0.0, 0.4],
         [0.01, 0.98, 0.01],
         [0.5, 0.5, 0.0],
         [0.25, 0.25, 0.5],
         [0.0, 0.0, 1.0]];
   begin
      for M in Model loop
         for X of Xs loop
            declare
               A    : constant Wide.Result := Wide.Eval (M, X);
               B    : constant Wide.Result :=
                 Wide.Eval (M, [2.0 * X (0), 2.0 * X (1), 2.0 * X (2)]);
               Mean : Long_Float := 0.0;
            begin
               for I in X'Range loop
                  Mean := Mean + X (I) * A.Lg (I);
               end loop;
               Assert (abs (Mean - A.G) <= 1.0E-14, "Gibbs mean");
               for I in X'Range loop
                  Assert
                    (Bits64 (A.Lg (I)) = Bits64 (B.Lg (I)), "amount scale");
               end loop;
               Assert (Bits64 (A.G) = Bits64 (B.G), "energy scale");
            end;
         end loop;
      end loop;
   end Mean_And_Scale;

   --  Given interior amounts, when perturbed, then Gibbs-Duhem holds.
   procedure Differences;
   procedure Differences is
      H : constant Long_Float := 1.0E-6;
      type Samples is array (Positive range <>) of Long_Float;
   begin
      for M in Model loop
         for X0 of Samples'[0.1, 0.4, 0.7] loop
            declare
               X   : constant Real_Array :=
                 [X0, 0.6 - X0 / 2.0, 0.4 - X0 / 2.0];
               U   : constant Wide.Result :=
                 Wide.Eval (M, [X (0) + H, X (1) - H / 2.0, X (2) - H / 2.0]);
               L   : constant Wide.Result :=
                 Wide.Eval (M, [X (0) - H, X (1) + H / 2.0, X (2) + H / 2.0]);
               Sum : Long_Float := 0.0;
            begin
               for I in X'Range loop
                  Sum := Sum + X (I) * (U.Lg (I) - L.Lg (I)) / (2.0 * H);
               end loop;
               Assert (abs Sum < 1.0E-8, "ternary Gibbs-Duhem");
            end;
         end loop;
         if M /= Nrtl_Form and then M /= Uniquac_Form then
            for X0 of Samples'[0.2, 0.5, 0.8] loop
               declare
                  U   : constant Wide.Result :=
                    Wide.Eval
                      (M,
                       [X0 + H, 1.0 - X0 - H],
                       Wide.V (0 .. 1),
                       Wide.D (0 .. 1));
                  L   : constant Wide.Result :=
                    Wide.Eval
                      (M,
                       [X0 - H, 1.0 - X0 + H],
                       Wide.V (0 .. 1),
                       Wide.D (0 .. 1));
                  Sum : constant Long_Float :=
                    X0
                    * (U.Lg (0) - L.Lg (0))
                    / (2.0 * H)
                    + (1.0 - X0) * (U.Lg (1) - L.Lg (1)) / (2.0 * H);
               begin
                  Assert (abs Sum < 1.0E-8, "binary Gibbs-Duhem");
               end;
            end loop;
         end if;
      end loop;
   end Differences;

   --  Given the ideal limits, when evaluated, then only the stated terms
   --  remain.
   procedure Limits;
   procedure Limits is
      X       : constant Real_Array := [0.2, 0.5, 0.3];
      Equal_D : constant Real_Array := [17_000.0, 17_000.0, 17_000.0];
      Equal_V : constant Real_Array := [1.0E-4, 1.0E-4, 1.0E-4];
      Ideal   : constant Wide.Result :=
        Wide.Eval (Nrtl_Form, X, Ideal => True);
      Uni     : constant Wide.Result :=
        Wide.Eval (Uniquac_Form, X, Ideal => True);
      Reg     : constant Wide.Result :=
        Wide.Eval (Regular_Form, X, Solub => Equal_D);
      Fh      : constant Wide.Result :=
        Wide.Eval (Flory_Form, X, Solub => Equal_D);
      A       : constant Wide.Result :=
        Wide.Eval (Regular_Form, X, Vol => Equal_V);
      B       : constant Wide.Result :=
        Wide.Eval (Flory_Form, X, Vol => Equal_V);
      Vbar    : Long_Float := 0.0;
      Extra   : Long_Float := 0.0;
   begin
      for I in X'Range loop
         Vbar := Vbar + X (I) * Wide.V (I);
         Assert (abs Uni.Lg (I) < 1.0E-15, "ideal UNIQUAC");
         Assert (abs Ideal.Lg (I) < 1.0E-15, "ideal NRTL");
         Assert (abs Reg.Lg (I) < 1.0E-14, "equal delta");
         Assert (abs (A.Lg (I) - B.Lg (I)) < 1.0E-12, "equal volumes");
      end loop;
      for I in X'Range loop
         declare
            Ratio : constant Long_Float := Wide.V (I) / Vbar;
         begin
            Assert
              (abs (Fh.Lg (I) - ((Wide.S.Wide.Log (Ratio) + 1.0) - Ratio))
               < 1.0E-12,
               "Flory term");
            Extra := Extra + X (I) * Wide.S.Wide.Log (Ratio);
         end;
      end loop;
      Assert (abs Uni.G < 1.0E-15, "ideal UNIQUAC energy");
      Assert (abs (Fh.G - Extra) < 1.0E-12, "Flory energy");
      Assert
        (abs Ideal.G < 1.0E-15 and then abs Reg.G < 1.0E-14, "ideal energies");
      Assert (abs (A.G - B.G) < 1.0E-12, "equal volume energy");
      for M in Model loop
         declare
            Pure : constant Wide.Result := Wide.Eval (M, [1.0, 0.0, 0.0]);
         begin
            Assert
              (abs Pure.Lg (0) < 1.0E-14 and then abs Pure.G < 1.0E-14,
               "pure component");
         end;
      end loop;
   end Limits;

   --  Given derivatives, when compared with differences, then the chain rule
   --  holds.
   procedure Derivatives;
   procedure Derivatives is
      X : constant Real_Array := [0.2, 0.3, 0.5];
      H : constant Long_Float := 1.0E-6;
   begin
      for M in Model loop
         declare
            D      : constant Real_Array := Wide.Dn (M, X);
            Scaled : constant Real_Array := Wide.Dn (M, [0.4, 0.6, 1.0]);
         begin
            Assert (D = Scaled, "derivative amount scale");
            for J in X'Range loop
               declare
                  Up       : Real_Array := X;
                  Down     : Real_Array := X;
                  Row, Col : Long_Float := 0.0;
               begin
                  Up (J) := Up (J) + H;
                  Down (J) := Down (J) - H;
                  declare
                     U : constant Wide.Result := Wide.Eval (M, Up);
                     L : constant Wide.Result := Wide.Eval (M, Down);
                  begin
                     for I in X'Range loop
                        Assert
                          (abs (D (I * 3 + J)
                                - (U.Lg (I) - L.Lg (I)) / (2.0 * H))
                           < 1.0E-6,
                           "central derivative");
                        Assert
                          (abs (D (I * 3 + J) - D (J * 3 + I)) < 1.0E-13,
                           "derivative symmetry");
                        Row := Row + X (I) * D (J * 3 + I);
                        Col := Col + X (I) * D (I * 3 + J);
                     end loop;
                  end;
                  Assert
                    (abs Row < 1.0E-13 and then abs Col < 1.0E-13,
                     "derivative weighted sums");
               end;
            end loop;
         end;
      end loop;
   end Derivatives;

   --  Given f32 inputs, when evaluated in f64,
   --  then rounding gives f32 results.
   procedure Rounding;
   procedure Rounding is
   begin
      for M in Model loop
         declare
            A   : constant Small.Result := Small.Eval (M, [0.25, 0.25, 0.5]);
            B   : constant Wide.Result :=
              Wide.Eval (M, [0.25, 0.25, 0.5], Round_F32 => True);
            D32 : constant Small.S.Real_Array :=
              Small.Dn (M, [0.25, 0.25, 0.5]);
            D64 : constant Real_Array :=
              Wide.Dn (M, [0.25, 0.25, 0.5], Round_F32 => True);
         begin
            for I in A.Lg'Range loop
               Assert
                 (Bits32 (A.Lg (I)) = Bits32 (Float (B.Lg (I))),
                  "rounded activity");
            end loop;
            Assert (Bits32 (A.G) = Bits32 (Float (B.G)), "rounded energy");
            for I in D32'Range loop
               Assert
                 (Bits32 (D32 (I)) = Bits32 (Float (D64 (I))),
                  "rounded derivative");
            end loop;
         end;
      end loop;
   end Rounding;

   procedure Run is
   begin
      Mean_And_Scale;
      Differences;
      Limits;
      Derivatives;
      Rounding;
      Small.Check_Nrtl_Inputs;
      Wide.Check_Nrtl_Inputs;
      Small.Check_Regular_Inputs;
      Wide.Check_Regular_Inputs;
      Small.Check_Flory_Inputs;
      Wide.Check_Flory_Inputs;
   end Run;
end Model_Properties;
