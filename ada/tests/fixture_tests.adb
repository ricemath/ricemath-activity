with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Replay_Support;
with Ricemath_Activity.Float_Ops;

package body Fixture_Tests is
   use Fixture_Reader;

   package Ops32 is new Ricemath_Activity.Float_Ops (Float);
   package Ops64 is new Ricemath_Activity.Float_Ops (Long_Float);
   package Replay32 is new Replay_Support (Float);
   package Replay64 is new Replay_Support (Long_Float);

   procedure Check (Condition : Boolean; Label : String);
   procedure Check (Condition : Boolean; Label : String) is
   begin
      AUnit.Assertions.Assert (Condition, Label);
   end Check;

   --  A procedure call keeps the compiler from folding a constant test.
   procedure Equal_Natural (Actual, Expected : Natural; Label : String);
   procedure Equal_Natural (Actual, Expected : Natural; Label : String) is
   begin
      Check (Actual = Expected, Label);
   end Equal_Natural;

   procedure Equal_Long (Actual, Expected : Long_Float; Label : String);
   procedure Equal_Long (Actual, Expected : Long_Float; Label : String) is
   begin
      Check (Actual = Expected, Label);
   end Equal_Long;

   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;

   function Load (Path : String) return Table;
   function Load (Path : String) return Table is
      Result : constant Read_Result := Read (Path);
   begin
      Check (Result.Ok, "cannot read " & Path);
      return Result.Value;
   end Load;

   --  Given each fixture file, when the reader reads it, then it gives the
   --  rows of the Go reader (the Go test data holds the same files).
   procedure Check_Row_Counts (T : in out Test);
   procedure Check_Row_Counts (T : in out Test) is
      pragma Unreferenced (T);
      subtype Name_Text is String (1 .. 14);
      type Name_List is array (1 .. 3) of Name_Text;
      Names : constant Name_List :=
        ["cases.tsv     ", "values.tsv    ", "values_f32.tsv"];
   begin
      for Padded of Names loop
         declare
            Name : constant String :=
              Ada.Strings.Fixed.Trim (Padded, Ada.Strings.Right);
            Rust : constant Table := Load ("tests/fixtures/" & Name);
            Go   : constant Table := Load ("go/testdata/fixtures/" & Name);
         begin
            Check (Row_Count (Rust) > 0, Name & ": no rows");
            Check (Row_Count (Rust) = Row_Count (Go), Name & ": rows");
            Check (Rust.Columns = Go.Columns, Name & ": columns");
         end;
      end loop;
   end Check_Row_Counts;

   --  Given the values files, when every number column is parsed, then all
   --  fields parse and a value row passes its own bound.
   procedure Check_Numbers (T : in out Test);
   procedure Check_Numbers (T : in out Test) is
      pragma Unreferenced (T);
      Data       : constant Table := Load ("tests/fixtures/values.tsv");
      Err        : constant Positive := Column_Index (Data, "error");
      Oc         : constant Positive := Column_Index (Data, "o");
      Sc         : constant Positive := Column_Index (Data, "scale");
      Kc         : constant Positive := Column_Index (Data, "k");
      Value_Rows : Natural := 0;
   begin
      for Row in 1 .. Row_Count (Data) loop
         if Field (Data, Row, Err) = "-" then
            declare
               O : constant Float_Result :=
                 Parse_Float (Field (Data, Row, Oc));
               S : constant Float_Result :=
                 Parse_Float (Field (Data, Row, Sc));
               K : constant Float_Result :=
                 Parse_Float (Field (Data, Row, Kc));
            begin
               Check (O.Ok and then S.Ok and then K.Ok, "number parses");
               Check
                 (Replay64.Row_Passes (O.Value, O.Value, K.Value, S.Value),
                  "row passes its own value");
               Value_Rows := Value_Rows + 1;
            end;
         end if;
      end loop;
      Check (Value_Rows > 0, "value rows exist");
   end Check_Numbers;

   --  Given special and odd numbers, when parsed, then Rust forms agree.
   procedure Check_Parse (T : in out Test);
   procedure Check_Parse (T : in out Test) is
      pragma Unreferenced (T);
      NaN : constant Float_Result := Parse_Float ("nan");
      Inf : constant Float_Result := Parse_Float ("-inf");
      Exp : constant Float_Result := Parse_Float ("1e-30");
   begin
      Check (NaN.Ok and then NaN.Value /= NaN.Value, "nan");
      Check (Inf.Ok and then Inf.Value < -Long_Float'Last, "-inf");
      Check (Exp.Ok and then Exp.Value = 1.0e-30, "1e-30");
      Check (not Parse_Float ("1x").Ok, "bad text");
      Check (not Parse_Float ("").Ok, "empty field");
      Check (not Parse_Float ("1e").Ok, "empty exponent");
      Check (not Parse_Float ("-").Present, "dash is absent");
      Check (Parse_Float ("2.5").Value = 2.5, "plain number");
   end Check_Parse;

   --  Given a row with a wrong field count, when read, then the error names
   --  its line.
   procedure Check_Bad_Row (T : in out Test);
   procedure Check_Bad_Row (T : in out Test) is
      pragma Unreferenced (T);
      HT   : constant Character := ASCII.HT;
      Text : constant String :=
        "# comment"
        & ASCII.LF
        & "a"
        & HT
        & "b"
        & ASCII.LF
        & "1"
        & HT
        & "2"
        & ASCII.LF
        & "3"
        & ASCII.LF;
      Bad  : constant Read_Result := Read_Text (Text);
   begin
      Check (not Bad.Ok, "bad row is an error");
      Check (Bad.Line = 4, "error names line 4");
      Check (not Read_Text ("# only").Ok, "no header");
      Check (not Read ("tests/fixtures/missing.tsv").Ok, "missing file");
   end Check_Bad_Row;

   --  Given the Go helper test values, when helpers run, then they agree
   --  within the fixture tolerance.
   procedure Check_Helpers (T : in out Test);
   procedure Check_Helpers (T : in out Test) is
      pragma Unreferenced (T);
      E64 : constant Long_Float := Replay64.Epsilon;
      E32 : constant Long_Float := Replay32.Epsilon;
   begin
      Equal_Natural (Ops32.Mantissa_Digits, 24, "f32 mantissa");
      Equal_Natural (Ops64.Mantissa_Digits, 53, "f64 mantissa");
      Equal_Long (Long_Float (Ops32.Epsilon), 2.0**(-23), "f32 epsilon");
      Equal_Long (Ops64.Epsilon, 2.0**(-52), "f64 epsilon");
      Check (Ops32.From_F64 (0.1) = Float (0.1), "f32 from_f64 rounds");
      Check (Ops32.To_F64 (Ops32.From_F64 (1.5)) = 1.5, "to_f64 exact");
      Check (not Ops32.Is_Finite (Ops32.From_F64 (1.0e300)), "overflow");
      Check (Ops64.Fabs (-2.5) = 2.5, "fabs");
      Check (Ops64.Trunc (-2.75) = -2.0, "trunc");
      Check (Ops64.Trunc (3.0) = 3.0, "trunc whole");
      Check
        (Replay64.Within
           (Ops64.Exp (1.0), 2.718_281_828_459_045, 4.0 * E64 * 3.0),
         "exp");
      Check
        (Replay64.Within
           (Ops64.Log (300.0), 5.703_782_474_656_201, 4.0 * E64 * 6.0),
         "log");
      Check
        (Replay64.Within (Ops64.Pow (16.0, 0.75), 8.0, 4.0 * E64 * 8.0),
         "pow");
      Check
        (Replay32.Within
           (Long_Float (Ops32.Log (300.0)),
            5.703_782_474_656_201,
            4.0 * E32 * 6.0),
         "log f32");
      Check (Ops64.Log (0.0) < -Long_Float'Last, "log zero");
      Check (Ops64.Log (-1.0) /= Ops64.Log (-1.0), "log negative is NaN");
      Check (Ops64.Pow (5.0, 0.0) = 1.0, "pow zero exponent");
      Check (not Replay64.Within (Ops64.NaN_64, 1.0, 1.0), "NaN fails");
      Check (Replay64.Bound (16.0, 0.0) = 0.0, "scale 0 is exact");
   end Check_Helpers;

   package Caller is new AUnit.Test_Caller (Test);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("row counts", Check_Row_Counts'Access));
      Result.Add_Test (Caller.Create ("numbers", Check_Numbers'Access));
      Result.Add_Test (Caller.Create ("parse", Check_Parse'Access));
      Result.Add_Test (Caller.Create ("bad row", Check_Bad_Row'Access));
      Result.Add_Test (Caller.Create ("float helpers", Check_Helpers'Access));
      return Result;
   end Suite;
end Fixture_Tests;
