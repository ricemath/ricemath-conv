with Ada.Characters.Latin_1;
with Ada.Containers;
with Ada.Text_IO;

package body Fixture is

   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   --  A call, so that the compiler does not fold the overflow.
   function Largest return Long_Float
   is (Long_Float'Last);

   function Fail (Line : Natural; Text : String) return Read_Result
   is (Ok => False, Line => Line, Message => To_Unbounded_String (Text));

   --  The fields of a line, split at the tabs.
   function Split (Line : String; Separator : Character)
     return String_Vectors.Vector
   is
      Result : String_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Separator then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   --  Adds one line to the state. The state keeps its first error.
   procedure Feed
     (State : in out Read_Result; Raw : String; Number : Positive)
   is
      Last : constant Natural :=
        (if Raw'Length > 0 and then Raw (Raw'Last) = Ada.Characters.Latin_1.CR
         then Raw'Last - 1
         else Raw'Last);
      Line : constant String := Raw (Raw'First .. Last);
   begin
      if not State.Ok
        or else (Line'Length > 0 and then Line (Line'First) = '#')
      then
         return;
      end if;
      declare
         Fields : constant String_Vectors.Vector := Split (Line, Tab);
      begin
         if State.Data.Columns.Is_Empty then
            State.Data.Columns := Fields;
         elsif Fields.Length /= State.Data.Columns.Length then
            State :=
              Fail
                (Number,
                 "fixture line"
                 & Natural'Image (Number)
                 & ": got"
                 & Ada.Containers.Count_Type'Image (Fields.Length)
                 & " fields, want"
                 & Ada.Containers.Count_Type'Image
                     (State.Data.Columns.Length));
         else
            State.Data.Rows.Append (Fields);
         end if;
      end;
   end Feed;

   function Finish (State : Read_Result) return Read_Result
   is (if State.Ok and then State.Data.Columns.Is_Empty
       then Fail (0, "fixture has no header")
       else State);

   function Read_Text (Content : String) return Read_Result is
      State  : Read_Result := (Ok => True, Data => <>);
      First  : Positive := Content'First;
      Number : Natural := 0;
   begin
      for I in Content'Range loop
         if Content (I) = Ada.Characters.Latin_1.LF then
            Number := Number + 1;
            Feed (State, Content (First .. I - 1), Number);
            First := I + 1;
         end if;
      end loop;
      if First <= Content'Last then
         Feed (State, Content (First .. Content'Last), Number + 1);
      end if;
      return Finish (State);
   end Read_Text;

   function Read_File (Path : String) return Read_Result is
      File   : Ada.Text_IO.File_Type;
      State  : Read_Result := (Ok => True, Data => <>);
      Number : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Number := Number + 1;
         Feed (State, Ada.Text_IO.Get_Line (File), Number);
      end loop;
      Ada.Text_IO.Close (File);
      return Finish (State);
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         return Fail (0, "read fixture: " & Path);
   end Read_File;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   procedure Parse_Real
     (Field : String; Value : out Long_Float; Ok : out Boolean)
   is
      Zero : constant Long_Float := 0.0;
      Last : constant Long_Float := Largest;
      Inf  : constant Long_Float := Last * 2.0;
   begin
      Ok := True;
      Value := 0.0;
      if Field = "nan" or else Field = "NaN" then
         Value := Inf - Inf;
      elsif Field = "inf" or else Field = "+inf" then
         Value := Inf;
      elsif Field = "-inf" then
         Value := -Inf;
      elsif Field'Length = 0 then
         Ok := False;
      else
         Value := Long_Float'Value (Field) + Zero;
      end if;
   exception
      when Constraint_Error =>
         Ok := False;
   end Parse_Real;

   procedure Parse_List
     (Field : String; Values : out Float_Vectors.Vector; Ok : out Boolean) is
   begin
      Values.Clear;
      Ok := True;
      if Field = "empty" or else Field = "-" then
         return;
      end if;
      for Item of Split (Field, ',') loop
         declare
            V : Long_Float;
         begin
            Parse_Real (Item, V, Ok);
            if not Ok then
               return;
            end if;
            Values.Append (V);
         end;
      end loop;
   end Parse_List;

end Fixture;
