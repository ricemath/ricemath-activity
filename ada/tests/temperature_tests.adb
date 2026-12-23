with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Replay_Support;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Temperature;
with Ricemath_Activity.Wilson;

package body Temperature_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Activity;

   Cases : constant Table := Read ("tests/fixtures/cases.tsv").Value;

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
      package Temp is new Temperature (Real, Support);
      package W is new Wilson (Real, Support);
      package R is new Replay_Support (Real);
      use Support;
      use Temp;

      function View (A : Real_Array) return Values.Real_Array_View
      is (new Real_Array'(A));

      --  The comma separated numbers of a text, in f64.
      function Numbers (Text : String) return Float_64.Real_Array;
      function Numbers (Text : String) return Float_64.Real_Array is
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
      end Numbers;

      function Typed (Text : String) return Real_Array;
      function Typed (Text : String) return Real_Array is
         Raw    : constant Float_64.Real_Array :=
           (if Text = "-"
            then Float_64.Real_Array'(1 .. 0 => 0.0)
            else Numbers (Text));
         Result : Real_Array (0 .. Raw'Length - 1);
      begin
         for I in Result'Range loop
            Result (I) := Real (Raw (Raw'First + I));
         end loop;
         return Result;
      end Typed;

      function Scaled (A : Real_Array) return Real_Array;
      function Scaled (A : Real_Array) return Real_Array is
         Result : Real_Array := A;
      begin
         for V of Result loop
            V := Real (Long_Float (V) / 1024.0);
         end loop;
         return Result;
      end Scaled;

      --  Replays the rows of one function; returns the number of rows.
      procedure Replay (Path, Fn : String; Want_Rows : Natural);
      procedure Replay (Path, Fn : String; Want_Rows : Natural) is
         Rows : constant Table := Read (Path).Value;
         Seen : Natural := 0;
      begin
         for I in 1 .. Row_Count (Rows) loop
            if Field (Rows, I, 1) = Fn then
               declare
                  Id     : constant String := Field (Rows, I, 2);
                  T      : constant Real :=
                    Real (Parse_Float (Field (Rows, I, 3)).Value);
                  X      : constant Real_Array := Typed (Field (Rows, I, 4));
                  N      : constant Natural := X'Length;
                  Oracle : constant Float_64.Real_Array :=
                    Numbers (Field (Rows, I, 5));
                  Scale  : constant Long_Float :=
                    Parse_Float (Field (Rows, I, 6)).Value;
                  K      : constant Long_Float :=
                    Parse_Float (Field (Rows, I, 7)).Value;
                  Made   : constant Interaction_Result :=
                    New_Interaction
                      (N,
                       View (Typed (Case_Text (Id, "a"))),
                       View (Typed (Case_Text (Id, "b"))),
                       View (Typed (Case_Text (Id, "e"))),
                       View (Typed (Case_Text (Id, "f"))));
                  Alpha  : constant Real_Array :=
                    Typed (Case_Text (Id, "alpha"));
                  Dalpha : constant Real_Array := Scaled (Alpha);
                  Vol    : constant Real_Array := Typed (Case_Text (Id, "r"));
                  Area   : constant Real_Array := Typed (Case_Text (Id, "q"));
                  Work   : Work_Array (0 .. 4 * N - 1) := [others => 0.0];
                  Data   : Real_Array (0 .. N * N - 1) := [others => 0.0];
                  Got    : Real_Array (0 .. Oracle'Length - 1) :=
                    [others => 0.0];
                  S      : Status := Good;
                  Scalar : Scalar_Result := (True, Success, 0, 0, 0.0);
               begin
                  Assert (Made.Ok, Fn & ": interaction table");
                  declare
                     Out_N : Real_Array (0 .. N - 1) := [others => 0.0];
                  begin
                     if Fn = "wilson_ln_gamma_dn" then
                        S :=
                          W.Wilson_Ln_Gamma_Dn
                            (Made.Value, T, X, Work (0 .. N - 1), Data);
                        Got := Data;
                     elsif Fn = "wilson_ln_gamma_dt" then
                        S :=
                          Wilson_Ln_Gamma_Dt
                            (Made.Value, T, X, Work (0 .. 2 * N - 1), Out_N);
                        Got := Out_N;
                     elsif Fn = "nrtl_ln_gamma_dt" then
                        S :=
                          Nrtl_Ln_Gamma_Dt
                            (Made.Value, Alpha, Dalpha, T, X, Work, Out_N);
                        Got := Out_N;
                     elsif Fn = "uniquac_ln_gamma_dt" then
                        S :=
                          Uniquac_Ln_Gamma_Dt
                            (Vol,
                             Area,
                             Made.Value,
                             T,
                             X,
                             Work (0 .. 2 * N - 1),
                             Out_N);
                        Got := Out_N;
                     else
                        if Fn = "wilson_excess_enthalpy" then
                           Scalar :=
                             Wilson_Excess_Enthalpy
                               (Made.Value, T, X, Work (0 .. 2 * N - 1));
                        elsif Fn = "nrtl_excess_enthalpy" then
                           Scalar :=
                             Nrtl_Excess_Enthalpy
                               (Made.Value, Alpha, Dalpha, T, X, Work);
                        else
                           Scalar :=
                             Uniquac_Excess_Enthalpy
                               (Vol,
                                Area,
                                Made.Value,
                                T,
                                X,
                                Work (0 .. 2 * N - 1));
                        end if;
                        Assert (Scalar.Ok, Fn & " row" & I'Image);
                        Got (0) := Scalar.Value;
                     end if;
                  end;
                  Assert (S.Kind = Success, Fn & " row" & I'Image);
                  for J in Oracle'Range loop
                     Assert
                       (R.Row_Passes
                          (Got (Got'First + J),
                           Long_Float (Oracle (J)),
                           K,
                           Scale),
                        Fn & " row" & I'Image & " value" & J'Image);
                  end loop;
                  Seen := Seen + 1;
               end;
            end if;
         end loop;
         Assert (Seen = Want_Rows, Fn & ": row count" & Seen'Image);
      end Replay;

      --  Given an invalid input, when each function runs, then it gives the
      --  Invalid_Input error that names the input.
      procedure Invalid_Inputs;
      procedure Invalid_Inputs is
         Zero  : constant Real_Array := [0.0, 0.0, 0.0, 0.0];
         Ones  : constant Real_Array := [1.0, 1.0];
         Made  : constant Interaction_Result :=
           New_Interaction
             (2,
              View (Zero),
              View ([1 .. 0 => 0.0]),
              View ([1 .. 0 => 0.0]),
              View ([1 .. 0 => 0.0]));
         Work  : Work_Array (0 .. 7) := [others => 0.0];
         Short : Work_Array (0 .. 2) := [others => 0.0];
         Two   : Real_Array (0 .. 1) := [others => 0.0];
         One   : Real_Array (0 .. 0) := [others => 0.0];
         Four  : Real_Array (0 .. 3) := [others => 0.0];

         function Names (F : Status; Name : String) return Boolean
         is (F.Kind = Invalid_Input and then F.Name = Name);
         function Names (F : Scalar_Result; Name : String) return Boolean
         is (not F.Ok
             and then F.Kind = Invalid_Input
             and then F.Fault.Name = Name);
      begin
         Assert (Made.Ok, "table");
         Assert
           (Names (Wilson_Ln_Gamma_Dt (Made.Value, 0.0, Ones, Work, Two), "t"),
            "wilson dt t");
         Assert
           (Names
              (Wilson_Excess_Enthalpy (Made.Value, 300.0, [1.0], Work), "x"),
            "wilson enthalpy x");
         Assert
           (Names
              (Wilson_Ln_Gamma_Dt (Made.Value, 300.0, Ones, Short, Two),
               "work"),
            "wilson dt work");
         Assert
           (Names
              (Wilson_Ln_Gamma_Dt (Made.Value, 300.0, Ones, Work, One), "out"),
            "wilson dt out");
         Assert
           (Names
              (W.Wilson_Ln_Gamma_Dn (Made.Value, -1.0, Ones, Work, Four), "t"),
            "wilson dn t");
         Assert
           (Names
              (W.Wilson_Ln_Gamma_Dn (Made.Value, 300.0, Ones, Work, Two),
               "out"),
            "wilson dn out");
         Assert
           (Names
              (Nrtl_Ln_Gamma_Dt
                 (Made.Value,
                  [-1.0, 0.0, 0.0, 0.0],
                  Zero,
                  300.0,
                  Ones,
                  Work,
                  Two),
               "alpha"),
            "nrtl dt alpha");
         Assert
           (Names
              (Nrtl_Ln_Gamma_Dt
                 (Made.Value, Zero, [1 .. 1 => 0.0], 300.0, Ones, Work, Two),
               "alpha_dt"),
            "nrtl dt alpha_dt");
         Assert
           (Names
              (Nrtl_Excess_Enthalpy
                 (Made.Value, Zero, Zero, 300.0, [-1.0, 1.0], Work),
               "x"),
            "nrtl enthalpy x");
         Assert
           (Names
              (Uniquac_Ln_Gamma_Dt
                 ([0.0, 1.0], Ones, Made.Value, 300.0, Ones, Work, Two),
               "r"),
            "uniquac dt r");
         Assert
           (Names
              (Uniquac_Excess_Enthalpy
                 (Ones, Ones, Made.Value, Real'Safe_Last, [0.0, 0.0], Work),
               "x"),
            "uniquac enthalpy x");
      end Invalid_Inputs;

      procedure Run is
         Dt : constant String := "tests/data/derivatives_t.tsv";
         Dn : constant String := "tests/data/derivatives_n.tsv";
      begin
         Replay (Dt, "wilson_ln_gamma_dt", 10);
         Replay (Dt, "wilson_excess_enthalpy", 10);
         Replay (Dt, "nrtl_ln_gamma_dt", 10);
         Replay (Dt, "nrtl_excess_enthalpy", 10);
         Replay (Dt, "uniquac_ln_gamma_dt", 10);
         Replay (Dt, "uniquac_excess_enthalpy", 10);
         Replay (Dn, "wilson_ln_gamma_dn", 10);
         Invalid_Inputs;
      end Run;
   end Checks;

   package Check_Float is new Checks (Float);
   package Check_Long is new Checks (Long_Float);

   procedure Run is
   begin
      Check_Float.Run;
      Check_Long.Run;
   end Run;
end Temperature_Tests;
