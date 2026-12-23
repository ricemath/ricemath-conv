--  Test code: the reader of the tab-separated fixture files of
--  tests/fixtures/. A comment line starts with '#'. The first other line
--  holds the column names. A field is kept as text. The values nan, inf,
--  +inf and -inf are numbers. A dash is an absent field, and empty is an
--  empty list. A bad row is an error value that names the line.

with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture is

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive,
        String_Vectors.Vector,
        String_Vectors."=");

   package Float_Vectors is new Ada.Containers.Vectors (Positive, Long_Float);

   type Table is record
      Columns : String_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  The table, or the line and the text of the first error.
   type Read_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Data : Table;

         when False =>
            Line    : Natural := 0;
            Message : Ada.Strings.Unbounded.Unbounded_String;
      end case;
   end record;

   function Read_Text (Content : String) return Read_Result;

   function Read_File (Path : String) return Read_Result;

   --  The index of a column, or 0 when the name is absent.
   function Col (T : Table; Name : String) return Natural;

   --  A number. Ok is False when the field is not a number.
   procedure Parse_Real
     (Field : String; Value : out Long_Float; Ok : out Boolean);

   --  The numbers of a comma list; the text empty gives no number.
   --  Ok is False when an item is not a number.
   procedure Parse_List
     (Field : String; Values : out Float_Vectors.Vector; Ok : out Boolean);

end Fixture;
