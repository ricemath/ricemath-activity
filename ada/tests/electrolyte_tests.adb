with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Interfaces;
with Ricemath_Activity.Electrolyte;
with Ricemath_Activity.Model_Support;

package body Electrolyte_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Activity;
   generic
      type Real is digits <>;
   package Checks is
      procedure Run;
   end Checks;
   package body Checks is
      package Support is new Ricemath_Activity.Model_Support (Real);
      package E is new Ricemath_Activity.Electrolyte (Real, Support);
      use E;
      package Ref_Support is new Ricemath_Activity.Model_Support (Long_Float);
      package Ref_E is new
        Ricemath_Activity.Electrolyte (Long_Float, Ref_Support);
      subtype Result is Support.Scalar_Result;
      type Arguments is array (Positive range 1 .. 11) of Real;
      type Operation is (DH, ED, DV, PG, PO);
      Names : constant array (Operation) of access constant String :=
        [new String'("dhll_ln_gamma"),
         new String'("edh_ln_gamma"),
         new String'("davies_ln_gamma"),
         new String'("pitzer_ln_gamma"),
         new String'("pitzer_osmotic_coefficient")];
      Good  : constant Pitzer_Salt := (0.39, 0.1, 0.2, 0.0, 2.0, 1, 1, 1, 1);
      function Call (Op : Operation; A : Arguments) return Result;
      function Call (Op : Operation; A : Arguments) return Result is
         function U (I : Positive) return Interfaces.Unsigned_32
         is (Interfaces.Unsigned_32 (A (I)));
      begin
         case Op is
            when DH      =>
               return Dhll_Ln_Gamma (A (1), U (2), U (3), A (4));

            when ED      =>
               return Edh_Ln_Gamma (A (1), A (2), U (3), U (4), A (5));

            when DV      =>
               return Davies_Ln_Gamma (A (1), U (2), U (3), A (4));

            when PG | PO =>
               declare
                  Salt : constant Pitzer_Salt :=
                    (A (1),
                     A (2),
                     A (3),
                     A (4),
                     A (5),
                     U (7),
                     U (8),
                     U (9),
                     U (10));
               begin
                  return
                    (if Op = PG
                     then Pitzer_Ln_Gamma (Salt, A (11))
                     else Pitzer_Osmotic_Coefficient (Salt, A (11)));
               end;
         end case;
      end Call;
      function Rounded_Reference (Op : Operation; A : Arguments) return Real;
      function Rounded_Reference (Op : Operation; A : Arguments) return Real is
         function W (I : Positive) return Long_Float
         is (Long_Float (A (I)));
         function U (I : Positive) return Interfaces.Unsigned_32
         is (Interfaces.Unsigned_32 (A (I)));
         function Evaluate return Ref_Support.Scalar_Result;
         function Evaluate return Ref_Support.Scalar_Result is
         begin
            case Op is
               when DH      =>
                  return Ref_E.Dhll_Ln_Gamma (W (1), U (2), U (3), W (4));

               when ED      =>
                  return
                    Ref_E.Edh_Ln_Gamma (W (1), W (2), U (3), U (4), W (5));

               when DV      =>
                  return Ref_E.Davies_Ln_Gamma (W (1), U (2), U (3), W (4));

               when PG | PO =>
                  declare
                     Salt : constant Ref_E.Pitzer_Salt :=
                       (W (1),
                        W (2),
                        W (3),
                        W (4),
                        W (5),
                        U (7),
                        U (8),
                        U (9),
                        U (10));
                  begin
                     return
                       (if Op = PG
                        then Ref_E.Pitzer_Ln_Gamma (Salt, W (11))
                        else Ref_E.Pitzer_Osmotic_Coefficient (Salt, W (11)));
                  end;
            end case;
         end Evaluate;
      begin
         return Real (Evaluate.Value);
      end Rounded_Reference;
      function Parse (Text : String) return Arguments;
      function Parse (Text : String) return Arguments is
         A     : Arguments := [others => 0.0];
         Start : Positive := Text'First;
         Stop  : Natural;
      begin
         for I in A'Range loop
            Stop := Ada.Strings.Fixed.Index (Text, ",", Start);
            A (I) :=
              Real
                (Parse_Float
                   (Text (Start .. (if Stop = 0 then Text'Last else Stop - 1)))
                   .Value);
            exit when Stop = 0;
            Start := Stop + 1;
         end loop;
         return A;
      end Parse;
      --  Given oracle rows, when both widths run, then each meets tolerance.
      procedure Replay;
      procedure Replay is
         Rows   : constant Table := Read ("tests/data/electrolyte.tsv").Value;
         Counts : array (Operation) of Natural := [others => 0];
      begin
         for I in 1 .. Row_Count (Rows) loop
            for Op in Operation loop
               if Field (Rows, I, 1) = Names (Op).all then
                  declare
                     G     : constant Result :=
                       Call (Op, Parse (Field (Rows, I, 2)));
                     Want  : constant Long_Float :=
                       Parse_Float (Field (Rows, I, 3)).Value;
                     Eps   : constant Long_Float :=
                       (if Real'Machine_Mantissa = 24
                        then 16.0 * 2.0**(-23)
                        else 0.0);
                     Bound : constant Long_Float :=
                       (1.0e-12 + Eps) * Long_Float'Max (1.0, abs Want);
                  begin
                     Assert (G.Ok, Names (Op).all & " success");
                     --  Float inputs round first; compare the f64 evaluation
                     --  of those exact inputs, rounded only at the result.
                     Assert
                       (G.Value
                        = Rounded_Reference (Op, Parse (Field (Rows, I, 2))),
                        "round once");
                     Assert
                       (abs (Long_Float (G.Value) - Want) <= Bound,
                        Names (Op).all
                        & Positive'Image (I)
                        & Natural'Image (Real'Machine_Mantissa)
                        & Long_Float'Image (Long_Float (G.Value))
                        & " want "
                        & Long_Float'Image (Want));
                     Counts (Op) := Counts (Op) + 1;
                  end;
               end if;
            end loop;
         end loop;
         Assert (Counts = [28, 56, 28, 28, 28], "complete oracle replay");
      end Replay;
      procedure Invalid (G : Result; Name : String);
      procedure Invalid (G : Result; Name : String) is
      begin
         Assert
           (not G.Ok
            and then G.Kind = Invalid_Input
            and then G.Fault.Name = Name,
            "invalid " & Name);
      end Invalid;
      --  Given bad inputs, when called, then Rust kind and name agree.
      procedure Errors;
      procedure Errors is
         Salt : Pitzer_Salt := Good;
         Nan  : constant Real := Support.Ops.From_F64 (Support.Ops.NaN_64);
      begin
         Invalid (Dhll_Ln_Gamma (0.0, 1, 1, 0.1), "a");
         Invalid (Dhll_Ln_Gamma (Nan, 1, 1, 0.1), "a");
         Invalid (Dhll_Ln_Gamma (1.0, 0, 1, 0.1), "z_plus");
         Invalid (Dhll_Ln_Gamma (1.0, 1, 0, 0.1), "z_minus");
         Invalid (Dhll_Ln_Gamma (1.0, 1, 1, -0.1), "ionic_strength");
         Invalid (Edh_Ln_Gamma (1.0, -1.0, 1, 1, 0.1), "ba");
         Invalid (Edh_Ln_Gamma (1.0, -1.0, 1, 1, -0.1), "ionic_strength");
         Invalid (Davies_Ln_Gamma (-1.0, 1, 1, 0.1), "a");
         Invalid (Pitzer_Ln_Gamma (Good, -1.0), "molality");
         Invalid (Pitzer_Osmotic_Coefficient (Good, Nan), "molality");
         Salt.Nu_X := 2;
         Invalid (Pitzer_Ln_Gamma (Salt, 0.0), "nu_x");
         Invalid (Pitzer_Osmotic_Coefficient (Salt, 0.0), "nu_x");
         Salt := Good;
         Salt.Beta0 := Nan;
         Invalid (Pitzer_Ln_Gamma (Salt, 1.0), "beta0");
         Salt := Good;
         Salt.Alpha := 0.0;
         Invalid (Pitzer_Osmotic_Coefficient (Salt, 1.0), "alpha");
         Assert
           (Dhll_Ln_Gamma (Real'Last, 3, 3, 4.0).Kind = No_Value,
            "overflow is No_Value");
      end Errors;
      --  Given the page examples, when run, then the printed values agree.
      procedure Examples;
      procedure Examples is
      begin
         Assert (Dhll_Ln_Gamma (1.0, 1, 1, 0.25).Value = -0.5, "DH page");
         Assert (Edh_Ln_Gamma (1.0, 2.0, 1, 1, 0.25).Value = -0.25, "ED page");
         Assert (Davies_Ln_Gamma (1.0, 1, 1, 0.0).Value = 0.0, "DV page");
         Assert (Pitzer_Ln_Gamma (Good, 0.0).Value = 0.0, "PG page");
         Assert
           (Pitzer_Osmotic_Coefficient (Good, 0.0).Value = 1.0, "PO page");
      end Examples;
      procedure Run is
      begin
         Replay;
         Errors;
         Examples;
      end Run;
   end Checks;
   package Small is new Checks (Float);
   package Wide is new Checks (Long_Float);
   procedure Run is
   begin
      Small.Run;
      Wide.Run;
   end Run;
end Electrolyte_Tests;
