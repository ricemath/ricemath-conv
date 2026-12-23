with AUnit.Assertions;
with Fixture;
with Ricemath_Conv.Modes;

package body Mode_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   Max : constant Size := Size'Last;

   --  The lengths are exact integers: the f32 and f64 replays of the Rust
   --  tests use the same rows, so one replay covers both.

   function Parse (S : String) return Size is
      V : Size := 0;
   begin
      for C of S loop
         V := V * 10 + Size (Character'Pos (C) - Character'Pos ('0'));
      end loop;
      return V;
   end Parse;

   function Mode_Of (S : String) return Mode
   is (if S = "same" then Same elsif S = "valid" then Valid else Full);

   --  The N-th item of a comma list.
   function Item (Args : String; N : Positive) return String is
      First : Positive := Args'First;
      Count : Positive := 1;
   begin
      for I in Args'Range loop
         if Args (I) = ',' then
            if Count = N then
               return Args (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Args (First .. Args'Last);
   end Item;

   function Run (Name, Args : String) return Size_Result is
   begin
      if Name = "output_len" then
         return
           Output_Len
             (Parse (Item (Args, 1)),
              Parse (Item (Args, 2)),
              Mode_Of (Item (Args, 3)));
      elsif Name = "fft_len" then
         return Fft_Len (Parse (Item (Args, 1)), Parse (Item (Args, 2)));
      elsif Name = "fft_scratch_len" then
         return
           Fft_Scratch_Len (Parse (Item (Args, 1)), Parse (Item (Args, 2)));
      elsif Name = "oa_block_len" then
         return Oa_Block_Len (Parse (Item (Args, 1)), Parse (Item (Args, 2)));
      elsif Name = "oa_scratch_len" then
         return
           Oa_Scratch_Len (Parse (Item (Args, 1)), Parse (Item (Args, 2)));
      elsif Name = "stream_scratch_len" then
         return
           Stream_Scratch_Len (Parse (Item (Args, 1)), Parse (Item (Args, 2)));
      else
         return Wiener_Scratch_Len (Parse (Args));
      end if;
   end Run;

   function Is_Mode_Function (Name : String) return Boolean
   is (Name
       in "output_len"
        | "fft_len"
        | "fft_scratch_len"
        | "oa_block_len"
        | "oa_scratch_len"
        | "stream_scratch_len"
        | "wiener_scratch_len");

   --  Every exact row of the seven functions: the value, or the error
   --  kind and the input name.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R     : constant Fixture.Read_Result :=
        Fixture.Read_File ("tests/fixtures/exact.tsv");
      Count : Natural := 0;
   begin
      Assert (R.Ok, "exact.tsv does not read");
      declare
         Fn : constant Natural := Fixture.Col (R.Data, "function");
         Ar : constant Natural := Fixture.Col (R.Data, "args");
         Er : constant Natural := Fixture.Col (R.Data, "error");
         Va : constant Natural := Fixture.Col (R.Data, "value");
      begin
         for Row of R.Data.Rows loop
            if Is_Mode_Function (Row (Fn)) then
               declare
                  Got  : constant Size_Result := Run (Row (Fn), Row (Ar));
                  Want : constant String := Row (Er);
                  Id   : constant String := Row (Fn) & " " & Row (Ar);
               begin
                  Count := Count + 1;
                  if Want = "-" then
                     Assert (Got.Ok, "unexpected error: " & Id);
                     Assert
                       (Got.Value = Parse (Row (Va)), "value differs: " & Id);
                  elsif Want = "NoValue" then
                     Assert
                       (not Got.Ok and then Got.Failure.Kind = No_Value,
                        "NoValue wanted: " & Id);
                  else
                     Assert
                       (not Got.Ok
                        and then Got.Failure.Kind = Invalid_Input
                        and then "InvalidInput:" & Image (Got.Failure.Name)
                                 = Want,
                        "InvalidInput wanted: " & Id);
                  end if;
               end;
            end if;
         end loop;
      end;
      Assert (Count = 330 + 5 * 110 + 11, "rows replayed:" & Count'Image);
   end Test_Replay;

   procedure Test_Windows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      W : Window_Result := Window (10, 4, Full);
   begin
      Assert (W.Ok and then W.Start = 0 and then W.Length = 13, "full");
      W := Window (10, 4, Same);
      Assert (W.Ok and then W.Start = 1 and then W.Length = 10, "same 4");
      W := Window (10, 5, Same);
      Assert (W.Ok and then W.Start = 2 and then W.Length = 10, "same 5");
      W := Window (10, 4, Valid);
      Assert (W.Ok and then W.Start = 3 and then W.Length = 7, "valid");
      W := Window (3, 7, Same);
      Assert (W.Ok and then W.Start = 3 and then W.Length = 3, "same long");
      W := Window (3, 7, Valid);
      Assert
        (not W.Ok and then Image (W.Failure.Name) = "nk", "valid too long");
      W := Window (Max, 2, Full);
      Assert (not W.Ok and then W.Failure.Kind = No_Value, "full overflow");
      Assert (Output_Len (Max, 1, Full).Value = Max, "max full");
   end Test_Windows;

   function Named (R : Window_Result; N : String) return Boolean
   is (not R.Ok
       and then R.Failure.Kind = Invalid_Input
       and then Image (R.Failure.Name) = N);

   procedure Test_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      W : constant Window_Result := Check_Linear (5, 3, Same, 5);
      S : constant Size_Result := Stream_Scratch_Len (1, 0);
      F : constant Size_Result := Fft_Len (Max, 1);
   begin
      Assert (not F.Ok and then F.Failure.Kind = No_Value, "fft_len overflow");
      Assert (W.Ok and then W.Start = 1 and then W.Length = 5, "same ok");
      Assert (Named (Check_Linear (0, 3, Full, 9), "x"), "x empty");
      Assert (Named (Check_Linear (5, 0, Full, 9), "k"), "k empty");
      Assert (Named (Check_Linear (2, 3, Valid, 9), "k"), "k long");
      Assert (Named (Check_Linear (5, 3, Full, 6), "out"), "out short");
      Assert (not S.Ok and then Image (S.Failure.Name) = "block", "block 0");
   end Test_Checks;

   procedure Test_Examples (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Size_Result := Wiener_Scratch_Len (3);
   begin
      Assert (Fft_Len (10, 7).Value = 16, "fft_len");
      Assert (Fft_Scratch_Len (10, 7).Value = 40, "fft_scratch_len");
      Assert (Oa_Block_Len (1500, 100).Value = 1024, "oa_block_len");
      Assert (Oa_Block_Len (10, 7).Value = 16, "oa_block_len small");
      Assert (Oa_Scratch_Len (1500, 100).Value = 2560, "oa_scratch_len");
      Assert (Stream_Scratch_Len (9, 56).Value = 160, "stream_scratch_len");
      Assert (Wiener_Scratch_Len (64).Value = 160, "wiener_scratch_len");
      Assert (not Wiener_Scratch_Len (0).Ok, "wiener 0");
      Assert
        (not E.Ok
         and then Display (E.Failure)
                  = "invalid input ny: must be a power of two",
         "wiener text");
   end Test_Examples;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "mode fixture replay");
      Register_Routine (T, Test_Windows'Access, "mode windows");
      Register_Routine (T, Test_Checks'Access, "mode checks and overflow");
      Register_Routine (T, Test_Examples'Access, "mode doc examples");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_conv part 3: mode");
   end Name;

end Mode_Tests;
