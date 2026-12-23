--  The error and result types, and the public constants, of the crate.
--  An error is a value, not an exception. The texts equal src/error.rs.

package Ricemath_Conv
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.2";

   Max_Text : constant := 96;

   subtype Text_Length is Natural range 0 .. Max_Text;

   --  A fixed-size text, so that an error needs no heap.
   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := (others => ' ');
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   is (T.Data (1 .. T.Length));

   type Error_Kind is (Invalid_Input, No_Value);

   --  Invalid_Input: an argument is not valid. Name is the argument as
   --  in the signature. No_Value: the arguments are valid, but a length
   --  or a count does not fit.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;

         when No_Value =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with
     Pre  => Name'Length <= Max_Text and then Reason'Length <= Max_Text,
     Post => Invalid'Result.Kind = Invalid_Input;

   function Too_Large return Error
   with Post => Too_Large'Result.Kind = No_Value;

   --  The text of the Rust Display of the error.
   function Display (E : Error) return String
   with
     Pre =>
       E.Reason.Length <= Max_Text - 32
       and then (E.Kind = No_Value or else E.Name.Length <= 32);

   --  The outcome of a function that gives no value.
   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Mode is (Full, Same, Valid);

   type Method is (Direct, Fft, Overlap_Add);

end Ricemath_Conv;
