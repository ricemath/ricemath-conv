with Ada.Containers.Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Quick_Start;

--  Part 10 tests: docs/ada.md names every public function with the
--  labels of a function section, and the program and the output on that
--  page equal ada/examples/quick_start.adb and its real output. The gate
--  runs the tests in the repository root.

package body Part10_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;

   package Line_Vectors is new
     Ada.Containers.Vectors (Natural, Unbounded_String);

   subtype Lines is Line_Vectors.Vector;

   function Read_Lines (Name : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   --  The lines of the first fenced block after a marker line.
   function Block_After (Doc : Lines; Marker : String) return Lines is
      Result : Lines;
      I      : Natural := 0;
   begin
      while I <= Doc.Last_Index and then To_String (Doc (I)) /= Marker loop
         I := I + 1;
      end loop;
      Assert (I <= Doc.Last_Index, "docs/ada.md has no marker " & Marker);
      while I <= Doc.Last_Index
        and then (To_String (Doc (I))'Length < 3
                  or else To_String (Doc (I)) (1 .. 3) /= "```")
      loop
         I := I + 1;
      end loop;
      I := I + 1;
      while To_String (Doc (I))'Length < 3
        or else To_String (Doc (I)) (1 .. 3) /= "```"
      loop
         Result.Append (Doc (I));
         I := I + 1;
      end loop;
      return Result;
   end Block_After;

   procedure Same_Lines (What : String; Expected, Actual : Lines) is
   begin
      for I in Expected.First_Index .. Expected.Last_Index loop
         Assert
           (I <= Actual.Last_Index and then Expected (I) = Actual (I),
            What
            & ": line"
            & Natural'Image (I + 1)
            & " of docs/ada.md differs: "
            & To_String (Expected (I)));
      end loop;
      Assert
        (Expected.Length = Actual.Length,
         What & ": the number of lines differs");
   end Same_Lines;

   function Run_Example return Lines is
      Name : constant String := "part10_example_output.txt";
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Name);
      Ada.Text_IO.Set_Output (File);
      Quick_Start;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (File);
      declare
         Result : constant Lines := Read_Lines (Name);
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Name);
         Ada.Text_IO.Delete (File);
         return Result;
      end;
   end Run_Example;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Lines := Read_Lines ("docs/ada.md");
   begin
      Same_Lines
        ("program",
         Block_After (Doc, "<!-- code of ada/examples/quick_start.adb -->"),
         Read_Lines ("ada/examples/quick_start.adb"));
      Same_Lines
        ("output",
         Block_After
           (Doc, "<!-- expected output of ada/examples/quick_start.adb -->"),
         Run_Example);
   end Test_Example;

   type Name_List is array (Positive range <>) of Unbounded_String;

   function Names return Name_List
   is ([To_Unbounded_String ("Convolve"),
        To_Unbounded_String ("Correlate"),
        To_Unbounded_String ("Fftconvolve"),
        To_Unbounded_String ("Fftcorrelate"),
        To_Unbounded_String ("Oaconvolve"),
        To_Unbounded_String ("Oacorrelate"),
        To_Unbounded_String ("Convolve_Auto"),
        To_Unbounded_String ("Correlate_Auto"),
        To_Unbounded_String ("Circular_Convolve"),
        To_Unbounded_String ("Circular_Correlate"),
        To_Unbounded_String ("Circular_Convolve_2d"),
        To_Unbounded_String ("Circular_Correlate_2d"),
        To_Unbounded_String ("Convolve_Batch"),
        To_Unbounded_String ("Correlate_Batch"),
        To_Unbounded_String ("Overlap_Save.Start"),
        To_Unbounded_String ("Overlap_Save.Process"),
        To_Unbounded_String ("Overlap_Save.Flush"),
        To_Unbounded_String ("Direct_Fir.Start"),
        To_Unbounded_String ("Direct_Fir.Process"),
        To_Unbounded_String ("Direct_Fir.Flush"),
        To_Unbounded_String ("Overlap_Save_All"),
        To_Unbounded_String ("Direct_Fir_All"),
        To_Unbounded_String ("Wiener_Deconvolve"),
        To_Unbounded_String ("Wiener_Deconvolve_Nsr"),
        To_Unbounded_String ("Tikhonov_Gcv"),
        To_Unbounded_String ("Tikhonov_Lcurve"),
        To_Unbounded_String ("Tikhonov_Lcurve_U"),
        To_Unbounded_String ("Richardson_Lucy"),
        To_Unbounded_String ("Method_Cost"),
        To_Unbounded_String ("Choose_Method"),
        To_Unbounded_String ("Output_Len"),
        To_Unbounded_String ("Fft_Len"),
        To_Unbounded_String ("Fft_Scratch_Len"),
        To_Unbounded_String ("Oa_Block_Len"),
        To_Unbounded_String ("Oa_Scratch_Len"),
        To_Unbounded_String ("Stream_Scratch_Len"),
        To_Unbounded_String ("Wiener_Scratch_Len"),
        To_Unbounded_String ("Convolve_Exact"),
        To_Unbounded_String ("Exact_Scratch_Len"),
        To_Unbounded_String ("Circular_Convolve_3d"),
        To_Unbounded_String ("Convolve_3d"),
        To_Unbounded_String ("Convolve_3d_U"),
        To_Unbounded_String ("Output_Len_3d"),
        To_Unbounded_String ("U3_Work_Len"),
        To_Unbounded_String ("New_Complex"),
        To_Unbounded_String ("Conj"),
        To_Unbounded_String ("Scale"),
        To_Unbounded_String ("Is_Finite"),
        To_Unbounded_String ("To_Complex"),
        To_Unbounded_String ("From_Complex"),
        To_Unbounded_String ("From_F64"),
        To_Unbounded_String ("To_F64"),
        To_Unbounded_String ("Abs_Of"),
        To_Unbounded_String ("Sqrt"),
        To_Unbounded_String ("Hypot"),
        To_Unbounded_String ("Convolve_U"),
        To_Unbounded_String ("Correlate_U"),
        To_Unbounded_String ("Fftconvolve_U"),
        To_Unbounded_String ("Fftcorrelate_U"),
        To_Unbounded_String ("Oaconvolve_U"),
        To_Unbounded_String ("Oacorrelate_U"),
        To_Unbounded_String ("Circular_Convolve_U"),
        To_Unbounded_String ("Circular_Correlate_U"),
        To_Unbounded_String ("U_Work_Len"),
        To_Unbounded_String ("Wiener_Deconvolve_U"),
        To_Unbounded_String ("Wiener_Deconvolve_Nsr_U"),
        To_Unbounded_String ("Tikhonov_Gcv_U")]);

   function Labels return Name_List
   is ([To_Unbounded_String ("**In plain words:**"),
        To_Unbounded_String ("**Call:**"),
        To_Unbounded_String ("**Inputs:**"),
        To_Unbounded_String ("**Result:**"),
        To_Unbounded_String ("**Errors:**"),
        To_Unbounded_String ("**Example:**"),
        To_Unbounded_String ("**Method:**")]);

   --  The text of the section of one function, up to the next heading.
   function Section (Doc : Lines; Name : String) return Unbounded_String is
      Result : Unbounded_String;
      I      : Natural := 0;
   begin
      while I <= Doc.Last_Index and then To_String (Doc (I)) /= "### " & Name
      loop
         I := I + 1;
      end loop;
      Assert (I <= Doc.Last_Index, "docs/ada.md has no section " & Name);
      I := I + 1;
      while I <= Doc.Last_Index
        and then (To_String (Doc (I))'Length < 3
                  or else To_String (Doc (I)) (1 .. 3) /= "## ")
        and then (To_String (Doc (I))'Length < 4
                  or else To_String (Doc (I)) (1 .. 4) /= "### ")
      loop
         Append (Result, Doc (I));
         Append (Result, ASCII.LF);
         I := I + 1;
      end loop;
      return Result;
   end Section;

   procedure Test_Names (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Lines := Read_Lines ("docs/ada.md");
   begin
      for N of Names loop
         declare
            Text : constant String := To_String (Section (Doc, To_String (N)));
         begin
            for L of Labels loop
               Assert
                 (Ada.Strings.Fixed.Index (Text, To_String (L)) > 0,
                  To_String (N) & " has no " & To_String (L));
            end loop;
         end;
      end loop;
   end Test_Names;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Example'Access, "page example");
      Register_Routine (T, Test_Names'Access, "page names every function");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 10: the Ada page");
   end Name;

end Part10_Tests;
