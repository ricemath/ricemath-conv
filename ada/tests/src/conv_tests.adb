with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Conv;
with Ricemath_Conv.Real_Types;

package body Conv_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;

   package Float_Types is new Ricemath_Conv.Real_Types (Float);
   package Long_Types is new Ricemath_Conv.Real_Types (Long_Float);

   --  The version of Cargo.toml: the first line that starts with
   --  'version = "'. The gate runs the tests in the folder ada/.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 11 and then Line (1 .. 11) = "version = """
            then
               Ada.Text_IO.Close (File);
               return
                 Line (12 .. Ada.Strings.Fixed.Index (Line, """", 12) - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Invalid_Text (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      E : constant Error := Invalid ("x", "must not be empty");
   begin
      Assert
        (Display (E) = "invalid input x: must not be empty",
         "invalid input text: " & Display (E));
      Assert
        (Display (Invalid ("out", "the slice is too short (see the length "
                                  & "helper)"))
         = "invalid input out: the slice is too short (see the length "
           & "helper)",
         "too short text");
   end Test_Invalid_Text;

   procedure Test_No_Value_Text (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Assert
        (Display (Too_Large) = "no value: a length does not fit in usize",
         "no value text: " & Display (Too_Large));
      Assert
        (Display ((Kind => No_Value, Reason => To_Text ("r"))) = "no value: r",
         "no value text with reason r");
   end Test_No_Value_Text;

   procedure Test_Status (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Good : constant Status := (Ok => True);
      Bad  : constant Status := (Ok => False, Failure => Too_Large);
   begin
      Assert (Good.Ok and then not Bad.Ok, "status flag");
      Assert (Bad.Failure.Kind = No_Value, "status failure kind");
   end Test_Status;

   procedure Test_Constants_Float
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use Float_Types;
      R : constant Value_Result := (Ok => False, Failure => Too_Large);
   begin
      Assert (Zero.Re = 0.0 and then Zero.Im = 0.0, "Float zero");
      Assert (New_Complex (1.0, 2.0).Im = 2.0, "Float new");
      Assert (not R.Ok, "Float result");
   end Test_Constants_Float;

   procedure Test_Constants_Long
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use Long_Types;
      R : constant Value_Result := (Ok => True, Value => 1.5);
   begin
      Assert (Zero.Re = 0.0 and then Zero.Im = 0.0, "Long_Float zero");
      Assert (New_Complex (1.0, 2.0).Re = 1.0, "Long_Float new");
      Assert (R.Ok and then R.Value = 1.5, "Long_Float result");
   end Test_Constants_Long;

   procedure Test_Enums (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Mode'Pos (Full) = 0 and then Mode'Pos (Valid) = 2, "Mode");
      Assert (Method'Pos (Direct) = 0 and then Method'Pos (Overlap_Add) = 2,
              "Method");
   end Test_Enums;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Invalid_Text'Access, "invalid input text");
      Register_Routine (T, Test_No_Value_Text'Access, "no value text");
      Register_Routine (T, Test_Status'Access, "status");
      Register_Routine (T, Test_Constants_Float'Access, "Float constants");
      Register_Routine
        (T, Test_Constants_Long'Access, "Long_Float constants");
      Register_Routine (T, Test_Enums'Access, "enums");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_conv part 1");
   end Name;

end Conv_Tests;
