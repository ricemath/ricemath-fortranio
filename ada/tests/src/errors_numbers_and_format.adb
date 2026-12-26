with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Command_Line;
with Interfaces;
with Ricemath_Fortranio.Format;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio;

--  Each input that the numbers or FORMAT module rejects raises Fortranio_Error, and the message has the kind
--  and the name of the argument.
procedure Errors_Numbers_And_Format is
   use Ricemath_Fortranio;

   Failures : Natural := 0;

   procedure Expect (Name, Kind, Argument : String; Call : not null access procedure) is
   begin
      Call.all;
      Failures := Failures + 1;
      Ada.Text_IO.Put_Line ("FAIL " & Name & ": no exception");
   exception
      when E : Fortranio_Error =>
         declare
            Message : constant String := Ada.Exceptions.Exception_Message (E);
         begin
            if Ada.Strings.Fixed.Index (Message, Kind & ": argument " & Argument & ":") /= 1 then
               Failures := Failures + 1;
               Ada.Text_IO.Put_Line ("FAIL " & Name & ": message " & Message);
            end if;
         end;
   end Expect;

   procedure Discard (X : Real) is null;
   procedure Discard (X : Boolean) is null;
   procedure Discard (X : Long_Long_Integer) is null;
   procedure Discard (X : Interfaces.Unsigned_64) is null;
   procedure Discard (X : Format.Format) is null;
   procedure Discard (X : Format.Record_Vectors.Vector) is null;

   procedure Empty_Text is begin Discard (Number.Parse_Real_Free ("")); end Empty_Text;
   procedure Trailing_Text is begin Discard (Number.Parse_Real_Free ("1.5x")); end Trailing_Text;
   procedure Bad_Word is begin Discard (Number.Parse_Real_Free ("abc")); end Bad_Word;
   procedure Bad_Exponent is begin Discard (Number.Parse_Real_Free ("1e")); end Bad_Exponent;
   procedure Too_Large is begin Discard (Number.Parse_Int_Field ("9223372036854775808", 19)); end Too_Large;
   procedure Bad_Digit is begin Discard (Number.Parse_Radix_Field ("12", 2, 2)); end Bad_Digit;
   procedure Bad_Radix is begin Discard (Number.Parse_Radix_Field ("12", 2, 7)); end Bad_Radix;
   procedure Blank_Logical is begin Discard (Number.Parse_Logical_Field ("   ", 3)); end Blank_Logical;
   procedure Bad_Logical is begin Discard (Number.Parse_Logical_Field ("x", 1)); end Bad_Logical;
   procedure Missing_Paren is begin Discard (Format.Parse ("(I5")); end Missing_Paren;
   procedure Unknown_Descriptor is begin Discard (Format.Parse ("(Q5)")); end Unknown_Descriptor;
   procedure Missing_Comma is begin Discard (Format.Parse ("(I5 F5.1)")); end Missing_Comma;
   procedure Too_Deep is begin Discard (Format.Parse ("((((((((((I2))))))))))")); end Too_Deep;
   procedure Huge_Width is begin Discard (Format.Parse ("(I100001)")); end Huge_Width;
   procedure Mismatch is
   begin
      Discard (Format.Write_Formatted (Format.Parse ("(I5)"), [Format.Text_Value ("a")]));
   end Mismatch;
   procedure Minimum_Wider is
   begin
      Discard (Format.Write_Formatted (Format.Parse ("(I2.5)"), [Format.Int4_Value (1)]));
   end Minimum_Wider;
   procedure No_Data is
   begin
      Discard (Format.Write_Formatted (Format.Parse ("('x')"), [Format.Int4_Value (1)]));
   end No_Data;
begin
   Expect ("empty text", "BADNUMBER", "text", Empty_Text'Access);
   Expect ("text after number", "BADNUMBER", "text", Trailing_Text'Access);
   Expect ("unknown word", "BADNUMBER", "text", Bad_Word'Access);
   Expect ("exponent without digits", "BADNUMBER", "text", Bad_Exponent'Access);
   Expect ("integer overflow", "OVERFLOW", "text", Too_Large'Access);
   Expect ("digit of another base", "BADNUMBER", "text", Bad_Digit'Access);
   Expect ("base 7", "BADNUMBER", "radix", Bad_Radix'Access);
   Expect ("blank logical", "BADLOGICAL", "text", Blank_Logical'Access);
   Expect ("logical letter", "BADLOGICAL", "text", Bad_Logical'Access);
   Expect ("missing parenthesis", "BADFORMAT", "format", Missing_Paren'Access);
   Expect ("unknown descriptor", "BADFORMAT", "format", Unknown_Descriptor'Access);
   Expect ("missing comma", "BADFORMAT", "format", Missing_Comma'Access);
   Expect ("nesting too deep", "LIMIT", "format", Too_Deep'Access);
   Expect ("width above limit", "LIMIT", "format", Huge_Width'Access);
   Expect ("text for I", "MISMATCH", "values", Mismatch'Access);
   Expect ("minimum digits above width", "BADFORMAT", "values", Minimum_Wider'Access);
   Expect ("values without descriptor", "NODATA", "values", No_Data'Access);
   Ada.Text_IO.Put_Line ("errors:" & Natural'Image (Failures) & " failed");
   if Failures > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Errors_Numbers_And_Format;
