--  Test program (not AUnit): replays tests/data/uncertain_reference.tsv via
--  the Ada overloads that take Measured inputs. It fails when a function in
--  scope has no row, or when a result differs. Run from the repository root.
with Ada.Command_Line;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Activity.Binary;
with Ricemath_Activity.Uncertain;

procedure Uncertain_Check is
   use Ricemath_Activity.Uncertain;
   package Plain is new Ricemath_Activity.Binary (Long_Float);
   use Plain;

   Names : constant array (1 .. 13) of String (1 .. 26) :=
     ["margules_ln_gamma         ",
      "margules_gibbs_excess     ",
      "margules_ln_gamma_dx      ",
      "margules_stability        ",
      "van_laar_ln_gamma         ",
      "van_laar_gibbs_excess     ",
      "van_laar_ln_gamma_dx      ",
      "van_laar_stability        ",
      "dhll_ln_gamma             ",
      "edh_ln_gamma              ",
      "davies_ln_gamma           ",
      "pitzer_ln_gamma           ",
      "pitzer_osmotic_coefficient"];

   type List is array (1 .. 16) of Long_Float;
   Seen   : array (Names'Range) of Natural := [others => 0];
   Failed : Natural := 0;
   Rows   : Natural := 0;

   Std : constant Long_Float := 0.01;

   function Parse (Text : String; Count : out Natural) return List;
   function Parse (Text : String; Count : out Natural) return List is
      Result : List := [others => 0.0];
      First  : Positive := Text'First;
   begin
      Count := 0;
      if Text'Length = 0 then
         return Result;
      end if;
      for J in Text'First .. Text'Last + 1 loop
         if J > Text'Last or else Text (J) = ',' then
            Count := Count + 1;
            Result (Count) := Long_Float'Value (Text (First .. J - 1));
            First := J + 1;
         end if;
      end loop;
      return Result;
   end Parse;

   function M (V : Long_Float) return Measured
   is (Value => V, Std_Dev => Std);

   function Call (Name : String; P, I : List) return Result;
   function Call (Name : String; P, I : List) return Result is
   begin
      if Name = "margules_ln_gamma" then
         return Margules_Ln_Gamma (M (P (1)), M (P (2)), M (P (3)));
      elsif Name = "margules_gibbs_excess" then
         return Margules_Gibbs_Excess (M (P (1)), M (P (2)), M (P (3)));
      elsif Name = "margules_ln_gamma_dx" then
         return Margules_Ln_Gamma_Dx (M (P (1)), M (P (2)), M (P (3)));
      elsif Name = "margules_stability" then
         return Margules_Stability (M (P (1)), M (P (2)), M (P (3)));
      elsif Name = "van_laar_ln_gamma" then
         return Van_Laar_Ln_Gamma (M (P (1)), M (P (2)), M (P (3)));
      elsif Name = "van_laar_gibbs_excess" then
         return Van_Laar_Gibbs_Excess (M (P (1)), M (P (2)), M (P (3)));
      elsif Name = "van_laar_ln_gamma_dx" then
         return Van_Laar_Ln_Gamma_Dx (M (P (1)), M (P (2)), M (P (3)));
      elsif Name = "van_laar_stability" then
         return Van_Laar_Stability (M (P (1)), M (P (2)), M (P (3)));
      elsif Name = "dhll_ln_gamma" then
         return Dhll_Ln_Gamma (M (P (1)), I (1), I (2), M (P (2)));
      elsif Name = "davies_ln_gamma" then
         return Davies_Ln_Gamma (M (P (1)), I (1), I (2), M (P (2)));
      elsif Name = "edh_ln_gamma" then
         return Edh_Ln_Gamma (M (P (1)), M (P (2)), I (1), I (2), M (P (3)));
      elsif Name = "pitzer_ln_gamma" then
         return
           Pitzer_Ln_Gamma
             (M (P (1)),
              M (P (2)),
              M (P (3)),
              M (P (4)),
              M (P (5)),
              I (1),
              I (2),
              I (3),
              I (4),
              M (P (6)));
      elsif Name = "pitzer_osmotic_coefficient" then
         return
           Pitzer_Osmotic_Coefficient
             (M (P (1)),
              M (P (2)),
              M (P (3)),
              M (P (4)),
              M (P (5)),
              I (1),
              I (2),
              I (3),
              I (4),
              M (P (6)));
      end if;
      return (Fault => Other, others => <>);
   end Call;

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-9 * abs (B) + 1.0e-12);

   procedure Check_Row (Line : String);
   procedure Check_Row (Line : String) is
      Cut   : array (0 .. 6) of Natural;
      Count : Natural := 0;
      N, K  : Natural;
   begin
      Cut (0) := Line'First - 1;
      for J in Line'Range loop
         if Line (J) = ASCII.HT and then Count < 5 then
            Count := Count + 1;
            Cut (Count) := J;
         end if;
      end loop;
      Cut (6) := Line'Last + 1;
      declare
         Name  : constant String := Line (Line'First .. Cut (1) - 1);
         Outs  : constant String := Line (Cut (1) + 1 .. Cut (2) - 1);
         Ints  : constant List := Parse (Line (Cut (2) + 1 .. Cut (3) - 1), K);
         Pt    : constant List := Parse (Line (Cut (3) + 1 .. Cut (4) - 1), N);
         Ref   : constant Long_Float :=
           Long_Float'Value (Line (Cut (4) + 1 .. Cut (5) - 1));
         Grad  : constant List := Parse (Line (Cut (5) + 1 .. Line'Last), K);
         Out_K : constant Natural := Natural'Value (Outs);
         R     : constant Result := Call (Name, Pt, Ints);
         Good  : Boolean;
      begin
         Rows := Rows + 1;
         for J in Names'Range loop
            if Ada.Strings.Fixed.Trim (Names (J), Ada.Strings.Right) = Name
            then
               Seen (J) := Seen (J) + 1;
            end if;
         end loop;
         Good := R.Fault = Success and then Close (Value (R, Out_K), Ref);
         for J in 1 .. N loop
            Good := Good and then Close (Gradient (R, Out_K, J - 1), Grad (J));
         end loop;
         if not Good then
            Failed := Failed + 1;
            Ada.Text_IO.Put_Line ("MISMATCH " & Name & " output " & Outs);
         end if;
      end;
   end Check_Row;

   File : Ada.Text_IO.File_Type;

   --  Plain literals must still compile, next to the uncertain overload.
   Plain_Result     : constant Plain.Pair_Result :=
     Margules_Ln_Gamma (1.2, 0.8, 0.3);
   Uncertain_Result : constant Result :=
     Margules_Ln_Gamma ((1.2, 0.01), (0.8, 0.01), (0.3, 0.01));
   Edge             : constant Result :=
     Margules_Ln_Gamma ((1.2, 0.01), (0.8, 0.01), (0.995, 0.01));
   Bad              : constant Result :=
     Margules_Ln_Gamma ((1.2, -1.0), (0.8, 0.01), (0.3, 0.01));
   Gone             : Boolean := False;
begin
   Ada.Text_IO.Open
     (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' then
            Check_Row (Line);
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   for J in Names'Range loop
      if Seen (J) = 0 then
         Failed := Failed + 1;
         Ada.Text_IO.Put_Line
           ("NO UNCERTAIN FORM CALLED FOR "
            & Ada.Strings.Fixed.Trim (Names (J), Ada.Strings.Right));
      end if;
   end loop;
   if not Plain_Result.Ok
     or else Plain_Result.Value (0) /= Value (Uncertain_Result, 0)
   then
      Failed := Failed + 1;
      Ada.Text_IO.Put_Line ("VALUE BITS DIFFER FROM THE PLAIN CALL");
   end if;
   if Edge.Fault /= Success
     or else Note_Of (Edge, 0).Kind /= Near_Limit
     or else Ada.Strings.Fixed.Index (Image (Note_Of (Edge, 0)), "x1") = 0
   then
      Failed := Failed + 1;
      Ada.Text_IO.Put_Line ("NEAR_LIMIT NOTE FAILED");
   end if;
   if Bad.Fault /= Bad_Std_Dev then
      Failed := Failed + 1;
      Ada.Text_IO.Put_Line ("BAD STD_DEV FAILED");
   end if;
   begin
      Gone := Value (Bad, 0) = 0.0;
   exception
      when Unavailable_Output =>
         Gone := True;
   end;
   if not Gone then
      Failed := Failed + 1;
   end if;
   Ada.Text_IO.Put_Line
     ("uncertain rows:" & Rows'Image & " failed:" & Failed'Image);
   if Failed > 0 or else Rows = 0 then
      Ada.Text_IO.Put_Line ("UNCERTAIN FAILED");
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("UNCERTAIN PASSED");
   end if;
end Uncertain_Check;
