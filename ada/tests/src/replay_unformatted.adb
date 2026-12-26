with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Fixed;
with Ada.Strings.Hash;
with Interfaces;
with Ricemath_Fortranio; use Ricemath_Fortranio;

package body Replay_Unformatted is

   package U renames Ricemath_Fortranio.Unformatted;
   use type U.Byte_Vector;
   use type U.Detection;
   use Interfaces;
   subtype U64 is Unsigned_64;

   package Tables is new Ada.Containers.Indefinite_Hashed_Maps (String, U.Byte_Vector, Ada.Strings.Hash, "=");

   function Hex_Value (C : Character) return Unsigned_8 is
     (if C in '0' .. '9' then Character'Pos (C) - 48 else Character'Pos (C) - 55);

   --  The bytes of each key ("DATA S1", "FILE SEQ" and so on); several lines of a key are joined.
   function Load (Lines : Replay_Engine.Line_Vector) return Tables.Map is
      Result : Tables.Map;
   begin
      for Line of Lines loop
         declare
            Parts : constant Replay_Engine.Line_Vector := Replay_Engine.Split (Line, 1);
            pragma Unreferenced (Parts);
            A : constant Natural := Ada.Strings.Fixed.Index (Line, " ");
            B : constant Natural := Ada.Strings.Fixed.Index (Line, " ", A + 1);
            Key : constant String := Line (Line'First .. (if B = 0 then Line'Last else B - 1));
         begin
            if not Result.Contains (Key) then
               Result.Insert (Key, U.Byte_Vector'(U.Byte_Vectors.Empty_Vector));
            end if;
            if B /= 0 then
               declare
                  Hex : constant String := Line (B + 1 .. Line'Last);
                  Target : U.Byte_Vector := Result (Key);
               begin
                  for I in 0 .. Hex'Length / 2 - 1 loop
                     Target.Append (Hex_Value (Hex (Hex'First + 2 * I)) * 16 + Hex_Value (Hex (Hex'First + 2 * I + 1)));
                  end loop;
                  Result.Replace (Key, Target);
               end;
            end if;
         end;
      end loop;
      return Result;
   end Load;

   procedure Replay (Lines : Replay_Engine.Line_Vector) is
      Data   : constant Tables.Map := Load (Lines);
      Item   : constant U.Layout := Current;
      Name   : constant String := U.Image (Item);
      File   : constant U.Byte_Vector := Data ("FILE SEQ");
      Source : U.Records := U.New_Records (File, Item);
      Rec    : U.Byte_Vector;
      Found  : Boolean;
      Count  : Natural := 0;
      Writer : U.Record_Writer := U.With_Max_Subrecord (U.New_Writer (Item), 16);
   begin
      --  sequential records agree with the data of each write statement, and the writer gives the same file
      loop
         U.Next (Source, Rec, Found);
         exit when not Found;
         Count := Count + 1;
         Replay_Engine.Check (Rec = Data ("DATA S" & Ada.Strings.Fixed.Trim (Natural'Image (Count), Ada.Strings.Left)),
                              Name & " record" & Natural'Image (Count));
         U.Write_Record (Writer, Rec);
      end loop;
      Replay_Engine.Check (Count = 6, Name & " record count");
      Replay_Engine.Check (U.As_Bytes (Writer) = File, Name & " writer");

      --  the layout is detected, also from the first bytes only
      declare
         First : U.Byte_Vector;
      begin
         for I in 0 .. 39 loop
            First.Append (File (I));
         end loop;
         Replay_Engine.Check (U.Detect_Layout (File, U64 (File.Length)) = U.Detection'(1, [Item]), Name & " detect");
         Replay_Engine.Check (U.Detect_Layout (First, U64 (File.Length)) = U.Detection'(1, [Item]),
                              Name & " detect prefix");
      end;

      --  items of the records, read back
      declare
         R : U.Record_Reader := U.New_Reader (Data ("DATA S3"), Item.Byte_Order);
         A : constant Long_Long_Integer := U.Get_Int (R, 4);
         X : constant U.Real_Array := U.Get_Real_Array (R, 3, 8);
      begin
         U.Finish (R);
         Replay_Engine.Check (A = 42 and then X (1) = 1.5 and then X (2) = -2.25 and then X (3) = 1.0E100,
                              Name & " items S3");
      end;
      declare
         R : U.Record_Reader := U.New_Reader (Data ("DATA S6"), Item.Byte_Order);
         La : constant Boolean := U.Get_Logical (R, 4);
         Lb : constant Boolean := U.Get_Logical (R, 4);
         Re, Im : Real;
         I2 : Long_Long_Integer;
         I1 : Long_Long_Integer;
         I8 : Long_Long_Integer;
      begin
         U.Get_Complex (R, 4, Re, Im);
         I2 := U.Get_Int (R, 2);
         I1 := U.Get_Int (R, 1);
         I8 := U.Get_Int (R, 8);
         U.Finish (R);
         Replay_Engine.Check (La and then not Lb and then Re = 1.0 and then Im = -2.0 and then I2 = -3
                              and then I1 = -1 and then I8 = 1_234_567_890_123, Name & " items S6");
      end;

      --  the encoder gives the bytes of the write statement
      declare
         E : U.Record_Encoder := U.New_Encoder (Item.Byte_Order);
      begin
         U.Put_Int (E, 42, 4);
         U.Put_Real_Array (E, [1.5, -2.25, 1.0E100], 8);
         Replay_Engine.Check (U.Encoded_Bytes (E) = Data ("DATA S3"), Name & " encoder S3");
         E := U.New_Encoder (Item.Byte_Order);
         U.Put_Logical (E, 4, True);
         U.Put_Logical (E, 4, False);
         U.Put_Complex (E, 1.0, -2.0, 4);
         U.Put_Int (E, -3, 2);
         U.Put_Int (E, -1, 1);
         U.Put_Int (E, 1_234_567_890_123, 8);
         Replay_Engine.Check (U.Encoded_Bytes (E) = Data ("DATA S6"), Name & " encoder S6");
         E := U.New_Encoder (Item.Byte_Order);
         U.Put_Text (E, "ABCDEFGHIJKLMNOPQRSTUVW", 20);
         Replay_Engine.Check (U.Encoded_Bytes (E) = Data ("DATA S1"), Name & " encoder S1");
      end;

      --  direct file: 3 records of 16 bytes
      declare
         D      : constant U.Direct_File := U.New_Direct_File (16);
         Direct : constant U.Byte_Vector := Data ("FILE DIR");
         Target : U.Byte_Vector;
      begin
         Replay_Engine.Check (U.Record_Count (D, U64 (Direct.Length)) = 3, Name & " direct count");
         for N in 1 .. 3 loop
            declare
               Want : constant U.Byte_Vector :=
                 Data ("DATA D" & Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));
            begin
               Replay_Engine.Check (U.Record_At (D, Direct, U64 (N)) = Want, Name & " direct record" & Natural'Image (N));
               U.Write_Record (D, Target, U64 (N), Want);
            end;
         end loop;
         Replay_Engine.Check (Target = Direct, Name & " direct write");
      end;

      --  stream file: 4-byte integer, 8-byte real, 3 characters
      declare
         R : U.Record_Reader := U.New_Reader (Data ("FILE STR"), Item.Byte_Order);
         I : constant Long_Long_Integer := U.Get_Int (R, 4);
         X : constant Real := U.Get_Real (R, 8);
         T : constant String := U.Get_Text (R, 3);
      begin
         U.Finish (R);
         Replay_Engine.Check (I = 7 and then X = 2.5 and then T = "xyz", Name & " stream");
      end;
   end Replay;

end Replay_Unformatted;
