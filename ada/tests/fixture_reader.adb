with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Activity.Float_Ops;

package body Fixture_Reader is
   use Ada.Strings.Unbounded;

   package Ops is new Ricemath_Activity.Float_Ops (Long_Float);

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Fields (Line : String) return Positive
   is (1 + Ada.Strings.Fixed.Count (Line, [1 => ASCII.HT]));

   function Failure (Line : Natural; Text : String) return Read_Result
   is (Ok => False, Line => Line, Message => To_Unbounded_String (Text));

   function Read_Text (Text : String) return Read_Result is
      Result : Table;
      Start  : Positive := Text'First;
      Number : Natural := 0;
   begin
      while Start <= Text'Last loop
         declare
            Stop : constant Natural :=
              Ada.Strings.Fixed.Index (Text, [1 => ASCII.LF], Start);
            Last : constant Natural :=
              (if Stop = 0 then Text'Last else Stop - 1);
            Line : constant String := Text (Start .. Last);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Result.Columns = 0 then
               Result.Columns := Fields (Line);
               Result.Header := To_Unbounded_String (Line);
            elsif Fields (Line) /= Result.Columns then
               return
                 Failure
                   (Number,
                    "line " & Image (Number) & ": fixture row has "
                    & Image (Fields (Line)) & " fields; want "
                    & Image (Result.Columns));
            else
               Result.Rows.Append (To_Unbounded_String (Line));
            end if;
            Start := Last + 2;
         end;
      end loop;
      if Result.Columns = 0 then
         return Failure (0, "fixture has no header");
      end if;
      return (Ok => True, Value => Result);
   end Read_Text;

   function Read (Path : String) return Read_Result is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Read_Text (To_String (Text));
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         return Failure (0, "read fixture: " & Path);
   end Read;

   function Row_Count (T : Table) return Natural
   is (Natural (T.Rows.Length));

   function Split (Line : String; Column : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = Column then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = Column then Line (First .. Line'Last) else "");
   end Split;

   function Field (T : Table; Row : Positive; Column : Positive) return String
   is (Split (To_String (T.Rows (Row)), Column));

   function Column_Index (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. T.Columns loop
         if Split (To_String (T.Header), I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column_Index;

   --  Ada needs a point in the mantissa: 1e-30 is read as 1.0e-30.
   function Ada_Form (Text : String) return String is
      E_At : constant Natural := Ada.Strings.Fixed.Index (Text, "e");
      Head : constant String :=
        (if E_At = 0 then Text else Text (Text'First .. E_At - 1));
      Tail : constant String :=
        (if E_At = 0 then "" else Text (E_At .. Text'Last));
   begin
      return (if (for some C of Head => C = '.') then Head else Head & ".0")
        & Tail;
   end Ada_Form;

   function Parse_Float (Field : String) return Float_Result is
      Lower  : constant String := Ada.Characters.Handling.To_Lower (Field);
      Neg    : constant Boolean := Lower'Length > 0 and then Lower (1) = '-';
      Signed : constant Boolean :=
        Lower'Length > 0 and then Lower (1) in '-' | '+';
      Core   : constant String :=
        (if Signed then Lower (2 .. Lower'Last) else Lower);
      Sign   : constant Long_Float := (if Neg then -1.0 else 1.0);
   begin
      if Field = "-" then
         return (Ok => True, Present => False, Value => 0.0);
      elsif Core = "nan" then
         return (True, True, Ops.NaN_64);
      elsif Core in "inf" | "infinity" then
         return (True, True, Sign * Ops.Infinity_64);
      elsif Core'Length = 0
        or else not (for all C of Core => C in '0' .. '9' | '.' | 'e' | '+' | '-')
        or else Core (Core'Last) = 'e'
        or else Core (Core'First) not in '0' .. '9' | '.'
      then
         return (Ok => False, Present => False, Value => 0.0);
      end if;
      return (True, True, Sign * Long_Float'Value (Ada_Form (Core)));
   exception
      when Constraint_Error =>
         return (Ok => False, Present => False, Value => 0.0);
   end Parse_Float;
end Fixture_Reader;
