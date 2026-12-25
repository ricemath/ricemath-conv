with Ada.Containers;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Conv.Auto;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

--  Part 13 tests: Convolve_Axis and Correlate_Axis replay the rows of
--  tests/data/axis.tsv (Long_Float) and tests/data/axis_f32.tsv (Float) at
--  the tolerance of the Rust test (tests/axis.rs): elem:K and norm:K with
--  the scale of the lane, and every error row names its input. The gate
--  runs the tests in the repository root.

package body Part13_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   subtype Vec is Fixture.Float_Vectors.Vector;

   function Num (Text : String) return Long_Float is
      V  : Long_Float;
      Ok : Boolean;
   begin
      Fixture.Parse_Real (Text, V, Ok);
      return V;
   end Num;

   function List (Text : String) return Vec is
      V  : Vec;
      Ok : Boolean;
   begin
      Fixture.Parse_List (Text, V, Ok);
      return V;
   end List;

   function Len (V : Vec) return Natural
   is (Natural (Ada.Containers.Count_Type'(V.Length)));

   --  The text of lane J (0 based) of a list separated by semicolons; the
   --  whole text when it has no semicolon.
   function Lane_Text (Text : String; J : Natural) return String is
      First : Natural := Text'First;
      Count : Natural := 0;
   begin
      for I in Text'Range loop
         if Text (I) = ';' then
            if Count = J then
               return Text (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Text (First .. Text'Last);
   end Lane_Text;

   function Mode_Of (Text : String) return Mode
   is (if Text = "full" then Full elsif Text = "same" then Same else Valid);

   generic
      type Real is digits <>;
      Eps : Long_Float;
      Tiny : Long_Float;
   procedure Replay_File (Path : String);

   procedure Replay_File (Path : String) is
      package RT is new Ricemath_Conv.Real_Types (Real);
      package A is new Ricemath_Conv.Auto (RT);

      R : constant Fixture.Read_Result := Fixture.Read_File (Path);

      function Reals (V : Vec) return RT.Real_Array is
         Y : RT.Real_Array (0 .. Len (V) - 1);
      begin
         for I in Y'Range loop
            Y (I) := Real (V.Element (I + 1));
         end loop;
         return Y;
      end Reals;

      function Cplx (V : Vec) return RT.Complex_Array is
         Y : RT.Complex_Array (0 .. Len (V) / 2 - 1);
      begin
         for I in Y'Range loop
            Y (I) :=
              (Re => Real (V.Element (2 * I + 1)),
               Im => Real (V.Element (2 * I + 2)));
         end loop;
         return Y;
      end Cplx;

      --  Rows and columns of a row of the table; an error row can hold a
      --  size that is not a Natural: it is clamped by the caller.
      function Dim (Text : String) return Natural is
      begin
         return Natural'Value (Text);
      exception
         when Constraint_Error =>
            return Natural'Last;
      end Dim;

      --  The bound of one lane: Got and Want hold the lane in output order.
      function Lane_Ok (Got, Want, Scale : Vec; Tol : String) return Boolean is
         Colon   : constant Natural := Ada.Strings.Fixed.Index (Tol, ":");
         K       : constant Long_Float := Num (Tol (Colon + 1 .. Tol'Last));
         Kind    : constant String := Tol (Tol'First .. Colon - 1);
         Step    : constant Natural :=
           Natural'Max (1, Len (Got) / Natural'Max (1, Len (Scale)));
         Diffs_G : Vec;
         Diffs_W : Vec;
      begin
         if Len (Got) /= Len (Want) then
            return False;
         end if;
         for I in 1 .. Len (Got) loop
            declare
               S : constant Long_Float :=
                 Scale.Element (Natural'Min (Len (Scale), (I - 1) / Step + 1));
            begin
               if Kind = "elem" then
                  if not Replay.Value_Ok (Got (I), Want (I), K, S, Eps, Tiny)
                  then
                     return False;
                  end if;
               elsif Replay.Is_Finite (Want (I)) then
                  Diffs_G.Append (Got (I));
                  Diffs_W.Append (Want (I));
               end if;
            end;
         end loop;
         return
           Kind = "elem"
           or else Replay.Norm_Of_Differences (Diffs_G, Diffs_W)
                   <= K * (Eps * Scale (1) + Tiny);
      end Lane_Ok;

      Seen : Natural := 0;

      procedure Run_Row (Row : Fixture.String_Vectors.Vector) is
         --  The header of the file is a comment: the columns are fixed.
         function Field (N : String) return String
         is (Row
               ((if N = "function"
                 then 1
                 elsif N = "case"
                 then 2
                 elsif N = "kind"
                 then 3
                 elsif N = "mode"
                 then 4
                 elsif N = "param"
                 then 5
                 elsif N = "x"
                 then 6
                 elsif N = "k"
                 then 7
                 elsif N = "out"
                 then 8
                 elsif N = "error"
                 then 9
                 elsif N = "o"
                 then 10
                 elsif N = "tol"
                 then 11
                 elsif N = "scale"
                 then 12
                 elsif N = "rows"
                 then 14
                 elsif N = "cols"
                 then 15
                 else 16)));

         Id       : constant String :=
           Field ("function") & " " & Field ("case");
         Cmplx    : constant Boolean := Field ("kind") = "c";
         Want_E   : constant String := Field ("error");
         Param    : constant String := Field ("param");
         Rows     : constant Natural := Dim (Field ("rows"));
         Cols     : constant Natural := Dim (Field ("cols"));
         Axis     : constant Natural := Dim (Field ("axis"));
         Xv       : constant Vec := List (Field ("x"));
         Kv       : constant Vec := List (Field ("k"));
         Out_Len  : constant Natural := Dim (Field ("out"));
         Mo       : constant Mode := Mode_Of (Field ("mode"));
         Conv     : constant Boolean := Field ("function") = "convolve_axis";
         Res      : Size_Result;
         Got      : Vec;
         N_Axis   : constant Natural :=
           (if Axis = 0
            then Natural'Min (Rows, 40)
            else Natural'Min (Cols, 40));
         Nk       : constant Natural :=
           (if Kv.Is_Empty
            then 1
            else (if Cmplx then Len (Kv) / 2 else Len (Kv)));
         Need     : constant Size_Result :=
           Fft_Scratch_Len (Size (Natural'Max (1, N_Axis)), Size (Nk));
         Scr_Len  : constant Natural :=
           Natural (Need.Value) - (if Param = "scratch" then 1 else 0);
         Lane_Len : constant Natural := (if Param = "lane" then 1 else 128);
      begin
         if Field ("function") /= "convolve_axis"
           and then Field ("function") /= "correlate_axis"
         then
            return;
         end if;
         Seen := Seen + 1;
         if Cmplx then
            declare
               X : constant RT.Complex_Array := Cplx (Xv);
               K : constant RT.Complex_Array := Cplx (Kv);
               Y : RT.Complex_Array (0 .. Out_Len - 1) := [others => RT.Zero];
               C : RT.Complex_Array (0 .. Scr_Len - 1) := [others => RT.Zero];
               L : RT.Complex_Array (0 .. Lane_Len - 1) := [others => RT.Zero];
            begin
               if Conv then
                  A.Convolve_Axis (X, Rows, Cols, Axis, K, Mo, Y, C, L, Res);
               else
                  A.Correlate_Axis (X, Rows, Cols, Axis, K, Mo, Y, C, L, Res);
               end if;
               for Z of Y loop
                  Got.Append (Long_Float (Z.Re));
                  Got.Append (Long_Float (Z.Im));
               end loop;
            end;
         else
            declare
               X : constant RT.Real_Array := Reals (Xv);
               K : constant RT.Real_Array := Reals (Kv);
               Y : RT.Real_Array (0 .. Out_Len - 1) := [others => 0.0];
               C : RT.Complex_Array (0 .. Scr_Len - 1) := [others => RT.Zero];
               L : RT.Real_Array (0 .. Lane_Len - 1) := [others => 0.0];
            begin
               if Conv then
                  A.Convolve_Axis (X, Rows, Cols, Axis, K, Mo, Y, C, L, Res);
               else
                  A.Correlate_Axis (X, Rows, Cols, Axis, K, Mo, Y, C, L, Res);
               end if;
               for Z of Y loop
                  Got.Append (Long_Float (Z));
               end loop;
            end;
         end if;
         if Want_E /= "-" then
            Assert
              (not Res.Ok
               and then Res.Failure.Kind = Invalid_Input
               and then "InvalidInput:" & Image (Res.Failure.Name) = Want_E,
               Id & ": expected " & Want_E);
            return;
         end if;
         Assert (Res.Ok, Id & ": unexpected error");
         Assert (Res.Value = Size (Out_Len), Id & ": length");
         declare
            Want  : constant Vec := List (Field ("o"));
            Per   : constant Natural := (if Cmplx then 2 else 1);
            M_Len : constant Natural :=
              Len (Want)
              / Per
              / Natural'Max (1, (if Axis = 0 then Cols else Rows));
            Lanes : constant Natural := (if Axis = 0 then Cols else Rows);
         begin
            for J in 0 .. Lanes - 1 loop
               declare
                  G : Vec;
                  W : Vec;
               begin
                  for I in 0 .. M_Len - 1 loop
                     declare
                        P : constant Natural :=
                          (if Axis = 0 then I * Cols + J else J * M_Len + I);
                     begin
                        for Q in 1 .. Per loop
                           G.Append (Got (P * Per + Q));
                           W.Append (Want (P * Per + Q));
                        end loop;
                     end;
                  end loop;
                  Assert
                    (Lane_Ok
                       (G,
                        W,
                        List (Lane_Text (Field ("scale"), J)),
                        Lane_Text (Field ("tol"), J)),
                     Id & ": lane" & J'Image);
               end;
            end loop;
         end;
      end Run_Row;
   begin
      Assert (R.Ok, Path & " cannot be read");
      for Row of R.Data.Rows loop
         Run_Row (Row);
      end loop;
      Assert (Seen > 10, Path & ": too few axis rows");
   end Replay_File;

   procedure Replay64 is new
     Replay_File (Long_Float, Long_Float'Model_Epsilon, 2.0**(-1022));
   procedure Replay32 is new
     Replay_File (Float, Long_Float (Float'Model_Epsilon), 2.0**(-126));

   procedure Test_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay64 ("tests/data/axis.tsv");
   end Test_F64;

   procedure Test_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay32 ("tests/data/axis_f32.tsv");
   end Test_F32;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_F64'Access, "axis reference rows f64");
      Register_Routine (T, Test_F32'Access, "axis reference rows f32");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 13: axis forms");
   end Name;

end Part13_Tests;
