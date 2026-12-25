with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Replay_Support;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Unifac_Derivatives;
with Ricemath_Activity.Unifac_Support;

package body Unifac_Derivative_Tests is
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
      package Sup is new Unifac_Support (Real, Support);
      package Der is new Unifac_Derivatives (Real, Support);
      package R is new Replay_Support (Real);
      use Support;
      use Der;

      function View (A : Real_Array) return Values.Real_Array_View
      is (new Real_Array'(A));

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

      function Indices (Text : String) return Values.Index_Array_View;
      function Indices (Text : String) return Values.Index_Array_View is
         Raw    : constant Float_64.Real_Array := Numbers (Text);
         Result : constant Values.Index_Array_View :=
           new Values.Index_Array (0 .. Raw'Length - 1);
         Plain  : Values.Index_Array (0 .. Raw'Length - 1);
      begin
         for I in Plain'Range loop
            Plain (I) := Natural (Raw (Raw'First + I));
         end loop;
         return new Values.Index_Array'(Plain);
      end Indices;

      --  Calls the function Fn for one case; Got gets its values.
      function Call
        (Fn     : String;
         G      : Values.Groups;
         P      : Values.Interaction;
         T      : Real;
         X      : Real_Array;
         Got    : in out Real_Array) return Status;
      function Call
        (Fn     : String;
         G      : Values.Groups;
         P      : Values.Interaction;
         T      : Real;
         X      : Real_Array;
         Got    : in out Real_Array) return Status
      is
         Work : Work_Array (0 .. 7 * G.R'Length - 1) := [others => 0.0];
         S    : Scalar_Result;
      begin
         if Fn = "unifac_ln_gamma_dt" then
            return Unifac_Ln_Gamma_Dt (G, P, T, X, Work, Got);
         elsif Fn = "unifac_dortmund_ln_gamma_dt" then
            return Dortmund_Ln_Gamma_Dt (G, P, T, X, Work, Got);
         elsif Fn = "unifac_ln_gamma_dn" then
            return Unifac_Ln_Gamma_Dn (G, P, T, X, Work, Got);
         elsif Fn = "unifac_dortmund_ln_gamma_dn" then
            return Dortmund_Ln_Gamma_Dn (G, P, T, X, Work, Got);
         end if;
         S :=
           (if Fn = "unifac_excess_enthalpy"
            then Unifac_Excess_Enthalpy (G, P, T, X, Work)
            else Dortmund_Excess_Enthalpy (G, P, T, X, Work));
         if S.Ok then
            Got (Got'First) := S.Value;
            return Good;
         end if;
         return S.Fault;
      end Call;

      procedure Replay (Fn : String; Want_Rows : Natural);
      procedure Replay (Fn : String; Want_Rows : Natural) is
         Rows : constant Table :=
           Read ("tests/data/unifac_derivatives.tsv").Value;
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
                  Size   : constant Natural :=
                    (if Case_Text (Id, "pm") = "-"
                     then Natural'Value (Case_Text (Id, "m"))
                     else Natural'Value (Case_Text (Id, "pm")));
                  Psi    : constant Interaction_Result :=
                    New_Interaction
                      (Size,
                       View (Typed (Case_Text (Id, "a"))),
                       View (Typed (Case_Text (Id, "b"))),
                       View (Typed (Case_Text (Id, "e"))),
                       View (Typed (Case_Text (Id, "f"))));
                  Groups : constant Sup.Groups_Result :=
                    Sup.New_Groups
                      (N,
                       Natural'Value (Case_Text (Id, "m")),
                       View (Typed (Case_Text (Id, "R"))),
                       View (Typed (Case_Text (Id, "Q"))),
                       Indices (Case_Text (Id, "main")),
                       View (Typed (Case_Text (Id, "nu"))));
                  Got    : Real_Array (0 .. Oracle'Length - 1) :=
                    [others => 0.0];
               begin
                  Assert (Psi.Ok and then Groups.Ok, Fn & ": inputs");
                  Assert
                    (Call (Fn, Groups.Value, Psi.Value, T, X, Got).Kind
                     = Success,
                     Fn & " row" & I'Image);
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

      --  Given an invalid temperature, when each function runs, then it
      --  gives the Invalid_Input error that names t.
      procedure Invalid_Inputs;
      procedure Invalid_Inputs is
         Nil    : constant Values.Real_Array_View := View ([1 .. 0 => 0.0]);
         Groups : constant Sup.Groups_Result :=
           Sup.New_Groups
             (2,
              2,
              View ([1.0, 2.0]),
              View ([1.0, 2.0]),
              new Values.Index_Array'[0, 1],
              View ([1.0, 0.0, 0.0, 1.0]));
         Psi    : constant Interaction_Result :=
           New_Interaction (2, View ([0.0, -0.5, 0.25, 0.0]), Nil, Nil, Nil);
         X      : constant Real_Array := [0.3, 0.7];
         Out_4  : Real_Array (0 .. 3) := [others => 0.0];
         Work   : Work_Array (0 .. 13) := [others => 0.0];
         Short  : Work_Array (0 .. 1) := [others => 0.0];
         procedure Named (S : Status; Text : String);
         procedure Named (S : Status; Text : String) is
         begin
            Assert (S.Kind = Invalid_Input, Text & ": kind");
            Assert
              (Message (S) = "invalid input " & Text,
               Text & ": " & Message (S));
         end Named;
         Names : constant String := "t must be finite and greater than 0";
      begin
         Assert (Groups.Ok and then Psi.Ok, "valid inputs");
         for Bad of Real_Array'[-1.0, 0.0] loop
            Named
              (Unifac_Ln_Gamma_Dt
                 (Groups.Value, Psi.Value, Bad, X, Work, Out_4 (0 .. 1)),
               "t: " & Names (3 .. Names'Last));
            Assert
              (not Unifac_Excess_Enthalpy
                     (Groups.Value, Psi.Value, Bad, X, Work).Ok,
               "enthalpy t");
            Assert
              (Unifac_Ln_Gamma_Dn (Groups.Value, Psi.Value, Bad, X, Work,
                                   Out_4).Kind
               = Invalid_Input,
               "dn t");
            Assert
              (Dortmund_Ln_Gamma_Dt
                 (Groups.Value, Psi.Value, Bad, X, Work, Out_4 (0 .. 1)).Kind
               = Invalid_Input,
               "dortmund dt t");
            Assert
              (not Dortmund_Excess_Enthalpy
                     (Groups.Value, Psi.Value, Bad, X, Work).Ok,
               "dortmund enthalpy t");
            Assert
              (Dortmund_Ln_Gamma_Dn
                 (Groups.Value, Psi.Value, Bad, X, Work, Out_4).Kind
               = Invalid_Input,
               "dortmund dn t");
         end loop;
         Assert
           (Unifac_Ln_Gamma_Dt
              (Groups.Value, Psi.Value, 300.0, X, Short, Out_4 (0 .. 1)).Kind
            = Invalid_Input,
            "short work");
         Assert
           (Unifac_Ln_Gamma_Dn
              (Groups.Value, Psi.Value, 300.0, X, Work, Out_4 (0 .. 1)).Kind
            = Invalid_Input,
            "short out");
      end Invalid_Inputs;

      procedure Run is
      begin
         for Fn of
           [new String'("unifac_ln_gamma_dt"),
            new String'("unifac_excess_enthalpy"),
            new String'("unifac_ln_gamma_dn"),
            new String'("unifac_dortmund_ln_gamma_dt"),
            new String'("unifac_dortmund_excess_enthalpy"),
            new String'("unifac_dortmund_ln_gamma_dn")]
         loop
            Replay (Fn.all, 11);
         end loop;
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
end Unifac_Derivative_Tests;
