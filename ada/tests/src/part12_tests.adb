with AUnit.Assertions;
with Fixture;
with Ricemath_Conv.Baseline;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Peaks;
with Ricemath_Conv.Real_Types;

--  Part 12 tests: the baseline and peak functions replay the rows of
--  tests/data/baseline.tsv and tests/data/peaks.tsv with the tolerance of
--  the Rust tests, and one invalid input of each kind is rejected. The
--  gate runs the tests in the repository root.

package body Part12_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   package RT is new Ricemath_Conv.Real_Types (Long_Float);
   package B is new Ricemath_Conv.Baseline (RT);
   package P is new Ricemath_Conv.Peaks (RT);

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
      if Text = "-" or else Text = "" then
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

   function Param
     (Row : Fixture.String_Vectors.Vector; I : Natural) return Long_Float
   is (Num (Cell (Row, 2 + I)));

   procedure Close (A, B : RT.Real_Array; Tol : Long_Float; Name : String) is
   begin
      Assert (A'Length = B'Length, Name & ": length");
      for I in 0 .. A'Length - 1 loop
         Assert
           (abs (A (A'First + I) - B (B'First + I)) <= Tol,
            Name & ": value" & I'Image);
      end loop;
   end Close;

   procedure Near (Got, Want, Tol : Long_Float; Name : String) is
   begin
      Assert (abs (Got - Want) <= Tol * (1.0 + abs Want), Name & ": value");
   end Near;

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

   procedure Is_Invalid (Res : RT.Value_Result; Arg : String) is
   begin
      Assert (not Res.Ok, "an error was expected for " & Arg);
      Assert
        (Res.Failure.Kind = Invalid_Input
         and then Image (Res.Failure.Name) = Arg,
         "the error must name " & Arg);
   end Is_Invalid;

   Baseline_File : constant String := "tests/data/baseline.tsv";
   Peaks_File    : constant String := "tests/data/peaks.tsv";

   procedure Test_Baseline (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Res : Size_Result;
   begin
      for C of Rows (Baseline_File, "baseline_two_ranges") loop
         declare
            X  : constant RT.Real_Array := List (Cell (C, 6));
            Y  : constant RT.Real_Array := List (Cell (C, 7));
            E  : constant RT.Real_Array := List (Cell (C, 8));
            Bl : RT.Real_Array := Zeros (X'Length);
            Cr : RT.Real_Array := Zeros (X'Length);
         begin
            B.Baseline_Two_Ranges
              (X,
               Y,
               (Low => Param (C, 0), High => Param (C, 1)),
               (Low => Param (C, 2), High => Param (C, 3)),
               Bl,
               Cr,
               Res);
            Good (Res, "two ranges");
            Close (Bl, E, 1.0e-12, "two ranges");
         end;
      end loop;
      for C of Rows (Baseline_File, "baseline_polynomial") loop
         declare
            X  : constant RT.Real_Array := List (Cell (C, 6));
            Y  : constant RT.Real_Array := List (Cell (C, 7));
            E  : constant RT.Real_Array := List (Cell (C, 8));
            Bl : RT.Real_Array := Zeros (X'Length);
            Cr : RT.Real_Array := Zeros (X'Length);
         begin
            B.Baseline_Polynomial
              (X, Y, Whole (Cell (C, 2)), Whole (Cell (C, 3)), Bl, Cr, Res);
            Good (Res, "polynomial");
            Close (Bl, E, 1.0e-8, "polynomial");
         end;
      end loop;
      for C of Rows (Baseline_File, "baseline_asls") loop
         declare
            Y  : constant RT.Real_Array := List (Cell (C, 7));
            E  : constant RT.Real_Array := List (Cell (C, 8));
            Bl : RT.Real_Array := Zeros (Y'Length);
            Cr : RT.Real_Array := Zeros (Y'Length);
            Wl : constant Size_Result :=
              B.Baseline_Asls_Work_Len (Size (Y'Length));
            Wk : B.Work_Array (0 .. Natural (Wl.Value) - 1) := [others => 0.0];
         begin
            B.Baseline_Asls
              (Y,
               Param (C, 0),
               Param (C, 1),
               Whole (Cell (C, 4)),
               Param (C, 3),
               Bl,
               Cr,
               Wk,
               Res);
            Good (Res, "asls");
            Assert (Res.Value in 2 .. 199, "asls: solves");
            Close (Bl, E, 1.0e-8, "asls");
         end;
      end loop;
      for C of Rows (Baseline_File, "baseline_asls_work_len") loop
         Res := B.Baseline_Asls_Work_Len (Whole (Cell (C, 2)));
         Assert
           (Res.Ok and then Long_Float (Res.Value) = List (Cell (C, 8)) (0),
            "work len");
      end loop;
      for C of Rows (Baseline_File, "baseline_blank") loop
         declare
            Bk : constant RT.Real_Array := List (Cell (C, 6));
            Y  : constant RT.Real_Array := List (Cell (C, 7));
            E  : constant RT.Real_Array := List (Cell (C, 8));
            Bl : RT.Real_Array := Zeros (Y'Length);
            Cr : RT.Real_Array := Zeros (Y'Length);
         begin
            B.Baseline_Blank (Y, Bk, Param (C, 0), Bl, Cr, Res);
            Good (Res, "blank");
            Close (Cr, E, 1.0e-12, "blank");
         end;
      end loop;
      for C of Rows (Baseline_File, "baseline_blank_u") loop
         declare
            Bk : constant RT.Real_Array := List (Cell (C, 6));
            Y  : constant RT.Real_Array := List (Cell (C, 7));
            E  : constant RT.Real_Array := List (Cell (C, 8));
            Bl : RT.Real_Array := Zeros (Y'Length);
            Cr : RT.Real_Array := Zeros (Y'Length);
            Sd : RT.Real_Array := Zeros (Y'Length);
         begin
            B.Baseline_Blank_U
              (Y,
               Bk,
               Param (C, 0),
               [Param (C, 1)],
               [Param (C, 2)],
               Bl,
               Cr,
               Sd,
               Res);
            Good (Res, "blank_u");
            Close (Sd, E, 1.0e-12, "blank_u");
         end;
      end loop;
   end Test_Baseline;

   procedure Test_Asls_No_Convergence
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Y   : RT.Real_Array (0 .. 19);
      Bl  : RT.Real_Array := Zeros (20);
      Cr  : RT.Real_Array := Zeros (20);
      Wk  : B.Work_Array (0 .. 119) := [others => 0.0];
      Res : Size_Result;
   begin
      for I in Y'Range loop
         Y (I) := 0.1 * Long_Float (I);
      end loop;
      Y (10) := Y (10) + 20.0;
      B.Baseline_Asls (Y, 100.0, 0.01, 1, 1.0e-12, Bl, Cr, Wk, Res);
      Assert
        (not Res.Ok and then Res.Failure.Kind = No_Value, "no value expected");
      Assert (Bl (10) /= 0.0, "the last iterate must be written");
   end Test_Asls_No_Convergence;

   function Limits_Of (C : Fixture.String_Vectors.Vector) return P.Peak_Limits
   is
   begin
      return
        (Use_Min_Height     => Param (C, 3) = Param (C, 3),
         Min_Height         =>
           (if Param (C, 3) = Param (C, 3) then Param (C, 3) else 0.0),
         Use_Min_Prominence => Param (C, 1) = Param (C, 1),
         Min_Prominence     =>
           (if Param (C, 1) = Param (C, 1) then Param (C, 1) else 0.0),
         Use_Min_Distance   => Param (C, 2) = Param (C, 2),
         Min_Distance       =>
           (if Param (C, 2) = Param (C, 2) then Param (C, 2) else 0.0),
         Use_Min_Width      => False,
         Min_Width          => 0.0,
         Width_Fraction     => Param (C, 0));
   end Limits_Of;

   procedure Test_Peaks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Res : Size_Result;
   begin
      for C of Rows (Peaks_File, "find_peaks") loop
         declare
            X     : constant RT.Real_Array := List (Cell (C, 6));
            Y     : constant RT.Real_Array := List (Cell (C, 7));
            E     : constant RT.Real_Array := List (Cell (C, 8));
            Found : P.Peak_Array (0 .. X'Length - 1);
            Work  : P.Work_Array (0 .. 2 * X'Length - 1) := [others => 0];
            Name  : constant String := Cell (C, 1);
         begin
            P.Find_Peaks (X, Y, Limits_Of (C), Found, Work, Res);
            Good (Res, Name);
            if Name = "gauss" then
               Assert (Res.Value >= 1, "gauss: a peak");
               Assert
                 (abs (Found (0).Position - E (0)) < 1.0e-4, "gauss position");
               Assert
                 (abs (Found (0).Fit_Height - E (1)) < 1.0e-5, "gauss height");
               Assert (abs (Found (0).Width - E (2)) < 3.0e-3, "gauss width");
               declare
                  A : constant RT.Value_Result :=
                    P.Peak_Area (X, Y, X (0), X (X'Last));
               begin
                  Assert
                    (A.Ok and then abs (A.Value - E (3)) < 1.0e-8,
                     "gauss area");
               end;
            else
               Assert (Natural (Res.Value) * 10 = E'Length, Name & ": count");
               for K in 0 .. Natural (Res.Value) - 1 loop
                  declare
                     W : constant Natural := 10 * K;
                     Q : constant P.Peak := Found (K);
                  begin
                     Assert (Long_Float (Q.Index) = E (W), Name & ": index");
                     Assert
                       (Long_Float (Q.Left_Base) = E (W + 5),
                        Name & ": left base");
                     Assert
                       (Long_Float (Q.Right_Base) = E (W + 6),
                        Name & ": right base");
                     Near (Q.Position, E (W + 1), 1.0e-12, Name);
                     Near (Q.Height, E (W + 2), 1.0e-12, Name);
                     Near (Q.Fit_Height, E (W + 3), 1.0e-12, Name);
                     Near (Q.Prominence, E (W + 4), 1.0e-12, Name);
                     Near (Q.Width, E (W + 7), 1.0e-12, Name);
                     Near (Q.Left_X, E (W + 8), 1.0e-12, Name);
                     Near (Q.Right_X, E (W + 9), 1.0e-12, Name);
                  end;
               end loop;
            end if;
         end;
      end loop;
      for C of Rows (Peaks_File, "find_peaks_work_len") loop
         Res := P.Find_Peaks_Work_Len (Whole (Cell (C, 2)));
         Assert
           (Res.Ok and then Long_Float (Res.Value) = List (Cell (C, 8)) (0),
            "work len");
      end loop;
   end Test_Peaks;

   procedure Test_Areas (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for C of Rows (Peaks_File, "peak_area") loop
         declare
            X : constant RT.Real_Array := List (Cell (C, 6));
            Y : constant RT.Real_Array := List (Cell (C, 7));
            A : constant RT.Value_Result :=
              P.Peak_Area (X, Y, Param (C, 0), Param (C, 1));
         begin
            Assert (A.Ok, "area");
            Near (A.Value, List (Cell (C, 8)) (0), 1.0e-12, "area");
         end;
      end loop;
      for C of Rows (Peaks_File, "peak_area_baseline") loop
         declare
            X : constant RT.Real_Array := List (Cell (C, 6));
            Y : constant RT.Real_Array := List (Cell (C, 7));
            A : constant RT.Value_Result :=
              P.Peak_Area_Baseline (X, Y, Param (C, 0), Param (C, 1));
         begin
            Assert (A.Ok, "area baseline");
            Near (A.Value, List (Cell (C, 8)) (0), 1.0e-12, "area baseline");
         end;
      end loop;
      for C of Rows (Peaks_File, "peak_area_u") loop
         declare
            X : constant RT.Real_Array := List (Cell (C, 6));
            Y : constant RT.Real_Array := List (Cell (C, 7));
            E : constant RT.Real_Array := List (Cell (C, 8));
            A : constant P.Pair_Result :=
              P.Peak_Area_U (X, Y, [Param (C, 2)], Param (C, 0), Param (C, 1));
         begin
            Assert (A.Ok, "area u");
            Near (A.Value, E (0), 1.0e-12, "area u");
            Near (A.Std_Dev, E (1), 1.0e-12, "area u std");
         end;
      end loop;
      for C of Rows (Peaks_File, "peak_area_baseline_u") loop
         declare
            X : constant RT.Real_Array := List (Cell (C, 6));
            Y : constant RT.Real_Array := List (Cell (C, 7));
            E : constant RT.Real_Array := List (Cell (C, 8));
            A : constant P.Pair_Result :=
              P.Peak_Area_Baseline_U
                (X, Y, [Param (C, 2)], Param (C, 0), Param (C, 1));
         begin
            Assert (A.Ok, "area baseline u");
            Near (A.Value, E (0), 1.0e-12, "area baseline u");
            Near (A.Std_Dev, E (1), 1.0e-12, "area baseline u std");
         end;
      end loop;
   end Test_Areas;

   procedure Test_Formulas (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for C of Rows (Peaks_File, "peak_resolution") loop
         declare
            A  : constant P.Peak :=
              (Position => Param (C, 0), Width => Param (C, 1), others => <>);
            Bp : constant P.Peak :=
              (Position => Param (C, 2), Width => Param (C, 3), others => <>);
            R  : constant RT.Value_Result := P.Peak_Resolution (A, Bp);
         begin
            Assert (R.Ok, "resolution");
            Near (R.Value, List (Cell (C, 8)) (0), 1.0e-12, "resolution");
         end;
      end loop;
      for C of Rows (Peaks_File, "peak_resolution_u") loop
         declare
            A  : constant P.Peak :=
              (Position => Param (C, 0), Width => Param (C, 1), others => <>);
            Bp : constant P.Peak :=
              (Position => Param (C, 2), Width => Param (C, 3), others => <>);
            Sp : constant RT.Real_Array := List (Cell (C, 6));
            Sw : constant RT.Real_Array := List (Cell (C, 7));
            E  : constant RT.Real_Array := List (Cell (C, 8));
            R  : constant P.Pair_Result :=
              P.Peak_Resolution_U (A, Bp, [Sp (0), Sp (1)], [Sw (0), Sw (1)]);
         begin
            Assert (R.Ok, "resolution u");
            Near (R.Value, E (0), 1.0e-12, "resolution u");
            Near (R.Std_Dev, E (1), 1.0e-12, "resolution u std");
         end;
      end loop;
      for C of Rows (Peaks_File, "noise_std") loop
         declare
            R : constant RT.Value_Result := P.Noise_Std (List (Cell (C, 7)));
         begin
            Assert (R.Ok, "noise");
            Near (R.Value, List (Cell (C, 8)) (0), 1.0e-12, "noise");
         end;
      end loop;
      for C of Rows (Peaks_File, "peak_snr") loop
         declare
            Pk : constant P.Peak := (Prominence => Param (C, 0), others => <>);
            R  : constant RT.Value_Result := P.Peak_Snr (Pk, Param (C, 1));
         begin
            Assert (R.Ok, "snr");
            Near (R.Value, List (Cell (C, 8)) (0), 1.0e-12, "snr");
         end;
      end loop;
      for C of Rows (Peaks_File, "peak_snr_u") loop
         declare
            Pk : constant P.Peak := (Prominence => Param (C, 0), others => <>);
            E  : constant RT.Real_Array := List (Cell (C, 8));
            R  : constant P.Pair_Result :=
              P.Peak_Snr_U (Pk, Param (C, 1), Param (C, 2), Param (C, 3));
         begin
            Assert (R.Ok, "snr u");
            Near (R.Value, E (0), 1.0e-12, "snr u");
            Near (R.Std_Dev, E (1), 1.0e-12, "snr u std");
         end;
      end loop;
   end Test_Formulas;

   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X   : constant RT.Real_Array := [0.0, 1.0, 2.0, 3.0, 4.0];
      Y   : constant RT.Real_Array := [1.0, 2.0, 3.0, 4.0, 5.0];
      Bl  : RT.Real_Array := Zeros (5);
      Cr  : RT.Real_Array := Zeros (5);
      Wk  : B.Work_Array (0 .. 29) := [others => 0.0];
      Pw  : P.Work_Array (0 .. 9) := [others => 0];
      Pks : P.Peak_Array (0 .. 4);
      Lim : P.Peak_Limits;
      Res : Size_Result;
   begin
      B.Baseline_Two_Ranges
        (X, Y (0 .. 3), (0.0, 1.0), (3.0, 4.0), Bl, Cr, Res);
      Is_Invalid (Res, "y");
      B.Baseline_Two_Ranges (X, Y, (1.0, 0.0), (3.0, 4.0), Bl, Cr, Res);
      Is_Invalid (Res, "left");
      B.Baseline_Polynomial (X, Y, 9, 0, Bl, Cr, Res);
      Is_Invalid (Res, "degree");
      B.Baseline_Asls (Y, -1.0, 0.1, 5, 1.0e-6, Bl, Cr, Wk, Res);
      Is_Invalid (Res, "lambda");
      B.Baseline_Asls (Y, 1.0, 1.5, 5, 1.0e-6, Bl, Cr, Wk, Res);
      Is_Invalid (Res, "p");
      B.Baseline_Blank (Y, Y (0 .. 2), 1.0, Bl, Cr, Res);
      Is_Invalid (Res, "blank");
      Lim.Width_Fraction := 0.0;
      P.Find_Peaks (X, Y, Lim, Pks, Pw, Res);
      Is_Invalid (Res, "width_fraction");
      Is_Invalid (P.Peak_Area (X, Y, 1.0, 9.0), "hi");
      Is_Invalid (P.Peak_Snr ((others => <>), 0.0), "noise");
      Is_Invalid (P.Noise_Std ([1.0]), "y");
   end Test_Invalid;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Baseline'Access, "baseline reference rows");
      Register_Routine
        (T, Test_Asls_No_Convergence'Access, "asls without convergence");
      Register_Routine (T, Test_Peaks'Access, "find_peaks reference rows");
      Register_Routine (T, Test_Areas'Access, "area reference rows");
      Register_Routine (T, Test_Formulas'Access, "peak formula rows");
      Register_Routine (T, Test_Invalid'Access, "invalid inputs");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 12: baseline and peaks");
   end Name;

end Part12_Tests;
