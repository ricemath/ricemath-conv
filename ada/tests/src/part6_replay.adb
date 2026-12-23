with Ada.Containers;
with Ada.Strings.Fixed;
with Fixture;
with Replay;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;
with Ricemath_Conv.Stream;

procedure Part6_Replay
  (Path : String; Count : out Natural; Failed : out String)
is
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;
   use type Ada.Containers.Count_Type;

   package RT is new Ricemath_Conv.Real_Types (Real);
   package S is new Ricemath_Conv.Stream (RT);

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

   Vec_Empty : constant Vec := Fixture.Float_Vectors.Empty_Vector;

   function Len (V : Vec) return Natural
   is (Natural (Ada.Containers.Count_Type'(V.Length)));

   function Reals (V : Vec) return RT.Real_Array is
      R : RT.Real_Array (0 .. Len (V) - 1);
   begin
      for I in R'Range loop
         R (I) := Real (V.Element (I + 1));
      end loop;
      return R;
   end Reals;

   function Cplx (V : Vec) return RT.Complex_Array is
      R : RT.Complex_Array (0 .. Len (V) / 2 - 1);
   begin
      for I in R'Range loop
         R (I) :=
           (Re => Real (V.Element (2 * I + 1)),
            Im => Real (V.Element (2 * I + 2)));
      end loop;
      return R;
   end Cplx;

   function Flat (R : RT.Real_Array) return Vec is
      V : Vec;
   begin
      for X of R loop
         V.Append (Long_Float (X));
      end loop;
      return V;
   end Flat;

   function Flat (R : RT.Complex_Array) return Vec is
      V : Vec;
   begin
      for X of R loop
         V.Append (Long_Float (X.Re));
         V.Append (Long_Float (X.Im));
      end loop;
      return V;
   end Flat;

   Rows_Seen : Natural := 0;
   First_Bad : String (Failed'Range) := [others => ' '];
   Bad       : Boolean := False;

   procedure Fail (Id : String) is
   begin
      if not Bad then
         Bad := True;
         Ada.Strings.Fixed.Move (Id, First_Bad);
      end if;
   end Fail;

   --  The norm rule of a row: norm:K, over the finite expected values;
   --  an expected value that is not finite needs the same class.
   function Passes (Got, Want, Scale : Vec; Tol : String) return Boolean is
      Colon : constant Natural := Ada.Strings.Fixed.Index (Tol, ":");
      K     : constant Long_Float := Num (Tol (Colon + 1 .. Tol'Last));
      Gf    : Vec;
      Wf    : Vec;
   begin
      if Tol (Tol'First .. Colon - 1) /= "norm"
        or else Got.Length < Want.Length
      then
         return False;
      end if;
      for I in 1 .. Natural (Want.Length) loop
         if Replay.Is_Finite (Want (I)) then
            Gf.Append (Got (I));
            Wf.Append (Want (I));
         elsif not Replay.Same_Class (Got (I), Want (I)) then
            return False;
         end if;
      end loop;
      return
        Replay.Norm_Of_Differences (Gf, Wf) <= K * (Eps * Scale (1) + Tiny);
   end Passes;

   --  The scratch of the row: Stream_Scratch_Len, or one value when the
   --  length helper gives an error.
   function Scratch_Len (Nk, Block : Natural) return Natural is
      R : constant Size_Result := Stream_Scratch_Len (Size (Nk), Size (Block));
   begin
      return (if R.Ok then Natural (R.Value) else 1);
   end Scratch_Len;

   procedure Run_Row (Row : Fixture.String_Vectors.Vector; T : Fixture.Table)
   is
      function Field (N : String) return String
      is (Row (Fixture.Col (T, N)));

      Cmplx   : constant Boolean := Field ("kind") = "c";
      Want_E  : constant String := Field ("error");
      Id      : constant String := "overlap_save " & Field ("case");
      Mine    : constant Boolean := Field ("function") = "overlap_save";
      Xv      : constant Vec :=
        (if Mine then List (Field ("x")) else Vec_Empty);
      Kv      : constant Vec :=
        (if Mine then List (Field ("k")) else Vec_Empty);
      Block   : constant Natural :=
        (if Mine then Natural'Value (Field ("param")) else 0);
      Out_Len : constant Natural :=
        (if Mine then Natural'Value (Field ("out")) else 0);
      Res     : Size_Result;
      Gotv    : Vec;
   begin
      if not Mine then
         return;
      end if;
      Rows_Seen := Rows_Seen + 1;
      if Cmplx then
         declare
            X : constant RT.Complex_Array := Cplx (Xv);
            K : constant RT.Complex_Array := Cplx (Kv);
            Y : RT.Complex_Array (0 .. Out_Len - 1) := [others => RT.Zero];
            C : aliased RT.Complex_Array :=
              [0 .. Scratch_Len (K'Length, Block) - 1 => RT.Zero];
            H : aliased RT.Complex_Array :=
              [0 .. Natural'Max (K'Length, 1) - 2 => RT.Zero];
         begin
            S.Complex_Samples.Overlap_Save_All
              (X, K, Size (Block), Y, C, H, Res);
            Gotv := Flat (Y);
         end;
      else
         declare
            X : constant RT.Real_Array := Reals (Xv);
            K : constant RT.Real_Array := Reals (Kv);
            Y : RT.Real_Array (0 .. Out_Len - 1) := [others => 0.0];
            C : aliased RT.Complex_Array :=
              [0 .. Scratch_Len (K'Length, Block) - 1 => RT.Zero];
            H : aliased RT.Real_Array :=
              [0 .. Natural'Max (K'Length, 1) - 2 => 0.0];
         begin
            S.Real_Samples.Overlap_Save_All (X, K, Size (Block), Y, C, H, Res);
            Gotv := Flat (Y);
         end;
      end if;
      if Want_E = "-" then
         if not Res.Ok then
            Fail (Id & " error");
         elsif not Passes
                     (Gotv,
                      List (Field ("o")),
                      List (Field ("scale")),
                      Field ("tol"))
         then
            Fail (Id & " value");
         end if;
      elsif Res.Ok
        or else Res.Failure.Kind /= Invalid_Input
        or else "InvalidInput:" & Image (Res.Failure.Name) /= Want_E
      then
         Fail (Id & " " & Want_E);
      end if;
   end Run_Row;

   R : constant Fixture.Read_Result := Fixture.Read_File (Path);
begin
   Failed := [others => ' '];
   if not R.Ok then
      Count := 0;
      Ada.Strings.Fixed.Move ("fixture does not read", Failed);
      return;
   end if;
   for Row of R.Data.Rows loop
      Run_Row (Row, R.Data);
   end loop;
   Count := Rows_Seen;
   Ada.Strings.Fixed.Move (First_Bad, Failed);
end Part6_Replay;
