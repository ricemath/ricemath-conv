with Ada.Characters.Latin_1;
with Ada.Containers;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Conv.Float_Ops;

package body Fixture_Tests is

   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;

   package F32 is new Ricemath_Conv.Float_Ops (Float);
   package F64 is new Ricemath_Conv.Float_Ops (Long_Float);

   HT : constant Character := Ada.Characters.Latin_1.HT;
   LF : constant Character := Ada.Characters.Latin_1.LF;

   --  The data rows of a fixture file, or -1 when it does not read.
   function Count (Name : String) return Integer is
      R : constant Fixture.Read_Result :=
        Fixture.Read_File ("tests/fixtures/" & Name);
   begin
      return (if R.Ok then Integer (R.Data.Rows.Length) else -1);
   end Count;

   --  The counts of the Go reader: the lines of the file minus the comment
   --  lines and the column line.
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Count ("values.tsv") = 702, "values.tsv rows");
      Assert (Count ("values_f32.tsv") = 702, "values_f32.tsv rows");
      Assert (Count ("exact.tsv") = 1991, "exact.tsv rows");
   end Test_Row_Counts;

   procedure Test_Columns (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Fixture.Read_Result :=
        Fixture.Read_File ("tests/fixtures/values.tsv");
   begin
      Assert (R.Ok, "values.tsv reads");
      Assert (Fixture.Col (R.Data, "function") = 1, "first column");
      Assert (Fixture.Col (R.Data, "xr") = 13, "last column");
      Assert (Fixture.Col (R.Data, "absent") = 0, "absent column");
   end Test_Columns;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Fixture.Read_Result :=
        Fixture.Read_Text
          ("# c" & LF & "a" & HT & "b" & LF & "1" & HT & "2" & LF & "3" & LF);
      E : constant Fixture.Read_Result := Fixture.Read_Text ("# c" & LF);
   begin
      Assert (not R.Ok and then R.Line = 4, "the bad row is line 4");
      Assert
        (Ada.Strings.Unbounded.Index (R.Message, "line 4") > 0,
         "the text names the line");
      Assert (not E.Ok, "no header");
      Assert
        (not Fixture.Read_File ("tests/fixtures/none.tsv").Ok, "no file");
   end Test_Bad_Row;

   procedure Test_Parse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V  : Long_Float;
      Ok : Boolean;
      L  : Fixture.Float_Vectors.Vector;
   begin
      Fixture.Parse_Real ("inf", V, Ok);
      Assert (Ok and then V > Long_Float'Last, "inf");
      Fixture.Parse_Real ("-inf", V, Ok);
      Assert (Ok and then V < -Long_Float'Last, "-inf");
      Fixture.Parse_Real ("nan", V, Ok);
      Assert (Ok and then Replay.Is_NaN (V), "nan");
      Fixture.Parse_Real ("1.2e+308", V, Ok);
      Assert (Ok and then V > 1.1e308, "exponent");
      Fixture.Parse_Real ("x", V, Ok);
      Assert (not Ok, "not a number");
      Fixture.Parse_List ("1.5,inf,-2", L, Ok);
      Assert (Ok and then L.Length = 3 and then L (1) = 1.5, "list");
      Fixture.Parse_List ("empty", L, Ok);
      Assert (Ok and then L.Is_Empty, "empty list");
      Fixture.Parse_List ("1,y", L, Ok);
      Assert (not Ok, "bad list item");
   end Test_Parse;

   --  The values of go/complex_test.go.
   procedure Test_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Wide   : constant Long_Float := F64.Hypot (3.0e300, -4.0e300);
      Wide32 : constant Float := F32.Hypot (3.0e30, -4.0e30);
   begin
      Assert (F64.Epsilon = 2.0 ** (-52), "epsilon 64");
      Assert (F32.Epsilon = 2.0 ** (-23), "epsilon 32");
      Assert (F64.Min_Positive = 2.0 ** (-1022), "min positive 64");
      Assert (F32.Min_Positive = 2.0 ** (-126), "min positive 32");
      Assert (F32.Mantissa_Digits = 24, "digits 32");
      Assert (F64.Mantissa_Digits = 53, "digits 64");
      Assert (F32.From_F64 (0.1) = 0.1, "from_f64 32");
      Assert (F64.From_F64 (0.1) = 0.1, "from_f64 64");
      Assert (F64.Sqrt (4.0) = 2.0, "sqrt 4");
      Assert (F32.Sqrt (2.25) = 1.5, "sqrt 2.25");
      Assert (F64.Hypot (3.0, 4.0) = 5.0, "hypot 3 4");
      Assert (F32.Abs_Of (-2.5) = 2.5, "abs 32");
      Assert (F64.Abs_Of (-0.0) = 0.0, "abs zero");
      Assert
        (abs (Wide / 5.0e300 - 1.0) <= 2.0 * F64.Epsilon, "hypot 64 range");
      Assert (abs (Wide32 / 5.0e30 - 1.0) <= 2.0 * F32.Epsilon, "hypot 32");
      Assert (F64.Is_NaN (F64.Sqrt (-1.0)), "sqrt of a negative");
      Assert
        (F64.Hypot (F64.Infinity, F64.NaN) = F64.Infinity, "hypot inf nan");
      Assert (F64.Is_NaN (F64.Hypot (F64.NaN, 1.0)), "hypot nan");
   end Test_Helpers;

   procedure Test_Finite (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (not F32.Is_Finite (F32.NaN), "nan is not finite");
      Assert (not F64.Is_Finite (-F64.Infinity), "-inf is not finite");
      Assert (F32.Is_Finite (0.0), "zero is finite");
      Assert (F64.Is_Finite (Long_Float'Last), "last is finite");
   end Test_Finite;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Long_Float := F64.Epsilon;
      D : constant Long_Float := F64.Min_Positive;
   begin
      Assert
        (Replay.Value_Ok (1.0 + E, 1.0, 2.0, 1.0, E, D), "within the bound");
      Assert
        (not Replay.Value_Ok (1.0 + 4.0 * E, 1.0, 2.0, 1.0, E, D),
         "outside the bound");
      Assert
        (Replay.Value_Ok (F64.Infinity, F64.Infinity, 2.0, 1.0, E, D),
         "same infinity");
      Assert
        (not Replay.Value_Ok (-F64.Infinity, F64.Infinity, 2.0, 1.0, E, D),
         "other infinity");
      Assert
        (not Replay.Value_Ok (F64.NaN, 1.0, 2.0, 1.0, E, D), "NaN is wrong");
      Assert
        (Replay.Value_Ok (F64.NaN, F64.NaN, 2.0, 1.0, E, D), "NaN class");
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "fixture row counts");
      Register_Routine (T, Test_Columns'Access, "fixture columns");
      Register_Routine (T, Test_Bad_Row'Access, "bad row names the line");
      Register_Routine (T, Test_Parse'Access, "fixture numbers");
      Register_Routine (T, Test_Helpers'Access, "float helpers");
      Register_Routine (T, Test_Finite'Access, "finite test");
      Register_Routine (T, Test_Replay'Access, "replay tolerance");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_conv part 2");
   end Name;

end Fixture_Tests;
