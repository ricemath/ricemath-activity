with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Activity.Float_Ops;

package body Fixture_Reader is
   use Ada.Strings.Unbounded;

   package Ops is new Ricemath_Activity.Float_Ops (Long_Float);

   function Tab_Count (Line : String) return Natural;
   function Tab_Count (Line : String) return Natural is
      Count : Natural := 0;
   begin
      for C of Line loop
         if C = ASCII.HT then
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Tab_Count;

   function Failure (Line : Natural; Text : String) return Read_Result
   is (Ok => False, Line => Line, Message => To_Unbounded_String (Text));

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Read_Text (Text : String) return Read_Result is
      Result : Table;
      Start  : Positive := Text'First;
      Number : Natural := 0;
   begin
      while Start <= Text'Last loop
         declare
            Stop : Natural := Start;
         begin
            while Stop <= Text'Last and then Text (Stop) /= ASCII.LF loop
               Stop := Stop + 1;
            end loop;
            Number := Number + 1;
            declare
               Line : constant String := Text (Start .. Stop - 1);
            begin
               if Line'Length > 0 and then Line (Line'First) = '#' then
                  null;
               elsif Result.Columns = 0 then
                  Result.Columns := Tab_Count (Line) + 1;
                  Result.Header := To_Unbounded_String (Line);
               elsif Tab_Count (Line) + 1 /= Result.Columns then
                  return
                    Failure
                      (Number,
                       "line "
                       & Image (Number)
                       & ": fixture row has "
                       & Image (Tab_Count (Line) + 1)
                       & " fields; want "
                       & Image (Result.Columns));
               else
                  Result.Rows.Append (To_Unbounded_String (Line));
                  Result.Lines.Append (Number);
               end if;
            end;
            Start := Stop + 1;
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

   function Split (Line : String; Column : Positive) return String;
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

   function Valid_Number (Text : String) return Boolean;
   function Valid_Number (Text : String) return Boolean is
      Seen_Digit : Boolean := False;
      Seen_Dot   : Boolean := False;
      Seen_E     : Boolean := False;
      Exp_Digit  : Boolean := False;
   begin
      for I in Text'Range loop
         declare
            C : constant Character := Text (I);
         begin
            if C in '0' .. '9' then
               if Seen_E then
                  Exp_Digit := True;
               else
                  Seen_Digit := True;
               end if;
            elsif C = '.' and then not Seen_Dot and then not Seen_E then
               Seen_Dot := True;
            elsif C = 'e' and then Seen_Digit and then not Seen_E then
               Seen_E := True;
            elsif C in '-' | '+'
              and then Seen_E
              and then not Exp_Digit
              and then Text (I - 1) = 'e'
            then
               null;
            else
               return False;
            end if;
         end;
      end loop;
      return Seen_Digit and then (not Seen_E or else Exp_Digit);
   end Valid_Number;

   --  Ada needs a point in the mantissa: 1e-30 is read as 1.0e-30.
   function Ada_Form (Text : String) return String;
   function Ada_Form (Text : String) return String is
      E_At : Natural := 0;
   begin
      for I in Text'Range loop
         if Text (I) = 'e' then
            E_At := I;
         end if;
      end loop;
      declare
         Mantissa : constant String :=
           (if E_At = 0 then Text else Text (Text'First .. E_At - 1));
         Tail     : constant String :=
           (if E_At = 0 then "" else Text (E_At .. Text'Last));
         Pointed  : constant Boolean := (for some C of Mantissa => C = '.');
      begin
         return (if Pointed then Mantissa else Mantissa & ".0") & Tail;
      end;
   end Ada_Form;

   function Parse_Float (Field : String) return Float_Result is
      Lower    : constant String := Ada.Characters.Handling.To_Lower (Field);
      Negative : constant Boolean :=
        Lower'Length > 0 and then Lower (Lower'First) = '-';
      Signed   : constant Boolean :=
        Lower'Length > 0 and then Lower (Lower'First) in '-' | '+';
   begin
      if Field = "-" then
         return (Ok => True, Present => False, Value => 0.0);
      elsif Lower'Length = 0 then
         return (Ok => False);
      end if;
      declare
         Core : constant String :=
           (if Signed then Lower (Lower'First + 1 .. Lower'Last) else Lower);
      begin
         if Core = "nan" then
            return (True, True, Ops.NaN_64);
         elsif Core in "inf" | "infinity" then
            return
              (True,
               True,
               (if Negative then -Ops.Infinity_64 else Ops.Infinity_64));
         elsif not Valid_Number (Core) then
            return (Ok => False);
         end if;
         declare
            Magnitude : constant Long_Float :=
              Long_Float'Value (Ada_Form (Core));
         begin
            return (True, True, (if Negative then -Magnitude else Magnitude));
         end;
      end;
   end Parse_Float;
end Fixture_Reader;
