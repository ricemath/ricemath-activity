with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Replay_Support;
with Ricemath_Activity.Binary;
with Ricemath_Activity.Float_Ops;

package body Binary_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Activity;
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   type Operation is (MG, ME, VG, VE, MD, MS, VD, VS);
   Names : constant array (Operation) of access constant String :=
     [new String'("margules_ln_gamma"),
      new String'("margules_gibbs_excess"),
      new String'("van_laar_ln_gamma"),
      new String'("van_laar_gibbs_excess"),
      new String'("margules_ln_gamma_dx"),
      new String'("margules_stability"),
      new String'("van_laar_ln_gamma_dx"),
      new String'("van_laar_stability")];

   function Load (Path : String) return Table;
   function Load (Path : String) return Table is
      R : constant Read_Result := Read (Path);
   begin
      Assert (R.Ok, Path);
      return R.Value;
   end Load;
   Cases : constant Table := Load ("tests/fixtures/cases.tsv");

   function Parameter (Id, Name : String) return Long_Float;
   function Parameter (Id, Name : String) return Long_Float is
   begin
      for I in 1 .. Row_Count (Cases) loop
         if Field (Cases, I, 1) = Id and then Field (Cases, I, 2) = Name then
            return Parse_Float (Field (Cases, I, 3)).Value;
         end if;
      end loop;
      Assert (False, "missing parameter " & Id & ":" & Name);
      return 0.0;
   end Parameter;

   generic
      type Real is digits <>;
   package Checks is
      procedure Replay (Path : String; Derivatives : Boolean);
      procedure Properties;
      procedure Errors;
      procedure Extremes;
   end Checks;

   package body Checks is
      package B is new Ricemath_Activity.Binary (Real);
      package Ops is new Ricemath_Activity.Float_Ops (Real);
      package R is new Replay_Support (Real);
      use B;
      function Call (Op : Operation; A, C, X : Real) return Pair_Result;
      function Call (Op : Operation; A, C, X : Real) return Pair_Result is
         function Pair (S : Scalar_Result) return Pair_Result;
         function Pair (S : Scalar_Result) return Pair_Result is
         begin
            if S.Ok then
               return (True, Success, 0, 0, [S.Value, 0.0]);
            end if;
            return (False, S.Kind, S.Name_Length, S.Reason_Length, S.Fault);
         end Pair;
      begin
         case Op is
            when MG =>
               return Margules_Ln_Gamma (A, C, X);

            when ME =>
               return Pair (Margules_Gibbs_Excess (A, C, X));

            when VG =>
               return Van_Laar_Ln_Gamma (A, C, X);

            when VE =>
               return Pair (Van_Laar_Gibbs_Excess (A, C, X));

            when MD =>
               return Margules_Ln_Gamma_Dx (A, C, X);

            when MS =>
               return Pair (Margules_Stability (A, C, X));

            when VD =>
               return Van_Laar_Ln_Gamma_Dx (A, C, X);

            when VS =>
               return Pair (Van_Laar_Stability (A, C, X));
         end case;
      end Call;

      procedure Replay (Path : String; Derivatives : Boolean) is
         Rows           : constant Table := Load (Path);
         Counts, Errors : array (Operation) of Natural := [others => 0];
         Expected       : constant array (Operation) of Natural :=
           [88, 44, 80, 40, 38, 38, 35, 35];
         Bad            : constant array (Operation) of Natural :=
           [5, 5, 8, 8, 7, 7, 10, 10];
         procedure Check (I : Positive; Op : Operation);
         procedure Check (I : Positive; Op : Operation) is
            A      : constant Real :=
              Ops.From_F64 (Parameter (Field (Rows, I, 2), "a12"));
            C      : constant Real :=
              Ops.From_F64 (Parameter (Field (Rows, I, 2), "a21"));
            X      : constant Real :=
              Ops.From_F64 (Parse_Float (Field (Rows, I, 4)).Value);
            Got    : constant Pair_Result := Call (Op, A, C, X);
            Error  : constant String := Field (Rows, I, 6);
            Oracle : constant String := Field (Rows, I, 7);
            Split  : constant Natural := Ada.Strings.Fixed.Index (Oracle, ",");
            procedure Value (J : Natural; Text : String);
            procedure Value (J : Natural; Text : String) is
            begin
               Assert
                 (R.Row_Passes
                    (Got.Value (J),
                     Parse_Float (Text).Value,
                     Parse_Float (Field (Rows, I, 9)).Value,
                     Parse_Float (Field (Rows, I, 8)).Value),
                  Path & Positive'Image (I) & Names (Op).all);
            end Value;
         begin
            if Error /= "-" then
               Errors (Op) := Errors (Op) + 1;
               Assert (not Got.Ok, "expected error " & Error);
               if Error = "NoValue" then
                  Assert (Got.Kind = No_Value, Error);
               else
                  Assert (Got.Kind = Invalid_Input, Error);
                  Assert (Error = "InvalidInput:" & Got.Fault.Name, Error);
               end if;
            else
               Counts (Op) := Counts (Op) + 1;
               Assert (Got.Ok, Path & Positive'Image (I));
               if Derivatives and then Split > 0 then
                  Value (0, Oracle (Oracle'First .. Split - 1));
                  Value (1, Oracle (Split + 1 .. Oracle'Last));
               else
                  Value
                    ((if Derivatives
                      then 0
                      else Natural'Value (Field (Rows, I, 5))),
                     Oracle);
               end if;
            end if;
         end Check;
      begin
         for I in 1 .. Row_Count (Rows) loop
            for Op in Operation loop
               if Field (Rows, I, 1) = Names (Op).all then
                  Check (I, Op);
               end if;
            end loop;
         end loop;
         for Op in Operation loop
            if (Op >= MD) = Derivatives then
               Assert (Counts (Op) = Expected (Op), "success count");
               Assert (Errors (Op) = Bad (Op), "error count");
            end if;
         end loop;
      end Replay;

      --  Given valid inputs, when evaluated, then dilution, Gibbs mean,
      --  symmetry, Gibbs-Duhem, stability and single rounding hold.
      package Wide is new Ricemath_Activity.Binary (Long_Float);
      procedure One (A, C, X : Real);
      procedure One (A, C, X : Real) is
         Y  : constant Long_Float := Long_Float (X);
         AA : constant Long_Float := Long_Float (A);
         CC : constant Long_Float := Long_Float (C);
      begin
         for Van in Boolean loop
            declare
               G  : constant Pair_Result :=
                 Call ((if Van then VG else MG), A, C, X);
               D  : constant Pair_Result :=
                 Call ((if Van then VD else MD), A, C, X);
               E  : constant Pair_Result :=
                 Call ((if Van then VE else ME), A, C, X);
               S  : constant Pair_Result :=
                 Call ((if Van then VS else MS), A, C, X);
               WG : constant Wide.Pair_Result :=
                 (if Van
                  then Wide.Van_Laar_Ln_Gamma (AA, CC, Y)
                  else Wide.Margules_Ln_Gamma (AA, CC, Y));
               WD : constant Wide.Pair_Result :=
                 (if Van
                  then Wide.Van_Laar_Ln_Gamma_Dx (AA, CC, Y)
                  else Wide.Margules_Ln_Gamma_Dx (AA, CC, Y));
               WE : constant Wide.Scalar_Result :=
                 (if Van
                  then Wide.Van_Laar_Gibbs_Excess (AA, CC, Y)
                  else Wide.Margules_Gibbs_Excess (AA, CC, Y));
               WS : constant Wide.Scalar_Result :=
                 (if Van
                  then Wide.Van_Laar_Stability (AA, CC, Y)
                  else Wide.Margules_Stability (AA, CC, Y));
            begin
               for J in 0 .. 1 loop
                  Assert (G.Value (J) = Real (WG.Value (J)), "gamma rounds");
                  Assert (D.Value (J) = Real (WD.Value (J)), "dx rounds");
               end loop;
               Assert (E.Value (0) = Real (WE.Value), "energy rounds");
               Assert (S.Value (0) = Real (WS.Value), "stability rounds");
               Assert
                 (abs (Y * WG.Value (0) + (1.0 - Y) * WG.Value (1) - WE.Value)
                  <= 1.0e-15,
                  "Gibbs mean");
               Assert
                 (abs (Y * WD.Value (0) + (1.0 - Y) * WD.Value (1))
                  <= 64.0
                     * 2.0**(-52)
                     * Long_Float'Max
                         (1.0,
                          Long_Float'Max (abs WD.Value (0), abs WD.Value (1))),
                  "Gibbs-Duhem");
               if X = 0.0 then
                  Assert (G.Value (0) = A, "left dilution");
                  Assert (S.Value (0) = 1.0, "endpoint stability");
               elsif X = 1.0 then
                  Assert (G.Value (1) = C, "right dilution");
               end if;
            end;
         end loop;
      end One;

      procedure Properties is
         type Inputs is array (Positive range <>) of Real;
         As : constant Inputs := [0.8, -0.4, 0.0];
         Bs : constant Inputs := [1.7, -1.2, 0.0];
         Xs : constant Inputs := [0.0, 1.0e-30, 0.1, 0.3, 0.5, 0.9, 1.0];

      begin
         for I in As'Range loop
            for X of Xs loop
               One (As (I), Bs (I), X);
               declare
                  L : constant Pair_Result :=
                    Margules_Ln_Gamma (As (I), As (I), X);
                  H : constant Pair_Result :=
                    Margules_Ln_Gamma (As (I), As (I), 1.0 - X);
               begin
                  Assert
                    (abs (L.Value (0) - H.Value (1)) <= 8.0 * Real (R.Epsilon),
                     "symmetry");
               end;
            end loop;
         end loop;
         for Id in 501 .. 505 loop
            declare
               Text : constant String :=
                 Ada.Strings.Fixed.Trim (Integer'Image (Id), Ada.Strings.Both);
               A    : constant Real := Ops.From_F64 (Parameter (Text, "a12"));
               C    : constant Real := Ops.From_F64 (Parameter (Text, "a21"));
            begin
               for X of Xs loop
                  One (A, C, X);
               end loop;
            end;
         end loop;
         declare
            A : constant Real := Ops.From_F64 (Parameter ("504", "a12"));
            D : constant Scalar_Result := Margules_Stability (A, A, 0.5);
         begin
            Assert
              (D.Value < 0.0
               and then abs (D.Value - (1.0 - A / 2.0))
                        <= 8.0 * Real (R.Epsilon),
               "spinodal");
         end;
      end Properties;

      --  Given finite extreme inputs, when a result overflows, then it is
      --  a No_Value error. Stability checks derivatives before rounding.
      procedure Extremes is
         procedure Missing (Got : Pair_Result);
         procedure Missing (Got : Pair_Result) is
         begin
            Assert (not Got.Ok and then Got.Kind = No_Value, "overflow");
            Assert
              (Got.Fault.Reason
               = "the result is not a finite value of the type",
               "result reason");
         end Missing;
         Huge : constant Real := Real'Last;
         S    : constant Scalar_Result := Margules_Stability (Huge, Huge, 0.0);
      begin
         Missing (Call (MD, Huge, Huge, 0.0));
         Missing (Call (VD, Huge, Huge, 0.0));
         if Real'Machine_Mantissa = 24 then
            Assert (S.Ok and then S.Value = 1.0, "wide stability derivative");
         else
            Assert
              (not S.Ok and then S.Kind = No_Value,
               "stability rejects nonfinite wide derivatives");
            Missing (Call (MG, Huge, -Huge, 0.5));
            Missing (Call (VE, Huge, Huge, 0.5));
         end if;
      end Extremes;

      --  Given bad inputs, when called, then the first error and text agree.
      procedure Errors is
         type Inputs is array (Positive range <>) of Real;
         Bad : constant Inputs :=
           [Ops.From_F64 (Ops.NaN_64),
            Ops.From_F64 (Ops.Infinity_64),
            Ops.From_F64 (-Ops.Infinity_64)];
         procedure Check (Op : Operation; A, C, X : Real; Name, Why : String);
         procedure Check (Op : Operation; A, C, X : Real; Name, Why : String)
         is
            Got : constant Pair_Result := Call (Op, A, C, X);
         begin
            Assert (not Got.Ok and then Got.Kind = Invalid_Input, Name);
            Assert (Got.Fault.Name = Name, "input order");
            Assert (Got.Fault.Input_Reason = Why, "reason");
         end Check;
      begin
         for Op in Operation loop
            for V of Bad loop
               Check (Op, V, V, V, "a12", "must be finite");
               Check (Op, 1.0, V, V, "a21", "must be finite");
               Check (Op, 1.0, 2.0, V, "x1", "must be finite");
            end loop;
            for V of Inputs'[-0.1, 1.1] loop
               Check
                 (Op, 1.0, 2.0, V, "x1", "must be between 0 and 1 inclusive");
            end loop;
            if Op in VG | VE | VD | VS then
               for I in 1 .. 4 loop
                  declare
                     A : constant Inputs := [0.0, 1.0, 1.0, -1.0];
                     C : constant Inputs := [1.0, 0.0, -1.0, 1.0];
                  begin
                     Check
                       (Op,
                        A (I),
                        C (I),
                        Bad (1),
                        "a21",
                        "parameters must both be zero or nonzero"
                        & " with the same sign");
                  end;
               end loop;
            end if;
         end loop;
      end Errors;
   end Checks;

   package Small is new Checks (Float);
   package Wide is new Checks (Long_Float);
   procedure Replay_All (T : in out Test);
   procedure Replay_All (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Wide.Replay ("tests/fixtures/values.tsv", False);
      Small.Replay ("tests/fixtures/values_f32.tsv", False);
      Wide.Replay ("tests/data/binary_dx.tsv", True);
      Small.Replay ("tests/data/binary_dx_f32.tsv", True);
   end Replay_All;
   procedure Properties (T : in out Test);
   procedure Properties (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Small.Properties;
      Wide.Properties;
      Small.Errors;
      Wide.Errors;
      Small.Extremes;
      Wide.Extremes;
   end Properties;
   package Caller is new AUnit.Test_Caller (Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("binary fixture replay", Replay_All'Access));
      Result.Add_Test
        (Caller.Create ("binary properties and errors", Properties'Access));
      return Result;
   end Suite;
end Binary_Tests;
