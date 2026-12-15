with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test code: reads the tab-separated fixture files of tests/fixtures/.
--  Lines that start with '#' are comments. The first other line holds the
--  column names. A dash is an absent value. An error is a value.

package Fixture_Reader is
   package Text_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Ada.Strings.Unbounded.Unbounded_String,
        Ada.Strings.Unbounded."=");
   package Line_Vectors is new Ada.Containers.Vectors (Positive, Positive);

   type Table is record
      Columns : Natural := 0;
      Header  : Ada.Strings.Unbounded.Unbounded_String;
      Rows    : Text_Vectors.Vector;
      --  The file line number of each row, for error texts.
      Lines   : Line_Vectors.Vector;
   end record;

   type Read_Result (Ok : Boolean) is record
      case Ok is
         when True =>
            Value : Table;

         when False =>
            Line    : Natural;
            Message : Ada.Strings.Unbounded.Unbounded_String;
      end case;
   end record;

   --  Read a file; a bad row gives its line number (0: file level error).
   function Read (Path : String) return Read_Result;
   function Read_Text (Text : String) return Read_Result;

   function Row_Count (T : Table) return Natural;
   function Column_Index (T : Table; Name : String) return Natural;
   --  The text of column Column (from 1) of row Row.
   function Field (T : Table; Row : Positive; Column : Positive) return String;

   type Float_Result (Ok : Boolean) is record
      case Ok is
         when True =>
            Present : Boolean;
            Value   : Long_Float;

         when False =>
            null;
      end case;
   end record;

   --  A dash is absent; NaN, inf and 1e-30 forms are read like Rust.
   function Parse_Float (Field : String) return Float_Result;
end Fixture_Reader;
