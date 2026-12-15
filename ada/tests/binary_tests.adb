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
   package Calls is
      package B is new Ricemath_Activity.Binary (Real);
      function Call (Op : Operation; A, C, X : Real) return B.Pair_Result;
   end Calls;
   package body Calls is
      use B;
      function Pair (S : Scalar_Result) return Pair_Result;
      function Pair (S : Scalar_Result) return Pair_Result
      is (if S.Ok
          then (True, Success, 0, 0, [S.Value, 0.0])
          else (False, S.Kind, S.Name_Length, S.Reason_Length, S.Fault));
      function Call (Op : Operation; A, C, X : Real) return Pair_Result
      is (case Op is
            when MG => Margules_Ln_Gamma (A, C, X),
            when ME => Pair (Margules_Gibbs_Excess (A, C, X)),
            when VG => Van_Laar_Ln_Gamma (A, C, X),
            when VE => Pair (Van_Laar_Gibbs_Excess (A, C, X)),
            when MD => Margules_Ln_Gamma_Dx (A, C, X),
            when MS => Pair (Margules_Stability (A, C, X)),
            when VD => Van_Laar_Ln_Gamma_Dx (A, C, X),
            when VS => Pair (Van_Laar_Stability (A, C, X)));
   end Calls;
   package W is new Calls (Long_Float);
   generic
      type Real is digits <>;
   package Checks is
      procedure Run;
   end Checks;
   package body Checks is
      package C is new Calls (Real);
      package Ops is new Ricemath_Activity.Float_Ops (Real);
      package R is new Replay_Support (Real);
      use C;
      use B;
      function P (Id, Name : String) return Real;
      function P (Id, Name : String) return Real
      is (Ops.From_F64 (Parameter (Id, Name)));
      type Inputs is array (Positive range <>) of Real;
      Xs : constant Inputs := [0.0, 1.0e-30, 0.1, 0.3, 0.5, 0.7, 0.9, 1.0];
      procedure Replay (Path : String; Dx : Boolean);
      procedure Replay (Path : String; Dx : Boolean) is
         Rows           : constant Table := Load (Path);
         Counts, Errors : array (Operation) of Natural := [others => 0];
         Expected       : constant array (Operation) of Natural :=
           [88, 44, 80, 40, 38, 38, 35, 35];
         Bad            : constant array (Operation) of Natural :=
           [5, 5, 8, 8, 7, 7, 10, 10];
         procedure Row (I : Positive; Op : Operation);
         procedure Row (I : Positive; Op : Operation) is
            function F (J : Positive) return String
            is (Field (Rows, I, J));
            function N (S : String) return Real
            is (Ops.From_F64 (Parse_Float (S).Value));
            G      : constant Pair_Result :=
              Call (Op, P (F (2), "a12"), P (F (2), "a21"), N (F (4)));
            Oracle : constant String := F (7);
            Split  : constant Natural := Ada.Strings.Fixed.Index (Oracle, ",");
            procedure Value (J : Natural; Text : String);
            procedure Value (J : Natural; Text : String) is
            begin
               Assert
                 (R.Row_Passes
                    (G.Value (J),
                     Parse_Float (Text).Value,
                     Parse_Float (F (9)).Value,
                     Parse_Float (F (8)).Value),
                  Path & Positive'Image (I) & Names (Op).all);
            end Value;
         begin
            if F (6) /= "-" then
               Errors (Op) := Errors (Op) + 1;
               Assert (not G.Ok, "expected error");
               Assert
                 ((if F (6) = "NoValue"
                   then G.Kind = No_Value
                   else
                     G.Kind = Invalid_Input
                     and then F (6) = "InvalidInput:" & G.Fault.Name),
                  F (6));
            else
               Counts (Op) := Counts (Op) + 1;
               Assert (G.Ok, Path & Positive'Image (I));
               if Dx and then Split > 0 then
                  Value (0, Oracle (Oracle'First .. Split - 1));
                  Value (1, Oracle (Split + 1 .. Oracle'Last));
               else
                  Value ((if Dx then 0 else Natural'Value (F (5))), Oracle);
               end if;
            end if;
         end Row;
      begin
         for I in 1 .. Row_Count (Rows) loop
            for Op in Operation loop
               if Field (Rows, I, 1) = Names (Op).all then
                  Row (I, Op);
               end if;
            end loop;
         end loop;
         for Op in Operation loop
            if (Op >= MD) = Dx then
               Assert (Counts (Op) = Expected (Op), "success count");
               Assert (Errors (Op) = Bad (Op), "error count");
            end if;
         end loop;
      end Replay;
      --  Given valid inputs, when evaluated, then rounding, dilution, Gibbs
      --  mean, symmetry, Gibbs-Duhem and stability limits hold.
      procedure Properties (A, D, X : Real);
      procedure Properties (A, D, X : Real) is
         Y : constant Long_Float := Long_Float (X);
         type Results is array (Operation) of W.B.Pair;
         V : Results;
      begin
         for Op in Operation loop
            declare
               G : constant Pair_Result := Call (Op, A, D, X);
               H : constant W.B.Pair_Result :=
                 W.Call (Op, Long_Float (A), Long_Float (D), Y);
            begin
               Assert (G.Ok and H.Ok, "valid property input");
               V (Op) := H.Value;
               for J in 0 .. 1 loop
                  Assert (G.Value (J) = Real (H.Value (J)), "round once");
               end loop;
            end;
         end loop;
         for Van in Boolean loop
            declare
               G     : W.B.Pair renames V ((if Van then VG else MG));
               Z     : W.B.Pair renames V ((if Van then VD else MD));
               E     : Long_Float renames V ((if Van then VE else ME)) (0);
               S     : Long_Float renames V ((if Van then VS else MS)) (0);
               Scale : constant Long_Float :=
                 Long_Float'Max (1.0, Long_Float'Max (abs Z (0), abs Z (1)));
            begin
               Assert
                 (abs (Y * G (0) + (1.0 - Y) * G (1) - E) <= 1.0e-15, "mean");
               Assert
                 (abs (Y * Z (0) + (1.0 - Y) * Z (1))
                  <= 64.0 * 2.0**(-52) * Scale,
                  "Duhem");
               if X = 0.0 then
                  Assert (Real (G (0)) = A and S = 1.0, "left endpoint");
               elsif X = 1.0 then
                  Assert (Real (G (1)) = D, "right dilution");
               end if;
            end;
         end loop;
         Assert
           (abs (Margules_Ln_Gamma (A, A, X).Value (0)
                 - Margules_Ln_Gamma (A, A, 1.0 - X).Value (1))
            <= 8.0 * Real (R.Epsilon),
            "symmetry");
      end Properties;
      --  Given invalid inputs, when called, then the first error and text win.
      procedure Errors;
      procedure Errors is
         procedure Invalid (Op : Operation; A, D, X : Real; Name : String);
         procedure Invalid (Op : Operation; A, D, X : Real; Name : String) is
            G : constant Pair_Result := Call (Op, A, D, X);
         begin
            Assert (not G.Ok and then G.Kind = Invalid_Input, "invalid");
            Assert (G.Fault.Name = Name, "error text");
         end Invalid;
         As : constant Inputs := [0.0, 1.0, 1.0, -1.0];
         Bs : constant Inputs := [1.0, 0.0, -1.0, 1.0];
      begin
         for Op in Operation loop
            for V of
              Inputs'
                [Ops.From_F64 (Ops.NaN_64),
                 Ops.From_F64 (Ops.Infinity_64),
                 Ops.From_F64 (-Ops.Infinity_64)]
            loop
               Invalid (Op, V, V, V, "a12");
               Invalid (Op, 1.0, V, V, "a21");
               Invalid (Op, 1.0, 2.0, V, "x1");
            end loop;
            for V of Inputs'[-0.1, 1.1] loop
               Invalid (Op, 1.0, 2.0, V, "x1");
            end loop;
            if Op in VG | VE | VD | VS then
               for I in As'Range loop
                  Invalid
                    (Op, As (I), Bs (I), Ops.From_F64 (Ops.NaN_64), "a21");
               end loop;
            end if;
         end loop;
      end Errors;
      procedure Run is
      begin
         if Real'Machine_Mantissa = 24 then
            Replay ("tests/fixtures/values_f32.tsv", False);
            Replay ("tests/data/binary_dx_f32.tsv", True);
         else
            Replay ("tests/fixtures/values.tsv", False);
            Replay ("tests/data/binary_dx.tsv", True);
         end if;
         for Id in 501 .. 505 loop
            for X of Xs loop
               declare
                  Text : constant String :=
                    Ada.Strings.Fixed.Trim
                      (Integer'Image (Id), Ada.Strings.Both);
               begin
                  Properties (P (Text, "a12"), P (Text, "a21"), X);
               end;
            end loop;
         end loop;
         declare
            A : constant Real := P ("504", "a12");
            S : constant Real := Margules_Stability (A, A, 0.5).Value;
         begin
            Assert
              (S < 0.0 and abs (S - (1.0 - A / 2.0)) <= 8.0 * Real (R.Epsilon),
               "spinodal");
         end;
         Errors;
      end Run;
   end Checks;
   package Small is new Checks (Float);
   package Wide is new Checks (Long_Float);
   procedure All_Checks (T : in out Test);
   procedure All_Checks (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Small.Run;
      Wide.Run;
   end All_Checks;
   package Caller is new AUnit.Test_Caller (Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("binary replay and properties", All_Checks'Access));
      return Result;
   end Suite;
end Binary_Tests;
