package body Ricemath_Conv
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function Invalid (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Reason => To_Text (Reason),
         Name   => To_Text (Name));
   end Invalid;

   function Too_Large return Error is
   begin
      return
        (Kind   => No_Value,
         Reason => To_Text ("a length does not fit in usize"));
   end Too_Large;

   function Display (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return
              "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when No_Value =>
            return "no value: " & Image (E.Reason);
      end case;
   end Display;

end Ricemath_Conv;
