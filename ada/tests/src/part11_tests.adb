with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;
with Ricemath_Conv.Resample;
with Ricemath_Conv.Smoothing;

--  Part 11 tests: the resampling and smoothing functions replay the rows
--  of tests/data/resample.tsv and tests/data/smoothing.tsv with the
--  tolerance of the Rust tests, and one invalid input of each kind is
--  rejected. The gate runs the tests in the repository root.

package body Part11_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   package RT is new Ricemath_Conv.Real_Types (Long_Float);
   package R is new Ricemath_Conv.Resample (RT);
   package S is new Ricemath_Conv.Smoothing (RT);

   subtype Vec is Fixture.Float_Vectors.Vector;

   function Num (Text : String) return Long_Float is
      V  : Long_Float;
      Ok : Boolean;
   begin
      Fixture.Parse_Real (Text, V, Ok);
      return V;
   end Num;

   function Whole (Text : String) return Size
   is (Size (Long_Float'Rounding (Num (Text))));

   function List (Text : String) return RT.Real_Array is
      V  : Vec;
      Ok : Boolean;
   begin
      if Text = "-" then
         return RT.Real_Array'(1 .. 0 => 0.0);
      end if;
      Fixture.Parse_List (Text, V, Ok);
      declare
         A : RT.Real_Array (0 .. Natural (V.Length) - 1);
      begin
         for I in A'Range loop
            A (I) := V.Element (I + 1);
         end loop;
         return A;
      end;
   end List;

   function Zeros (N : Natural) return RT.Real_Array
   is (RT.Real_Array'(0 .. N - 1 => 0.0));

   --  The rows of one function of a file; Cell (Row, I) is column I (0 up).
   function Rows (File, Name : String) return Fixture.Row_Vectors.Vector is
      Read   : constant Fixture.Read_Result := Fixture.Read_File (File);
      Result : Fixture.Row_Vectors.Vector;
   begin
      Assert (Read.Ok, File & " cannot be read");
      for Row of Read.Data.Rows loop
         if Row.Element (1) = Name then
            Result.Append (Row);
         end if;
      end loop;
      Assert (not Result.Is_Empty, File & " has no rows for " & Name);
      return Result;
   end Rows;

   function Cell
     (Row : Fixture.String_Vectors.Vector; I : Natural) return String
   is (Row.Element (I + 1));

   procedure Close (A, B : RT.Real_Array; Tol : Long_Float; Name : String) is
   begin
      Assert (A'Length = B'Length, Name & ": length");
      for I in 0 .. A'Length - 1 loop
         Assert
           (abs (A (A'First + I) - B (B'First + I)) <= Tol,
            Name & ": value" & I'Image);
      end loop;
   end Close;

   procedure Good (Res : Size_Result; Name : String) is
   begin
      Assert (Res.Ok, Name & ": error");
   end Good;

   procedure Is_Invalid (Res : Size_Result; Arg : String) is
   begin
      Assert (not Res.Ok, "an error was expected for " & Arg);
      Assert
        (Res.Failure.Kind = Invalid_Input
         and then Image (Res.Failure.Name) = Arg,
         "the error must name " & Arg);
   end Is_Invalid;

   Resample_File  : constant String := "tests/data/resample.tsv";
   Smoothing_File : constant String := "tests/data/smoothing.tsv";

   procedure Test_Resample (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Res : Size_Result;
   begin
      for C of Rows (Resample_File, "upfirdn") loop
         declare
            E     : constant RT.Real_Array := List (Cell (C, 7));
            Out_A : RT.Real_Array := Zeros (E'Length);
         begin
            R.Upfirdn
              (List (Cell (C, 5)),
               List (Cell (C, 6)),
               Whole (Cell (C, 2)),
               Whole (Cell (C, 3)),
               Out_A,
               Res);
            Good (Res, "upfirdn");
            Close (Out_A, E, 0.0, "upfirdn");
         end;
      end loop;
      for C of Rows (Resample_File, "upfirdn_len") loop
         declare
            P : constant String := Cell (C, 4);
            K : constant Natural := Ada.Strings.Fixed.Index (P, ",");
         begin
            Res :=
              R.Upfirdn_Len
                (Whole (P (P'First .. K - 1)),
                 Whole (P (K + 1 .. P'Last)),
                 Whole (Cell (C, 2)),
                 Whole (Cell (C, 3)));
            Assert (Res.Ok and then Res.Value = Whole (Cell (C, 7)), "len");
         end;
      end loop;
      for C of Rows (Resample_File, "resample_poly_len") loop
         Res :=
           R.Resample_Poly_Len
             (Whole (Cell (C, 4)), Whole (Cell (C, 2)), Whole (Cell (C, 3)));
         Assert (Res.Ok and then Res.Value = Whole (Cell (C, 7)), "poly len");
      end loop;
      for C of Rows (Resample_File, "kaiser_filter_len") loop
         Res :=
           R.Kaiser_Filter_Len
             (Whole (Cell (C, 2)), Whole (Cell (C, 3)), Whole (Cell (C, 4)));
         Assert
           (Res.Ok and then Res.Value = Whole (Cell (C, 7)), "kaiser len");
      end loop;
      for C of Rows (Resample_File, "resample_poly") loop
         declare
            E     : constant RT.Real_Array := List (Cell (C, 7));
            Out_A : RT.Real_Array := Zeros (E'Length);
         begin
            R.Resample_Poly
              (List (Cell (C, 5)),
               Whole (Cell (C, 2)),
               Whole (Cell (C, 3)),
               List (Cell (C, 6)),
               Out_A,
               Res);
            Good (Res, "resample_poly");
            Close (Out_A, E, 1.0e-13 * Num (Cell (C, 8)), "resample_poly");
         end;
      end loop;
      for C of Rows (Resample_File, "resample_fourier") loop
         declare
            E     : constant RT.Real_Array := List (Cell (C, 7));
            Out_A : RT.Real_Array := Zeros (E'Length);
         begin
            R.Resample_Fourier (List (Cell (C, 5)), Out_A, Res);
            Good (Res, "resample_fourier");
            Close
              (Out_A,
               E,
               1.0e-13 * Long_Float'Max (Num (Cell (C, 8)), 1.0),
               "resample_fourier");
         end;
      end loop;
   end Test_Resample;

   procedure Test_Resample_Kaiser_U
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Res : Size_Result;
   begin
      for C of Rows (Resample_File, "kaiser_lowpass") loop
         declare
            P : constant String := Cell (C, 4);
            K : constant Natural := Ada.Strings.Fixed.Index (P, ",");
            E : constant RT.Real_Array := List (Cell (C, 7));
            H : RT.Real_Array := Zeros (E'Length);
         begin
            R.Kaiser_Lowpass
              (Whole (Cell (C, 2)),
               Whole (Cell (C, 3)),
               Whole (P (P'First .. K - 1)),
               Num (P (K + 1 .. P'Last)),
               H,
               Res);
            Good (Res, "kaiser_lowpass");
            Close (H, E, 1.0e-14, "kaiser_lowpass");
         end;
      end loop;
      for C of Rows (Resample_File, "resample_poly_kaiser") loop
         declare
            P     : constant String := Cell (C, 4);
            K     : constant Natural := Ada.Strings.Fixed.Index (P, ",");
            E     : constant RT.Real_Array := List (Cell (C, 7));
            Out_A : RT.Real_Array := Zeros (E'Length);
            F     : RT.Real_Array := Zeros (400);
         begin
            R.Resample_Poly_Kaiser
              (List (Cell (C, 5)),
               Whole (Cell (C, 2)),
               Whole (Cell (C, 3)),
               Whole (P (P'First .. K - 1)),
               Num (P (K + 1 .. P'Last)),
               Out_A,
               F,
               Res);
            Good (Res, "resample_poly_kaiser");
            Close
              (Out_A, E, 1.0e-13 * Num (Cell (C, 8)), "resample_poly_kaiser");
         end;
      end loop;
      for C of Rows (Resample_File, "upfirdn_u") loop
         declare
            E     : constant RT.Real_Array := List (Cell (C, 7));
            Out_A : RT.Real_Array := Zeros (E'Length);
            Std   : RT.Real_Array := Zeros (E'Length);
         begin
            R.Upfirdn_U
              (List (Cell (C, 5)),
               List (Cell (C, 6)),
               List (Cell (C, 4)),
               Whole (Cell (C, 2)),
               Whole (Cell (C, 3)),
               Out_A,
               Std,
               Res);
            Good (Res, "upfirdn_u");
            Close (Std, E, 1.0e-13, "upfirdn_u");
         end;
      end loop;
      for C of Rows (Resample_File, "resample_poly_u") loop
         declare
            E     : constant RT.Real_Array := List (Cell (C, 7));
            Out_A : RT.Real_Array := Zeros (E'Length);
            Std   : RT.Real_Array := Zeros (E'Length);
         begin
            R.Resample_Poly_U
              (List (Cell (C, 5)),
               Whole (Cell (C, 2)),
               Whole (Cell (C, 3)),
               List (Cell (C, 6)),
               List (Cell (C, 4)),
               Out_A,
               Std,
               Res);
            Good (Res, "resample_poly_u");
            Close (Std, E, 1.0e-14, "resample_poly_u");
         end;
      end loop;
      for C of Rows (Resample_File, "resample_fourier_u") loop
         declare
            E     : constant RT.Real_Array := List (Cell (C, 7));
            Out_A : RT.Real_Array := Zeros (E'Length);
            Std   : RT.Real_Array := Zeros (E'Length);
         begin
            R.Resample_Fourier_U
              (List (Cell (C, 5)), List (Cell (C, 4)), Out_A, Std, Res);
            Good (Res, "resample_fourier_u");
            Close (Std, E, 1.0e-13, "resample_fourier_u");
         end;
      end loop;
   end Test_Resample_Kaiser_U;

   function Edge_Of (Name : String) return S.Edge
   is (if Name = "reflect"
       then S.Reflect
       elsif Name = "nearest"
       then S.Nearest
       elsif Name = "constant"
       then S.Constant_Edge
       else S.Periodic);

   function Spec_Of (C : Fixture.String_Vectors.Vector) return S.Savgol_Spec
   is (Window  => Whole (Cell (C, 2)),
       Degree  => Whole (Cell (C, 3)),
       Deriv   => Whole (Cell (C, 4)),
       Spacing => Num (Cell (C, 5)));

   procedure Test_Savgol (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Res  : Size_Result;
      Work : S.Work_Array (0 .. 199) := [others => 0.0];
   begin
      for C of Rows (Smoothing_File, "savgol_coeffs") loop
         declare
            E : constant RT.Real_Array := List (Cell (C, 9));
            K : RT.Real_Array := Zeros (E'Length);
         begin
            S.Savgol_Coeffs
              (Whole (Cell (C, 2)),
               Whole (Cell (C, 3)),
               Whole (Cell (C, 4)),
               Num (Cell (C, 5)),
               K,
               Work,
               Res);
            Good (Res, "savgol_coeffs");
            Close (K, E, 1.0e-13, "savgol_coeffs");
         end;
      end loop;
      for C of Rows (Smoothing_File, "savgol_coeffs_work_len") loop
         Res :=
           S.Savgol_Coeffs_Work_Len (Whole (Cell (C, 2)), Whole (Cell (C, 3)));
         Assert (Res.Ok and then Res.Value = Whole (Cell (C, 9)), "work len");
      end loop;
      for C of Rows (Smoothing_File, "savgol_filter_work_len") loop
         Res :=
           S.Savgol_Filter_Work_Len (Whole (Cell (C, 2)), Whole (Cell (C, 3)));
         Assert (Res.Ok and then Res.Value = Whole (Cell (C, 9)), "work len");
      end loop;
      for C of Rows (Smoothing_File, "savgol_filter") loop
         declare
            E : constant RT.Real_Array := List (Cell (C, 9));
            O : RT.Real_Array := Zeros (E'Length);
         begin
            S.Savgol_Filter
              (List (Cell (C, 7)),
               Spec_Of (C),
               Edge_Of (Cell (C, 6)),
               0.0,
               O,
               Work,
               Res);
            Good (Res, "savgol_filter");
            Close (O, E, 1.0e-12, "savgol_filter");
         end;
      end loop;
      for C of Rows (Smoothing_File, "savgol_filter_u") loop
         declare
            E   : constant RT.Real_Array := List (Cell (C, 9));
            O   : RT.Real_Array := Zeros (E'Length);
            Std : RT.Real_Array := Zeros (E'Length);
         begin
            S.Savgol_Filter_U
              (List (Cell (C, 7)),
               Spec_Of (C),
               Edge_Of (Cell (C, 6)),
               0.0,
               List (Cell (C, 8)),
               O,
               Std,
               Work,
               Res);
            Good (Res, "savgol_filter_u");
            Close (Std, E, 1.0e-13, "savgol_filter_u");
         end;
      end loop;
   end Test_Savgol;

   procedure Test_Gaussian (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Res : Size_Result;
   begin
      for C of Rows (Smoothing_File, "gaussian_kernel") loop
         declare
            E : constant RT.Real_Array := List (Cell (C, 9));
            K : RT.Real_Array := Zeros (E'Length);
         begin
            S.Gaussian_Kernel
              (Num (Cell (C, 2)),
               Whole (Cell (C, 3)),
               Num (Cell (C, 4)),
               K,
               Res);
            Good (Res, "gaussian_kernel");
            Close (K, E, 1.0e-14, "gaussian_kernel");
         end;
      end loop;
      for C of Rows (Smoothing_File, "gaussian_kernel_len") loop
         Res := S.Gaussian_Kernel_Len (Num (Cell (C, 2)), Num (Cell (C, 4)));
         Assert
           (Res.Ok and then Res.Value = Whole (Cell (C, 9)), "kernel len");
      end loop;
      for C of Rows (Smoothing_File, "gaussian_filter_1d") loop
         declare
            E : constant RT.Real_Array := List (Cell (C, 9));
            O : RT.Real_Array := Zeros (E'Length);
            K : RT.Real_Array := Zeros (64);
         begin
            S.Gaussian_Filter_1d
              (List (Cell (C, 7)),
               Num (Cell (C, 2)),
               Whole (Cell (C, 3)),
               Num (Cell (C, 4)),
               Edge_Of (Cell (C, 6)),
               0.0,
               K,
               O,
               Res);
            Good (Res, "gaussian_filter_1d");
            Close (O, E, 1.0e-13, "gaussian_filter_1d");
         end;
      end loop;
      for C of Rows (Smoothing_File, "gaussian_filter_1d_u") loop
         declare
            E   : constant RT.Real_Array := List (Cell (C, 9));
            O   : RT.Real_Array := Zeros (E'Length);
            Std : RT.Real_Array := Zeros (E'Length);
            K   : RT.Real_Array := Zeros (64);
            Sp  : constant S.Gaussian_Spec :=
              (Dims     => 1,
               Sigma    => [Num (Cell (C, 2))],
               Order    => [Whole (Cell (C, 3))],
               Truncate => Num (Cell (C, 4)));
         begin
            S.Gaussian_Filter_1d_U
              (List (Cell (C, 7)),
               Sp,
               Edge_Of (Cell (C, 6)),
               0.0,
               List (Cell (C, 8)),
               K,
               O,
               Std,
               Res);
            Good (Res, "gaussian_filter_1d_u");
            Close (Std, E, 1.0e-13, "gaussian_filter_1d_u");
         end;
      end loop;
   end Test_Gaussian;

   --  The text of Aux is shape | sigma | order | truncate.
   procedure Test_Gaussian_Nd (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Res : Size_Result;

      function Part (Text : String; N : Positive) return String is
         First : Natural := Text'First;
         Count : Natural := 1;
      begin
         for I in Text'Range loop
            if Text (I) = '|' then
               if Count = N then
                  return Text (First .. I - 1);
               end if;
               Count := Count + 1;
               First := I + 1;
            end if;
         end loop;
         return Text (First .. Text'Last);
      end Part;
   begin
      for Fn in 2 .. 3 loop
         for C of
           Rows
             (Smoothing_File,
              (if Fn = 2 then "gaussian_filter_2d" else "gaussian_filter_3d"))
         loop
            declare
               Aux   : constant String := Cell (C, 8);
               Shape : constant RT.Real_Array := List (Part (Aux, 1));
               Sig   : constant RT.Real_Array := List (Part (Aux, 2));
               Ord   : constant RT.Real_Array := List (Part (Aux, 3));
               X     : constant RT.Real_Array := List (Cell (C, 7));
               E     : constant RT.Real_Array := List (Cell (C, 9));
               O     : RT.Real_Array := Zeros (E'Length);
               W     : RT.Real_Array := Zeros (E'Length);
               K     : RT.Real_Array := Zeros (64);
               Sp    : S.Gaussian_Spec (Fn);
            begin
               for I in 1 .. Fn loop
                  Sp.Sigma (I) := Sig (I - 1);
                  Sp.Order (I) := Size (Long_Float'Rounding (Ord (I - 1)));
               end loop;
               Sp.Truncate := Num (Part (Aux, 4));
               if Fn = 2 then
                  S.Gaussian_Filter_2d
                    (X,
                     Size (Shape (0)),
                     Size (Shape (1)),
                     Sp,
                     Edge_Of (Cell (C, 6)),
                     0.0,
                     K,
                     W,
                     O,
                     Res);
               else
                  S.Gaussian_Filter_3d
                    (X,
                     Size (Shape (0)),
                     Size (Shape (1)),
                     Size (Shape (2)),
                     Sp,
                     Edge_Of (Cell (C, 6)),
                     0.0,
                     K,
                     W,
                     O,
                     Res);
               end if;
               Good (Res, "gaussian nd");
               Close (O, E, 1.0e-13, "gaussian nd");
            end;
         end loop;
      end loop;
   end Test_Gaussian_Nd;

   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Res  : Size_Result;
      One  : constant RT.Real_Array := [1.0];
      Two  : constant RT.Real_Array := [1.0, 2.0];
      O    : RT.Real_Array := Zeros (8);
      K    : RT.Real_Array := Zeros (64);
      Work : S.Work_Array (0 .. 99) := [others => 0.0];
   begin
      R.Upfirdn (One, One, 0, 1, O, Res);
      Is_Invalid (Res, "up");
      R.Upfirdn (RT.Real_Array'(1 .. 0 => 0.0), One, 1, 1, O, Res);
      Is_Invalid (Res, "x");
      R.Resample_Poly (Two, 1, 1, Two, O, Res);
      Is_Invalid (Res, "h");
      R.Kaiser_Lowpass (2, 1, 4, 101.0, K, Res);
      Is_Invalid (Res, "beta");
      R.Upfirdn_U (Two, One, [1.0, 1.0, 1.0], 1, 1, O, K, Res);
      Is_Invalid (Res, "std_dev");
      S.Savgol_Filter
        (Two,
         (Window => 6, Degree => 3, Deriv => 0, Spacing => 1.0),
         S.Reflect,
         0.0,
         O,
         Work,
         Res);
      Is_Invalid (Res, "window");
      S.Savgol_Filter
        (Two,
         (Window => 5, Degree => 2, Deriv => 0, Spacing => 1.0),
         S.Polynomial,
         0.0,
         O,
         Work,
         Res);
      Is_Invalid (Res, "x");
      S.Gaussian_Kernel (0.0, 0, 3.0, K, Res);
      Is_Invalid (Res, "sigma");
      S.Gaussian_Kernel (1.0, 3, 3.0, K, Res);
      Is_Invalid (Res, "order");
      S.Gaussian_Filter_1d (Two, 1.0, 0, 3.0, S.Polynomial, 0.0, K, O, Res);
      Is_Invalid (Res, "edge");
   end Test_Invalid;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Resample'Access, "resample reference rows");
      Register_Routine
        (T, Test_Resample_Kaiser_U'Access, "resample kaiser and _u rows");
      Register_Routine (T, Test_Savgol'Access, "savgol reference rows");
      Register_Routine (T, Test_Gaussian'Access, "gaussian reference rows");
      Register_Routine (T, Test_Gaussian_Nd'Access, "gaussian 2d and 3d rows");
      Register_Routine (T, Test_Invalid'Access, "invalid inputs");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 11: resampling and smoothing");
   end Name;

end Part11_Tests;
