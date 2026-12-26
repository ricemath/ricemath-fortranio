with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Command_Line;
with Ricemath_Fortranio.List;
with Ricemath_Fortranio;

--  Each input that the list-directed module rejects raises Fortranio_Error, and the message has the kind and the
--  name of the argument. Empty and truncated input is included.
procedure Errors_Io_Modules is
   use Ricemath_Fortranio;
   package L renames Ricemath_Fortranio.List;

   Failures : Natural := 0;

   procedure Expect (Name, Text : String; Kind : L.Kind; Error_Kind, Argument : String; Count : Positive := 2) is
      Kinds  : constant L.Kind_Array (1 .. Count) := [others => (Kind, 4)];
      Values : L.Value_Array (1 .. Count);
      Set    : L.Flag_Array (1 .. Count);
   begin
      L.Read_List (Text, Kinds, Values, Set);
      Failures := Failures + 1;
      Ada.Text_IO.Put_Line ("FAIL " & Name & ": no exception");
   exception
      when E : Fortranio_Error =>
         declare
            Message : constant String := Ada.Exceptions.Exception_Message (E);
         begin
            if Ada.Strings.Fixed.Index (Message, Error_Kind & ": argument " & Argument & ":") /= 1 then
               Failures := Failures + 1;
               Ada.Text_IO.Put_Line ("FAIL " & Name & ": message " & Message);
            end if;
         end;
   end Expect;

begin
   Expect ("empty", "", L.Real8, "ENDOFINPUT", "text");
   Expect ("truncated", "1.5", L.Real8, "ENDOFINPUT", "text");
   Expect ("open quote", "'abc", L.Text, "ENDOFINPUT", "text");
   Expect ("open complex", "(1.0,2.0", L.Complex8, "ENDOFINPUT", "text", 1);
   Expect ("bad real", "x y", L.Real8, "BADNUMBER", "text");
   Expect ("bad integer", "1.5 2", L.Int4, "BADNUMBER", "text");
   Expect ("overflow", "3000000000 1", L.Int4, "OVERFLOW", "text");
   Expect ("bad logical", "7 T", L.Logical, "BADLOGICAL", "text");
   Expect ("zero repeat", "0*1 2", L.Real8, "MISMATCH", "text");
   Expect ("missing value", "2*", L.Real8, "ENDOFINPUT", "text", 3);
   Expect ("complex one part", "(1.0) (2.0)", L.Complex8, "BADNUMBER", "text");
   declare
      Values : L.Value_Array (1 .. 2);
      Set    : L.Flag_Array (1 .. 1);
   begin
      L.Read_List ("1 2", [(L.Real8, 0), (L.Real8, 0)], Values, Set);
      Failures := Failures + 1;
      Ada.Text_IO.Put_Line ("FAIL lengths: no exception");
   exception
      when E : Fortranio_Error =>
         if Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (E), "MISMATCH: argument kinds:") /= 1 then
            Failures := Failures + 1;
            Ada.Text_IO.Put_Line ("FAIL lengths: message " & Ada.Exceptions.Exception_Message (E));
         end if;
   end;
   if Failures > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("errors: all raised");
   end if;
end Errors_Io_Modules;
