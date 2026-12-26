with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Interfaces;
with Ricemath_Fortranio.Format;
with Ricemath_Fortranio.List;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio;

package body Replay_List is

   use Ada.Strings.Unbounded;
   use Replay_Engine;
   use Ricemath_Fortranio;

   package L renames Ricemath_Fortranio.List;

   use type Interfaces.Unsigned_64;
   use type L.Kind;
   use type Format.Record_Vectors.Vector;

   function Bits8 (Text : String) return Real is
     (Number.From_Bits (Interfaces.Unsigned_64'Value ("16#" & Text & "#")));
   function Bits4 (Text : String) return Real is
     (Number.From_Single_Bits (Interfaces.Unsigned_32'Value ("16#" & Text & "#")));

   --  One item "K:v" or "C8:a:b" of a spec.
   function To_Value (Item : String) return L.Value is
      Colon : constant Natural := Ada.Strings.Fixed.Index (Item, ":");
      Tag   : constant String := Item (Item'First .. Colon - 1);
      V     : constant String := Item (Colon + 1 .. Item'Last);
      Colon2 : constant Natural := Ada.Strings.Fixed.Index (V, ":");
   begin
      if Tag = "R8" then
         return (Kind => L.Real8, Re => Bits8 (V), others => <>);
      elsif Tag = "R4" then
         return (Kind => L.Real4, Re => Bits4 (V), others => <>);
      elsif Tag = "I4" then
         return (Kind => L.Int4, Int => Long_Long_Integer'Value (V), others => <>);
      elsif Tag = "I8" then
         return (Kind => L.Int8, Int => Long_Long_Integer'Value (V), others => <>);
      elsif Tag = "L" then
         return (Kind => L.Logical, Flag => V = "T", others => <>);
      elsif Tag = "A" then
         return (Kind => L.Text, Chars => To_Unbounded_String (V), others => <>);
      elsif Tag = "C8" then
         return (Kind => L.Complex8, Re => Bits8 (V (V'First .. Colon2 - 1)), Im => Bits8 (V (Colon2 + 1 .. V'Last)),
                 others => <>);
      end if;
      return (Kind => L.Complex4, Re => Bits4 (V (V'First .. Colon2 - 1)), Im => Bits4 (V (Colon2 + 1 .. V'Last)),
              others => <>);
   end To_Value;

   function Items (Spec : String; Separator : Character := ';') return Line_Vector is
      Result : Line_Vector;
      Start  : Positive := Spec'First;
   begin
      for I in Spec'Range loop
         if Spec (I) = Separator then
            Result.Append (Spec (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Spec (Start .. Spec'Last));
      return Result;
   end Items;

   procedure Replay_Output (Lines : Line_Vector) is
      I : Natural := Lines.First_Index;
   begin
      while I <= Lines.Last_Index loop
         declare
            Header    : constant String := Lines (I);
            Spec_Text : constant String := Header (Header'First + 1 .. Header'Last);
            Parts     : constant Line_Vector := Items (Spec_Text);
            Values    : L.Value_Array (1 .. Natural (Parts.Length));
            Want      : Format.Record_Vectors.Vector;
         begin
            I := I + 1;
            while I <= Lines.Last_Index loop
               declare
                  Row : constant String := Lines (I);
               begin
                  exit when Row'Length > 0 and then Row (Row'First) = '#';
                  Want.Append (To_Unbounded_String (Row));
               end;
               I := I + 1;
            end loop;
            for K in Values'Range loop
               Values (K) := To_Value (Parts (K - 1));
            end loop;
            Check (L.Write_List (Values) = Want, "list output " & Spec_Text);
         end;
      end loop;
   end Replay_Output;

   function Same (A, B : Real) return Boolean is
     (Number.To_Bits (A) = Number.To_Bits (B)
      or else (not Number.Is_Finite (A) and then not Number.Is_Finite (B)
               and then (Number.To_Bits (A) and 16#000F_FFFF_FFFF_FFFF#) /= 0
               and then (Number.To_Bits (B) and 16#000F_FFFF_FFFF_FFFF#) /= 0));

   function Same (A, B : L.Value) return Boolean is
     (A.Kind = B.Kind and then A.Int = B.Int and then Same (A.Re, B.Re) and then Same (A.Im, B.Im)
      and then A.Flag = B.Flag and then A.Chars = B.Chars);

   procedure Replay_Input (Lines : Line_Vector) is
   begin
      for Line of Lines loop
         declare
            P      : constant Line_Vector := Split (Line, 4);
            Code   : constant String := P (1);
            Rows   : constant Line_Vector := Items (P (0), '~');
            Text   : Unbounded_String;
            Count  : constant Positive := (if Code in "C8" | "C4" then 2 else 3);
            Kinds  : L.Kind_Array (1 .. Count);
            Values : L.Value_Array (1 .. Count);
            Want   : L.Value_Array (1 .. Count);
            Set    : L.Flag_Array (1 .. Count);
            Ok     : Boolean := True;
         begin
            for R in Rows.First_Index .. Rows.Last_Index loop
               if R > 0 then
                  Append (Text, Ada.Characters.Latin_1.LF);
               end if;
               Append (Text, Ada.Strings.Fixed.Head (Rows (R), 40));
            end loop;
            for K in Kinds'Range loop
               if Code in "R8" | "R8D" then
                  Kinds (K) := (L.Real8, 0);
                  Values (K) := (Kind => L.Real8, Re => -99.0, others => <>);
               elsif Code = "R4" then
                  Kinds (K) := (L.Real4, 0);
                  Values (K) := (Kind => L.Real4, Re => -99.0, others => <>);
               elsif Code = "I4" then
                  Kinds (K) := (L.Int4, 0);
                  Values (K) := (Kind => L.Int4, Int => -99, others => <>);
               elsif Code = "L" then
                  Kinds (K) := (L.Logical, 0);
                  Values (K) := (Kind => L.Logical, Flag => K = 2, others => <>);
               elsif Code = "A" then
                  Kinds (K) := (L.Text, 8);
                  Values (K) := (Kind => L.Text, Chars => To_Unbounded_String ("########"), others => <>);
               elsif Code = "C8" then
                  Kinds (K) := (L.Complex8, 0);
                  Values (K) := (Kind => L.Complex8, Re => -99.0, Im => -99.0, others => <>);
               else
                  Kinds (K) := (L.Complex4, 0);
                  Values (K) := (Kind => L.Complex4, Re => -99.0, Im => -99.0, others => <>);
               end if;
            end loop;
            if Code = "A" then
               declare
                  Padded : constant String := Ada.Strings.Fixed.Head (P (3), 32);
               begin
                  for K in Want'Range loop
                     Want (K) := (Kind => L.Text,
                                  Chars => To_Unbounded_String (Padded ((K - 1) * 11 + 3 .. (K - 1) * 11 + 10)),
                                  others => <>);
                  end loop;
               end;
            else
               declare
                  Parts : constant Line_Vector := Items (P (3), '#');
               begin
                  for K in Want'Range loop
                     Want (K) := To_Value (Parts (K - 1));
                  end loop;
               end;
            end if;
            begin
               L.Read_List (To_String (Text), Kinds, Values, Set, Decimal_Comma => Code = "R8D");
            exception
               when Fortranio_Error =>
                  Ok := False;
            end;
            if Ok /= (P (2) = "OK") then
               Check (False, Line & " status");
            elsif Ok or else Code /= "R8D" then
               --  after an error with decimal comma gfortran may set a zero for the bad value
               Check ((for all K in Values'Range => Same (Values (K), Want (K))), Line & " values");
            else
               Check (True, Line);
            end if;
         end;
      end loop;
   end Replay_Input;

end Replay_List;
