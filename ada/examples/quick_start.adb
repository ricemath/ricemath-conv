with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Conv;
with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

procedure Quick_Start is
   use Ricemath_Conv;
   use type Ricemath_Conv.Modes.Size;

   package RT is new Ricemath_Conv.Real_Types (Long_Float);
   package Sums is new Ricemath_Conv.Direct_Sums (RT);

   Signal : constant RT.Real_Array := [1.0, 2.0, 3.0];
   Kernel : constant RT.Real_Array := [1.0, 1.0];
   Size   : constant Modes.Size_Result :=
     Modes.Output_Len (Signal'Length, Kernel'Length, Full);

   procedure Show (Label : String; Values : RT.Real_Array) is
   begin
      Ada.Text_IO.Put (Label & "=");
      for I in Values'Range loop
         Ada.Long_Float_Text_IO.Put
           (Values (I), Fore => 1, Aft => 1, Exp => 0);
         Ada.Text_IO.Put (if I = Values'Last then "" else " ");
      end loop;
      Ada.Text_IO.New_Line;
   end Show;
begin
   if Size.Ok then
      declare
         Result : Modes.Size_Result;
         Output : RT.Real_Array (0 .. Natural (Size.Value) - 1) :=
           [others => 0.0];
      begin
         Ada.Text_IO.Put_Line
           ("samples="
            & Ada.Strings.Fixed.Trim (Size.Value'Image, Ada.Strings.Left));
         Sums.Convolve (Signal, Kernel, Full, Output, Result);
         Show ("convolve", Output);
         Sums.Correlate (Signal, Kernel, Full, Output, Result);
         Show ("correlate", Output);
      end;
   end if;

   --  Valid mode needs a kernel that is not longer than the signal.
   declare
      Bad : constant Modes.Size_Result := Modes.Output_Len (1, 2, Valid);
   begin
      if not Bad.Ok then
         Ada.Text_IO.Put_Line ("error: " & Display (Bad.Failure));
      end if;
   end;
end Quick_Start;
