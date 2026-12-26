with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Interfaces;
with Ricemath_Fortranio.Namelist;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio;

package body Replay_Namelist is

   use Ada.Strings.Unbounded;
   use Replay_Engine;
   use Ricemath_Fortranio;
   use type Ricemath_Fortranio.Namelist.Int_Array;
   use type Interfaces.Unsigned_64;

   package N renames Ricemath_Fortranio.Namelist;

   function Bits (Text : String) return Real is
     (Number.From_Bits (Interfaces.Unsigned_64'Value ("16#" & Text & "#")));

   function Same (A, B : Real) return Boolean is (Number.To_Bits (A) = Number.To_Bits (B));

   function Entry_Of (Name : String; Kind : N.Value_Type; Dims : N.Shape := [1 .. 0 => 0]) return N.Entry_Spec is
      Result : N.Entry_Spec;
   begin
      Result.Name := To_Unbounded_String (Name);
      Result.Kind := Kind;
      Result.Rank := Dims'Length;
      for K in Dims'Range loop
         Result.Dims (K - Dims'First + 1) := Dims (K);
      end loop;
      return Result;
   end Entry_Of;

   function Schema return N.Schema is
      Result : N.Schema;
   begin
      Result.Entries.Append (Entry_Of ("a", N.Real_Type, [5]));
      Result.Entries.Append (Entry_Of ("b", N.Real_Type));
      Result.Entries.Append (Entry_Of ("i", N.Int_Type));
      Result.Entries.Append (Entry_Of ("j", N.Int_Type, [4]));
      Result.Entries.Append (Entry_Of ("m", N.Int_Type, [3, 2]));
      Result.Entries.Append (Entry_Of ("l", N.Logical_Type));
      Result.Entries.Append (Entry_Of ("c", N.Text_Type));
      Result.Entries.Append (Entry_Of ("z", N.Complex_Type));
      Result.Entries.Append (Entry_Of ("s%x", N.Real_Type));
      Result.Entries.Append (Entry_Of ("s%y", N.Real_Type));
      return Result;
   end Schema;

   function Field (Fields, Name : String) return String is
      Pattern : constant String := ";" & Name & "=";
      Text    : constant String := ";" & Fields;
      Start   : constant Natural := Ada.Strings.Fixed.Index (Text, Pattern);
      From    : constant Natural := Start + Pattern'Length;
      Stop    : Natural := From;
   begin
      while Stop <= Text'Last and then Text (Stop) /= ';' loop
         Stop := Stop + 1;
      end loop;
      return Text (From .. Stop - 1);
   end Field;

   function Pieces (Text : String) return Line_Vector is
      Result : Line_Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = '#' then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Pieces;

   function Reals (Text : String) return N.Real_Array is
      P : constant Line_Vector := Pieces (Text);
      R : N.Real_Array (1 .. Natural (P.Length));
   begin
      for K in R'Range loop
         R (K) := Bits (P (K - 1));
      end loop;
      return R;
   end Reals;

   function Ints (Text : String) return N.Int_Array is
      P : constant Line_Vector := Pieces (Text);
      R : N.Int_Array (1 .. Natural (P.Length));
   begin
      for K in R'Range loop
         R (K) := Long_Long_Integer'Value (P (K - 1));
      end loop;
      return R;
   end Ints;

   function Trim_End (S : String) return String is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Right));

   function Same_Reals (A, B : N.Real_Array) return Boolean is
     (A'Length = B'Length and then (for all K in A'Range => Same (A (K), B (K - A'First + B'First))));

   procedure Replay_Read (Lines : Line_Vector) is
   begin
      for Line of Lines loop
         declare
            P      : constant Line_Vector := Split (Line, 3);
            Text   : String := P (0);
            Fields : constant String := P (2);
            Errs   : Boolean := False;
            Wrong  : Boolean := False;
         begin
            for C of Text loop
               if C = '~' then
                  C := Ada.Characters.Latin_1.LF;
               end if;
            end loop;
            begin
               declare
                  List : constant N.Namelist := N.Parse (Text);
                  Z    : constant N.Complex_Pair := N.Get_Complex (List, "z", (-999.0, -999.0));
                  Zw   : constant N.Real_Array := Reals (Field (Fields, "z"));
               begin
                  Errs := not N.Check (List, Schema).Is_Empty;
                  Wrong := not Same_Reals (N.Get_Real_Array (List, "a", [5], Bits ("C08F380000000000")),
                                           Reals (Field (Fields, "a")))
                    or else not Same (N.Get_Real (List, "b", -999.0), Bits (Field (Fields, "b")))
                    or else N.Get_Int (List, "i", -999) /= Long_Long_Integer'Value (Field (Fields, "i"))
                    or else N.Get_Int_Array (List, "j", [4], -999) /= Ints (Field (Fields, "j"))
                    or else N.Get_Int_Array (List, "m", [3, 2], -999) /= Ints (Field (Fields, "m"))
                    or else N.Get_Logical (List, "l", False) /= (Field (Fields, "l") = "T")
                    or else Trim_End (N.Get_Text (List, "c", "unset")) /= Trim_End (Field (Fields, "c"))
                    or else not Same (Z.Re, Zw (1)) or else not Same (Z.Im, Zw (2))
                    or else not Same (N.Get_Real (List, "s(2)%x", -999.0), Bits (Field (Fields, "sx")))
                    or else not Same (N.Get_Real (List, "s(2)%y", -999.0), Bits (Field (Fields, "sy")));
               end;
            exception
               when Fortranio_Error =>
                  Errs := True;
            end;
            Check ((P (1) = "ERR") = Errs, Line & " status");
            if not Errs then
               Check (not Wrong, Line & " values");
            end if;
         end;
      end loop;
   end Replay_Read;

   procedure Replay_Write (Lines : Line_Vector) is
      Block : Unbounded_String;
   begin
      for Line of Lines loop
         if Line'Length > 0 and then Line (Line'First) = '#' then
            null;
         else
            Append (Block, Line & Ada.Characters.Latin_1.LF);
            if Line = " /" then
               declare
                  Want : constant String := To_String (Block);
                  List : constant N.Namelist := N.Parse (Want);
                  Got  : constant String := N.Write (List, N.Gfortran);
                  Back : constant String := N.Write (List, N.Plain);
               begin
                  Check (Got = Want, "namelist write " & Want & "got " & Got);
                  Check (N.Write (N.Parse (Back), N.Plain) = Back, "plain form " & Back);
               end;
               Block := Null_Unbounded_String;
            end if;
         end if;
      end loop;
   end Replay_Write;

end Replay_Namelist;
