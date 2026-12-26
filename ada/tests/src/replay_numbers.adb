with Ada.Strings.Fixed;
with Interfaces;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio;

package body Replay_Numbers is

   use Interfaces;
   use Replay_Engine;
   use Ricemath_Fortranio;

   function Bits_Of (Text : String) return Real is
     (Number.From_Bits (Unsigned_64'Value ("16#" & Text & "#")));

   function Bits64 (X : Real) return String is
     (if not Number.Is_Finite (X) and then (Number.To_Bits (X) and 16#000F_FFFF_FFFF_FFFF#) /= 0 then "NAN"
      else Hex (Number.To_Bits (X), 16));

   function Field_Mode (Text : String) return Number.Blanks is
     (if Text = "Z" then Number.Zero_Blanks else Number.Null_Blanks);

   procedure Replay (Lines : Line_Vector) is
   begin
      for Line of Lines loop
         declare
            P    : constant Line_Vector := Split (Line);
            Kind : constant String := P (0);
            Got  : String (1 .. 40) := [others => ' '];
            Last : Natural := 0;

            procedure Set (Text : String) is
            begin
               Last := Text'Length;
               Got (1 .. Last) := Text;
            end Set;
         begin
            begin
               if Kind = "FREE" then
                  Set (Bits64 (Number.Parse_Real_Free (P (1))));
               elsif Kind = "FREE4" then
                  Set (Hex (Unsigned_64 (Number.To_Single_Bits (Number.Parse_Real_Free_Single (P (1)))), 8));
               elsif Kind = "FIELD" then
                  Set (Bits64 (Number.Parse_Real_Field
                    (P (5), Natural'Value (P (3)), Natural'Value (P (4)), Integer'Value (P (2)), Field_Mode (P (1)))));
               elsif Kind = "INT" then
                  declare
                     V : constant String := Long_Long_Integer'Image
                       (Number.Parse_Int_Field (P (3), Natural'Value (P (2)), Field_Mode (P (1))));
                  begin
                     Set (V (V'First + (if V (V'First) = ' ' then 1 else 0) .. V'Last));
                  end;
               elsif Kind = "RADIX" then
                  Set (Hex (Number.Parse_Radix_Field (P (3), Natural'Value (P (2)), Natural'Value (P (1))), 16));
               elsif Kind = "LOGICAL" then
                  Set (if Number.Parse_Logical_Field (P (2), Natural'Value (P (1))) then "T" else "F");
               elsif Kind = "FIXED" then
                  declare
                     Want : constant String := P (3);
                     Trim : constant String := (if Want (Want'Last) = '.' then Want (Want'First .. Want'Last - 1) else Want);
                  begin
                     Check (Number.Digits_Fixed (Bits_Of (P (1)), Natural'Value (P (2))) = Trim, Line);
                  end;
               elsif Kind = "EXP" then
                  declare
                     Want : constant String := P (3);
                     E    : constant Natural := Ada.Strings.Fixed.Index (Want, "E");
                     Mant : String (1 .. Want'Length) := [others => ' '];
                     Count : Natural := 0;
                     R    : constant Number.Exp_Digits := Number.Digits_Exp (Bits_Of (P (1)), Natural'Value (P (2)));
                  begin
                     for C of Want (Want'First .. E - 1) loop
                        if C /= '.' then
                           Count := Count + 1;
                           Mant (Count) := C;
                        end if;
                     end loop;
                     Check (R.Digits_Text = Mant (1 .. Count) and then R.Exponent = Integer'Value (Want (E + 1 .. Want'Last)),
                            Line);
                  end;
               end if;
            exception
               when Fortranio_Error =>
                  Set ("ERR");
            end;
            if Last > 0 then
               declare
                  Want : constant String := P (P.Last_Index);
               begin
                  Check (Got (1 .. Last) = Want, Line & " got " & Got (1 .. Last));
               end;
            end if;
         end;
      end loop;
   end Replay;

end Replay_Numbers;
