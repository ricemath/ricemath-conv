with Ada.Containers;
with Ada.Strings.Fixed;
with Fixture;
with Replay;
with Ricemath_Conv.Circular;
with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

procedure Part4_Replay
  (Path : String; Count : out Natural; Failed : out String)
is
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;
   use type Ada.Containers.Count_Type;

   package RT is new Ricemath_Conv.Real_Types (Real);
   package D is new Ricemath_Conv.Direct_Sums (RT);
   package C is new Ricemath_Conv.Circular (RT);
   package F is new Ricemath_Conv.Fftconv (RT);

   subtype Vec is Fixture.Float_Vectors.Vector;

   function Mode_Of (S : String) return Mode
   is (if S = "same" then Same elsif S = "valid" then Valid else Full);

   function Num (S : String) return Long_Float is
      V  : Long_Float;
      Ok : Boolean;
   begin
      Fixture.Parse_Real (S, V, Ok);
      return V;
   end Num;

   function List (S : String) return Vec is
      V  : Vec;
      Ok : Boolean;
   begin
      Fixture.Parse_List (S, V, Ok);
      return V;
   end List;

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

   --  The tolerance rule of a row: elem:K per value, or norm:K.
   function Passes
     (Got, Want, Scale : Vec; Tol : String; Per : Positive) return Boolean
   is
      Colon : constant Natural := Ada.Strings.Fixed.Index (Tol, ":");
      K     : constant Long_Float := Num (Tol (Colon + 1 .. Tol'Last));
      Is_El : constant Boolean := Tol (Tol'First .. Colon - 1) = "elem";
      Gf    : Vec;
      Wf    : Vec;
   begin
      if Got.Length < Want.Length then
         return False;
      end if;
      for I in 1 .. Natural (Want.Length) loop
         if Replay.Is_Finite (Want (I)) then
            Gf.Append (Got (I));
            Wf.Append (Want (I));
            if Is_El then
               declare
                  Si : constant Positive := (I - 1) / Per + 1;
                  S  : constant Long_Float :=
                    (if Scale.Length = 1 then Scale (1) else Scale (Si));
               begin
                  if not Replay.Within (Got (I), Want (I), K, S, Eps, Tiny)
                  then
                     return False;
                  end if;
               end;
            end if;
         elsif not Replay.Same_Class (Got (I), Want (I)) then
            return False;
         end if;
      end loop;
      return
        Is_El
        or else Replay.Norm_Of_Differences (Gf, Wf)
                <= K * (Eps * Scale (1) + Tiny);
   end Passes;

   procedure Run_Row (Row : Fixture.String_Vectors.Vector; T : Fixture.Table)
   is
      function Field (N : String) return String
      is (Row (Fixture.Col (T, N)));

      Fn      : constant String := Field ("function");
      Cmplx   : constant Boolean := Field ("kind") = "c";
      M       : constant Mode := Mode_Of (Field ("mode"));
      Want_E  : constant String := Field ("error");
      Id      : constant String :=
        Fn & " " & Field ("case") & " " & Field ("mode");
      Xv      : constant Vec := List (Field ("x"));
      Kv      : constant Vec := List (Field ("k"));
      Out_Len : constant Natural := Natural'Value (Field ("out"));
      Res     : Size_Result;
      Gotv    : Vec;

      function Scratch_Len (Nx, Nk : Natural) return Natural is
         R : constant Size_Result := Fft_Scratch_Len (Size (Nx), Size (Nk));
      begin
         return (if R.Ok then Natural (R.Value) else 0);
      end Scratch_Len;
   begin
      if Fn
         not in "convolve"
              | "correlate"
              | "circular_convolve"
              | "circular_correlate"
              | "fftconvolve"
              | "fftcorrelate"
      then
         return;
      end if;
      Rows_Seen := Rows_Seen + 1;
      if Cmplx then
         declare
            X : constant RT.Complex_Array := Cplx (Xv);
            K : constant RT.Complex_Array := Cplx (Kv);
            O : RT.Complex_Array (0 .. Out_Len - 1) := [others => RT.Zero];
            S : RT.Complex_Array
                  (0 .. Scratch_Len (X'Length, K'Length) - 1) :=
              [others => RT.Zero];
         begin
            if Fn = "convolve" then
               D.Convolve (X, K, M, O, Res);
            elsif Fn = "correlate" then
               D.Correlate (X, K, M, O, Res);
            elsif Fn = "circular_convolve" then
               C.Circular_Convolve (X, K, O, Res);
            elsif Fn = "circular_correlate" then
               C.Circular_Correlate (X, K, O, Res);
            elsif Fn = "fftconvolve" then
               F.Fftconvolve (X, K, M, O, S, Res);
            else
               F.Fftcorrelate (X, K, M, O, S, Res);
            end if;
            Gotv := Flat (O);
         end;
      else
         declare
            X : constant RT.Real_Array := Reals (Xv);
            K : constant RT.Real_Array := Reals (Kv);
            O : RT.Real_Array (0 .. Out_Len - 1) := [others => 0.0];
            S : RT.Complex_Array
                  (0 .. Scratch_Len (X'Length, K'Length) - 1) :=
              [others => RT.Zero];
         begin
            if Fn = "convolve" then
               D.Convolve (X, K, M, O, Res);
            elsif Fn = "correlate" then
               D.Correlate (X, K, M, O, Res);
            elsif Fn = "circular_convolve" then
               C.Circular_Convolve (X, K, O, Res);
            elsif Fn = "circular_correlate" then
               C.Circular_Correlate (X, K, O, Res);
            elsif Fn = "fftconvolve" then
               F.Fftconvolve (X, K, M, O, S, Res);
            else
               F.Fftcorrelate (X, K, M, O, S, Res);
            end if;
            Gotv := Flat (O);
         end;
      end if;
      if Want_E = "-" then
         if not Res.Ok then
            Fail (Id & " error");
         elsif not Passes
                     (Gotv,
                      List (Field ("o")),
                      List (Field ("scale")),
                      Field ("tol"),
                      (if Cmplx then 2 else 1))
         then
            Fail (Id & " value");
         end if;
      elsif Want_E = "NoValue" then
         if Res.Ok or else Res.Failure.Kind /= No_Value then
            Fail (Id & " NoValue");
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
end Part4_Replay;
