with AUnit.Assertions;
with Model_Properties;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Replay_Support;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Nrtl;
with Ricemath_Activity.Uniquac;
with Ricemath_Activity.Regular;
with Ricemath_Activity.Vle;
with Ricemath_Activity.Wilson;

package body Model_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Activity;
   use Ada.Strings.Unbounded;

   Cases : constant Table := Read ("tests/fixtures/cases.tsv").Value;

   --  The text of a field of a case; a dash when the case has no such field.
   function Case_Text (Id, Name : String) return String;
   function Case_Text (Id, Name : String) return String is
   begin
      for I in 1 .. Row_Count (Cases) loop
         if Field (Cases, I, 1) = Id and then Field (Cases, I, 2) = Name then
            return Field (Cases, I, 3);
         end if;
      end loop;
      return "-";
   end Case_Text;

   function Split_Count (Text : String) return Natural
   is (if Text = "-" or else Text = ""
       then 0
       else 1 + Ada.Strings.Fixed.Count (Text, ","));

   generic
      type Real is digits <>;
   package Checks is
      procedure Run;
   end Checks;

   package body Checks is
      package Support is new Model_Support (Real);
      package Nrtl_Model is new Nrtl (Real, Support);
      package U is new Uniquac (Real, Support);
      package Regular_Model is new Regular (Real, Support);
      package R is new Replay_Support (Real);
      package Wilson_Model is new Wilson (Real, Support);
      package Vle_Model is new Vle (Real, Support);
      use Support;
      use Nrtl_Model;
      use Regular_Model;

      type Out_Row is record
         Kind : Status_Kind;
         Name : Unbounded_String;
         Data : Support.Values.Real_Array_View;
      end record;

      function View (A : Real_Array) return Support.Values.Real_Array_View
      is (new Real_Array'(A));

      function Parse_Array (Text : String) return Real_Array;
      function Parse_Array (Text : String) return Real_Array is
         Result : Real_Array (0 .. Split_Count (Text) - 1);
         First  : Positive := Text'First;
         Slot   : Natural := 0;
      begin
         for I in Text'Range loop
            if I = Text'Last or else Text (I) = ',' then
               declare
                  Last : constant Natural :=
                    (if Text (I) = ',' then I - 1 else I);
               begin
                  Result (Slot) :=
                    Ops.From_F64 (Parse_Float (Text (First .. Last)).Value);
                  Slot := Slot + 1;
                  First := I + 1;
               end;
            end if;
         end loop;
         return Result;
      end Parse_Array;

      --  Keep oracle values in f64 even when the tested result is Float.
      function Oracle_Array (Text : String) return Float_64.Real_Array;
      function Oracle_Array (Text : String) return Float_64.Real_Array is
         Result : Float_64.Real_Array (0 .. Split_Count (Text) - 1);
         First  : Positive := Text'First;
         Slot   : Natural := 0;
      begin
         for I in Text'Range loop
            if I = Text'Last or else Text (I) = ',' then
               declare
                  Last : constant Natural :=
                    (if Text (I) = ',' then I - 1 else I);
               begin
                  Result (Slot) := Parse_Float (Text (First .. Last)).Value;
                  Slot := Slot + 1;
                  First := I + 1;
               end;
            end if;
         end loop;
         return Result;
      end Oracle_Array;

      function Table_Of (Id, Name : String) return Real_Array
      is (if Case_Text (Id, Name) = "-"
          then Real_Array'(1 .. 0 => 0.0)
          else Parse_Array (Case_Text (Id, Name)));

      function Override (Id, Name : String; Default : Integer) return Integer
      is (if Case_Text (Id, Name) = "-"
          then Default
          else Integer (Parse_Float (Case_Text (Id, Name)).Value));

      function Out_Of (S : Status; Data : Real_Array) return Out_Row
      is (S.Kind,
          To_Unbounded_String (if S.Kind = Invalid_Input then S.Name else ""),
          View (Data));

      function Scalar_Out (V : Scalar_Result) return Out_Row
      is (if V.Ok
          then Out_Of (Good, [V.Value])
          else Out_Of (V.Fault, Real_Array'(1 .. 0 => 0.0)));

      function Mutate (A : Real_Array; Mut : String) return Real_Array;
      function Mutate (A : Real_Array; Mut : String) return Real_Array is
         Result : Real_Array := A;
      begin
         if Mut = "alpha_short" then
            return A (A'First .. A'Last - 1);
         elsif Mut = "alpha_negative" then
            Result (Result'First + 1) := -1.0;
         elsif Mut = "alpha_nan" then
            Result (Result'First + 1) := Ops.From_F64 (Ops.NaN_64);
         end if;
         return Result;
      end Mutate;

      function Run_Mixture
        (Fn, Id : String; T : Real; X : Real_Array; Mut : String)
         return Out_Row;
      function Run_Mixture
        (Fn, Id : String; T : Real; X : Real_Array; Mut : String)
         return Out_Row
      is
         Dn    : constant Boolean := Fn (Fn'Last - 1 .. Fn'Last) = "dn";
         N     : constant Natural := Override (Id, "n", 0);
         Made  : constant Interaction_Result :=
           New_Interaction
             (N,
              View (Table_Of (Id, "a")),
              View (Table_Of (Id, "b")),
              View (Table_Of (Id, "e")),
              View (Table_Of (Id, "f")));
         Uniq  : constant Boolean := Fn (Fn'First) = 'u';
         Wils  : constant Boolean := Fn (Fn'First) = 'w';
         Vol  : constant Real_Array := Table_Of (Id, "r");
         Area  : constant Real_Array := Table_Of (Id, "q");
         Alpha : constant Real_Array := Mutate (Table_Of (Id, "alpha"), Mut);
         Wlen  : constant Natural :=
           Override
             (Id,
              "work",
              (if Mut = "work"
                then 0
                else (if Uniq or Wils then N else 2 * N)));
         Olen  : constant Natural :=
           Override
             (Id,
              "out",
              (if Dn then N * N else N) - (if Mut = "out" then 1 else 0));
         Work  : Work_Array (0 .. Wlen - 1) := [others => 0.0];
         Data  : Real_Array (0 .. Olen - 1) := [others => 0.0];
      begin
         if not Made.Ok then
            return Out_Of (Made.Fault, Data);
         elsif Fn = "uniquac_gibbs_excess" then
            return
              Scalar_Out
                (U.Uniquac_Gibbs_Excess (Vol, Area, Made.Value, T, X));
         elsif Fn = "nrtl_gibbs_excess" then
            return Scalar_Out (Nrtl_Gibbs_Excess (Made.Value, Alpha, T, X));
         elsif Fn = "wilson_gibbs_excess" then
            return Scalar_Out
                (Wilson_Model.Wilson_Gibbs_Excess (Made.Value, T, X));
         end if;
         declare
            S : constant Status :=
              (if Wils
               then
                 Wilson_Model.Wilson_Ln_Gamma (Made.Value, T, X, Work, Data)
               elsif Uniq
               then
                 (if Dn
                  then
                    U.Uniquac_Ln_Gamma_Dn
                      (Vol, Area, Made.Value, T, X, Work, Data)
                  else
                    U.Uniquac_Ln_Gamma
                      (Vol, Area, Made.Value, T, X, Work, Data))
               elsif Dn
               then Nrtl_Ln_Gamma_Dn (Made.Value, Alpha, T, X, Work, Data)
               else Nrtl_Ln_Gamma (Made.Value, Alpha, T, X, Work, Data));
         begin
            return Out_Of (S, Data);
         end;
      end Run_Mixture;

      --  Bubble and dew rows: the model is Wilson; the value is p, then
      --  the vapor (bubble) or liquid (dew) fractions.
      function Run_Vle
        (Fn, Id : String; T : Real; Z : Real_Array) return Out_Row;
      function Run_Vle
        (Fn, Id : String; T : Real; Z : Real_Array) return Out_Row
      is
         N     : constant Natural := Override (Id, "n", 0);
         Made  : constant Interaction_Result :=
           New_Interaction
             (N,
              View (Table_Of (Id, "a")),
              View (Table_Of (Id, "b")),
              View (Table_Of (Id, "e")),
              View (Table_Of (Id, "f")));
         Psat  : constant Real_Array := Table_Of (Id, "psat");
         Inner : Work_Array (0 .. N - 1) := [others => 0.0];
         Data  : Real_Array (0 .. Override (Id, "out", N) - 1) :=
           [others => 0.0];
         Spare : Real_Array (0 .. Override (Id, "work", N) - 1) :=
           [others => 0.0];
         function Gamma (X : Real_Array; Lg : in out Real_Array) return Status
         is (Wilson_Model.Wilson_Ln_Gamma (Made.Value, T, X, Inner, Lg));
      begin
         if not Made.Ok then
            return Out_Of (Made.Fault, Data);
         end if;
         declare
            P    : constant Scalar_Result :=
              (if Fn (Fn'First) = 'd'
               then Vle_Model.Dew_Pressure (Psat, Z, Gamma'Access, Spare, Data)
               else Vle_Model.Bubble_Pressure (Psat, Z, Gamma'Access, Data));
            Full : Real_Array (0 .. Data'Length) := [others => 0.0];
         begin
            if not P.Ok then
               return Out_Of (P.Fault, Data);
            end if;
            Full (0) := P.Value;
            Full (1 .. Data'Length) := Data;
            return Out_Of (Good, Full);
         end;
      end Run_Vle;

      function Run_Regular
        (Fn, Id : String; T : Real; X : Real_Array; Mut : String)
         return Out_Row;
      function Run_Regular
        (Fn, Id : String; T : Real; X : Real_Array; Mut : String)
         return Out_Row
      is
         Dn    : constant Boolean := Fn (Fn'Last - 1 .. Fn'Last) = "dn";
         Flory : constant Boolean := Ada.Strings.Fixed.Index (Fn, "flory") > 0;
         Bad   : constant Real := Ops.From_F64 (Ops.NaN_64);
         V     : Real_Array := Table_Of (Id, "v");
         D     : Real_Array := Table_Of (Id, "delta");
         Xs    : Real_Array := X;
         Ts    : Real := T;
         N     : constant Natural := V'Length;
         Olen  : constant Natural :=
           Override
             (Id, "out", (if Mut = "out" then 0 elsif Dn then N * N else N));
         Data  : Real_Array (0 .. Olen - 1) := [others => 0.0];
      begin
         if Mut = "v" then
            V (V'First) := Bad;
         elsif Mut = "delta" then
            D (D'First) := Bad;
         elsif Mut = "t" then
            Ts := Bad;
         elsif Mut = "x" then
            Xs (Xs'First) := Bad;
         end if;
         if Ada.Strings.Fixed.Index (Fn, "gibbs") > 0 then
            return
              Scalar_Out
                ((if Flory
                  then Regular_Flory_Huggins_Gibbs_Excess (V, D, Ts, Xs)
                  else Regular_Gibbs_Excess (V, D, Ts, Xs)));
         end if;
         declare
            S : constant Status :=
              (if Dn and Flory
               then Regular_Flory_Huggins_Ln_Gamma_Dn (V, D, Ts, Xs, Data)
               elsif Dn
               then Regular_Ln_Gamma_Dn (V, D, Ts, Xs, Data)
               elsif Flory
               then Regular_Flory_Huggins_Ln_Gamma (V, D, Ts, Xs, Data)
               else Regular_Ln_Gamma (V, D, Ts, Xs, Data));
         begin
            return Out_Of (S, Data);
         end;
      end Run_Regular;

      --  Given each successful derivative row, when amounts double,
      --  then the matrix is unchanged and its weighted sums vanish.
      procedure Derivative_Properties
        (Fn, Id : String; T : Real; X : Real_Array; Got : Out_Row);
      procedure Derivative_Properties
        (Fn, Id : String; T : Real; X : Real_Array; Got : Out_Row)
      is
         Scaled : Real_Array := X;
         N      : constant Natural := X'Length;
         Sum    : Long_Float := 0.0;
         Max    : Long_Float := 0.0;
      begin
         for V of Scaled loop
            Sum := Sum + Long_Float (V);
            V := 2.0 * V;
         end loop;
         for V of Got.Data.all loop
            Max := Long_Float'Max (Max, abs Long_Float (V));
         end loop;
         declare
            Other : constant Out_Row :=
              (if Fn (Fn'First) in 'n' | 'u'
               then Run_Mixture (Fn, Id, T, Scaled, "-")
               else Run_Regular (Fn, Id, T, Scaled, "-"));
            Bound : constant Long_Float :=
              256.0 * Long_Float (Real'Model_Epsilon) * Max;
         begin
            Assert (Other.Kind = Success, "scaled derivative input");
            for I in 0 .. N - 1 loop
               declare
                  Row, Col : Long_Float := 0.0;
               begin
                  for J in 0 .. N - 1 loop
                     declare
                        A  : constant Long_Float :=
                          Long_Float (Got.Data (I * N + J));
                        B  : constant Long_Float :=
                          Long_Float (Got.Data (J * N + I));
                        Xn : constant Long_Float :=
                          Long_Float (X (X'First + J)) / Sum;
                     begin
                        Assert
                          (Got.Data (I * N + J) = Other.Data (I * N + J),
                           "derivative scale");
                        Assert (abs (A - B) <= Bound, "derivative symmetry");
                        Row := Row + Xn * A;
                        Col := Col + Xn * B;
                     end;
                  end loop;
                  Assert
                    (abs Row <= Bound and then abs Col <= Bound,
                     "derivative weighted sums");
               end;
            end loop;
         end;
      end Derivative_Properties;

      --  Replays the rows of one function; returns (rows, error rows).
      procedure Replay
        (Rows, Fn : String; Dn : Boolean; Want_Rows, Want_Errors : Natural);
      procedure Replay
        (Rows, Fn : String; Dn : Boolean; Want_Rows, Want_Errors : Natural)
      is
         Table  : constant Fixture_Reader.Table := Read (Rows).Value;
         Seen   : Natural := 0;
         Errors : Natural := 0;
      begin
         for I in 1 .. Row_Count (Table) loop
            if Field (Table, I, 1) = Fn then
               declare
                  function F (J : Positive) return String
                  is (Field (Table, I, J));
                  Id     : constant String := F (2);
                  Mut    : constant String := (if Dn then F (5) else "-");
                  Xs     : constant Real_Array :=
                    (if F (4) = "-"
                     then Real_Array'(1 .. 0 => 0.0)
                     else Parse_Array (F (4)));
                  T      : constant Real :=
                    Ops.From_F64 (Parse_Float (F (3)).Value);
                  Got    : constant Out_Row :=
                    (if Fn (Fn'First) in 'n' | 'u' | 'w'
                     then Run_Mixture (Fn, Id, T, Xs, Mut)
                     elsif Fn (Fn'First) in 'b' | 'd'
                     then Run_Vle (Fn, Id, T, Xs)
                     else Run_Regular (Fn, Id, T, Xs, Mut));
                  Want  : constant String := F (6);
                  Prefix : constant String := "InvalidInput:";
               begin
                  Seen := Seen + 1;
                  if Want /= "-" then
                     Errors := Errors + 1;
                     Assert
                       ((if Want = "NoValue"
                         then Got.Kind = No_Value
                         else
                           Got.Kind = Invalid_Input
                           and then Want = Prefix & To_String (Got.Name)),
                        Fn & " row" & Positive'Image (I) & ": " & Want);
                  else
                     Assert (Got.Kind = Success, Fn & " row" & I'Image);
                     if Dn then
                        Derivative_Properties (Fn, Id, T, Xs, Got);
                     end if;
                     declare
                        Oracle : constant Float_64.Real_Array :=
                          Oracle_Array (F (7));
                        Scale  : constant Long_Float :=
                          Parse_Float (F (8)).Value;
                        K      : constant Long_Float :=
                          Parse_Float (F (9)).Value;
                        Index  : constant Natural :=
                          (if Dn then 0 else Natural'Value (F (5)));
                     begin
                        for J in Oracle'Range loop
                           Assert
                             (R.Row_Passes
                                (Got.Data (Index + J),
                                 Long_Float (Oracle (J)),
                                 K,
                                 Scale),
                              Fn & " row" & I'Image & " value" & J'Image);
                        end loop;
                     end;
                  end if;
               end;
            end if;
         end loop;
         Assert (Seen = Want_Rows, Fn & ": row count" & Seen'Image);
         Assert (Errors = Want_Errors, Fn & ": error rows" & Errors'Image);
      end Replay;

      procedure Run is
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32" else "");
         Path   : constant String := "tests/fixtures/values" & Suffix & ".tsv";
         Data   : constant String := "tests/data/";
      begin
         Replay (Path, "wilson_ln_gamma", False, 237, 19);
         Replay (Path, "wilson_gibbs_excess", False, 111, 17);
         Replay
           (Path,
            "bubble_pressure",
            False,
            (if Suffix = "" then 113 else 109),
            (if Suffix = "" then 7 else 9));
         Replay
           (Path,
            "dew_pressure",
            False,
            (if Suffix = "" then 114 else 110),
            (if Suffix = "" then 8 else 10));
         Replay (Path, "uniquac_ln_gamma", False, 269, 23);
         Replay (Path, "uniquac_gibbs_excess", False, 129, 21);
         Replay
           (Data & "uniquac_dn" & Suffix & ".tsv",
            "uniquac_ln_gamma_dn",
            True,
            18,
            7);
         Replay (Path, "nrtl_ln_gamma", False, 286, 22);
         Replay (Path, "nrtl_gibbs_excess", False, 136, 19);
         Replay (Path, "regular_ln_gamma", False, 152, 14);
         Replay (Path, "regular_gibbs_excess", False, 74, 13);
         Replay (Path, "regular_flory_huggins_ln_gamma", False, 152, 14);
         Replay (Path, "regular_flory_huggins_gibbs_excess", False, 74, 13);
         Replay
           (Data & "nrtl_dn" & Suffix & ".tsv",
            "nrtl_ln_gamma_dn",
            True,
            21,
            8);
         Replay
           (Data & "regular_dn" & Suffix & ".tsv",
            "regular_ln_gamma_dn",
            True,
            14,
            5);
         Replay
           (Data & "regular_dn" & Suffix & ".tsv",
            "regular_flory_huggins_ln_gamma_dn",
            True,
            14,
            5);
      end Run;
   end Checks;

   package Small is new Checks (Float);
   package Wide is new Checks (Long_Float);

   procedure Run is
   begin
      Small.Run;
      Wide.Run;
      Model_Properties.Run;
   end Run;
end Model_Tests;
