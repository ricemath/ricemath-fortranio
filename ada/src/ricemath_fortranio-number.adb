with Ada.Numerics.Big_Numbers.Big_Integers;
with Ada.Strings.Fixed;
with Ada.Strings.Maps.Constants;
with Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Ricemath_Fortranio.Errors;
with Ricemath_Fortranio.Tables;

package body Ricemath_Fortranio.Number is

   use Ada.Numerics.Big_Numbers.Big_Integers;
   use Ada.Strings.Unbounded;
   use Interfaces;
   use Tables;

   subtype Big is Valid_Big_Integer;

   package Conv is new Signed_Conversions (Long_Long_Integer);

   function To_Real_Bits is new Ada.Unchecked_Conversion (Unsigned_64, Real);
   function To_U64 is new Ada.Unchecked_Conversion (Real, Unsigned_64);
   function To_Short is new Ada.Unchecked_Conversion (Unsigned_32, Short_Float);
   function To_U32 is new Ada.Unchecked_Conversion (Short_Float, Unsigned_32);

   Exp_Mask  : constant Unsigned_64 := 16#7FF0_0000_0000_0000#;
   Arg       : constant String := "text";
   Big_Limit : constant Long_Long_Integer := 1_000_000_000_000;
   Two       : constant Big := To_Big_Integer (2);
   Ten       : constant Big := To_Big_Integer (10);

   function From_Bits (Bits : Unsigned_64) return Real is (To_Real_Bits (Bits));
   function To_Bits (X : Real) return Unsigned_64 is (To_U64 (X));

   function Is_Finite (X : Real) return Boolean is ((To_U64 (X) and Exp_Mask) /= Exp_Mask);

   function From_Single_Bits (Bits : Unsigned_32) return Real is
     (if (Bits and 16#7F80_0000#) = 16#7F80_0000#
      then From_Bits
        (Shift_Left (Unsigned_64 (Bits and 16#8000_0000#), 32) or Exp_Mask
         or Shift_Left (Unsigned_64 (Bits and 16#007F_FFFF#), 29))
      else Real (To_Short (Bits)));

   function To_Single_Bits (X : Real) return Unsigned_32 is
     (if Is_Finite (X) then To_U32 (Short_Float (X))
      else Shift_Right (Unsigned_32 (Shift_Right (To_U64 (X), 32) and 16#8000_0000#), 0)
        or 16#7F80_0000# or Unsigned_32 (Shift_Right (To_U64 (X) and 16#000F_FFFF_FFFF_FFFF#, 29)));

   function Text_Of (N : Big) return String is
     (Ada.Strings.Fixed.Trim (To_String (N), Ada.Strings.Both));

   function Bit_Length (N : Big) return Natural is
      Est : Integer := Text_Of (N)'Length * 3322 / 1000;
   begin
      while Est > 0 and then N < Two ** (Est - 1) loop
         Est := Est - 1;
      end loop;
      while N >= Two ** Est loop
         Est := Est + 1;
      end loop;
      return Est;
   end Bit_Length;

   function Round_Ratio (Num, Den : Big) return Big is
      Q    : Big := Num / Den;
      Twice : constant Big := Two * (Num rem Den);
   begin
      if Twice > Den or else (Twice = Den and then Q rem Two = To_Big_Integer (1)) then
         Q := Q + To_Big_Integer (1);
      end if;
      return Q;
   end Round_Ratio;

   procedure Decompose (X : Real; M : out Long_Long_Integer; E : out Integer) is
      A : constant Real := abs X;
   begin
      M := Long_Long_Integer (Real'Scaling (Real'Fraction (A), 53));
      E := Real'Exponent (A) - 53;
   end Decompose;

   function Scaled_Round (M : Long_Long_Integer; E : Integer; P : Long_Long_Integer) return Big is
      Num : Big := Conv.To_Big_Integer (M);
      Den : Big := To_Big_Integer (1);
   begin
      if E > 0 then
         Num := Num * Two ** E;
      else
         Den := Two ** (-E);
      end if;
      if P > 0 then
         Num := Num * Ten ** Natural (P);
      else
         Den := Den * Ten ** Natural (-P);
      end if;
      return Round_Ratio (Num, Den);
   end Scaled_Round;

   function Digits_Fixed (X : Real; D : Natural) return String is
      M : Long_Long_Integer;
      E : Integer;
   begin
      if not Is_Finite (X) then
         return "";
      end if;
      Decompose (X, M, E);
      declare
         S : constant String := Text_Of (Scaled_Round (M, E, Long_Long_Integer (D)));
         Z : constant String (1 .. Natural'Max (0, D + 1 - S'Length)) := (others => '0');
         T : constant String := Z & S;
      begin
         return (if D > 0 then T (1 .. T'Last - D) & '.' & T (T'Last - D + 1 .. T'Last) else T);
      end;
   end Digits_Fixed;

   function Digits_Exp (X : Real; N : Natural) return Exp_Digits is
      M : Long_Long_Integer;
      E : Integer;
   begin
      if not Is_Finite (X) or else N = 0 then
         return (Length => 0, Digits_Text => "", Exponent => 0);
      elsif X = 0.0 then
         return (Length => N, Digits_Text => [others => '0'], Exponent => 0);
      end if;
      Decompose (X, M, E);
      declare
         E2   : constant Long_Long_Integer := Long_Long_Integer (Real'Exponent (abs X) - 1);
         Prod : constant Long_Long_Integer := E2 * 78913;
         K    : Long_Long_Integer := (Prod - (Prod mod 262144)) / 262144;
      begin
         for Attempt in 1 .. 8 loop
            declare
               S : constant String :=
                 Text_Of (Scaled_Round (M, E, Long_Long_Integer (N) - 1 - K));
            begin
               if S'Length = N or else Attempt = 8 then
                  return (Length => S'Length, Digits_Text => S, Exponent => Integer (K));
               end if;
               K := K + (if S'Length > N then 1 else -1);
            end;
         end loop;
      end;
      return (Length => 0, Digits_Text => "", Exponent => 0);
   end Digits_Exp;

   --  Text of a number that was scanned.

   type Num_Kind is (Finite, Inf, Nan);
   type Pos_Array is array (Positive range <>) of Natural;

   type Scanned is record
      Neg    : Boolean := False;
      Kind   : Num_Kind := Finite;
      Digits_Text : Unbounded_String;
      Exp10  : Long_Long_Integer := 0;
   end record;

   --  B is the text without the characters that do not count; Map gives the byte place in the input of each.
   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   procedure Scan
     (B : String; Map : Pos_Array; End_Pos : Natural; Has_D : Boolean; D : Natural; Scale : Integer;
      Result : out Scanned)
   is
      I : Natural := 0;

      function Ch (K : Natural) return Character is
        (if K < B'Length then B (B'First + K) else ASCII.NUL);

      procedure Bad (K : Natural; Reason : String) is
      begin
         Errors.Fail (BadNumber, Arg, Reason, (if K < Map'Length then Map (Map'First + K) else End_Pos));
      end Bad;

      function Is_Digit (K : Natural) return Boolean is (Ch (K) in '0' .. '9');
      function Is_Letter (C : Character) return Boolean is (C in 'a' .. 'z' or else C in 'A' .. 'Z');
      function Is_Exp_Letter (C : Character) return Boolean is (C in 'e' | 'E' | 'd' | 'D' | 'q' | 'Q');

      Digs      : Unbounded_String;
      Frac_Len  : Long_Long_Integer := 0;
      Has_Point : Boolean := False;
      Has_Exp   : Boolean := False;
      Ev        : Long_Long_Integer := 0;
      Eneg      : Boolean := False;
      Frac_Eff  : Long_Long_Integer;
      First     : Natural;
   begin
      Result := (others => <>);
      if Ch (0) in '+' | '-' then
         Result.Neg := Ch (0) = '-';
         I := 1;
      end if;
      if Is_Letter (Ch (I)) and then not Is_Exp_Letter (Ch (I)) then
         declare
            J : Natural := I;
         begin
            while Is_Letter (Ch (J)) loop
               J := J + 1;
            end loop;
            declare
               Word : constant String := Ada.Strings.Fixed.Translate (B (B'First + I .. B'First + J - 1),
                 Ada.Strings.Maps.Constants.Lower_Case_Map);
            begin
               if Word = "inf" or else Word = "infinity" then
                  if J /= B'Length then
                     Bad (J, "text after infinity");
                  end if;
                  Result.Kind := Inf;
               elsif Word = "nan" then
                  if J = B'Length
                    or else (Ch (J) = '(' and then Ch (B'Length - 1) = ')'
                             and then Ada.Strings.Fixed.Index (B (B'First + J + 1 .. B'Last - 1), ")") = 0)
                  then
                     Result.Kind := Nan;
                  else
                     Bad (J, "bad text after nan");
                  end if;
               else
                  Bad (I, "unknown word, expected inf, infinity or nan");
               end if;
               return;
            end;
         end;
      end if;
      while Is_Digit (I) loop
         Append (Digs, Ch (I));
         I := I + 1;
      end loop;
      if Ch (I) = '.' and then I < B'Length then
         Has_Point := True;
         I := I + 1;
         while Is_Digit (I) loop
            Append (Digs, Ch (I));
            Frac_Len := Frac_Len + 1;
            I := I + 1;
         end loop;
      end if;
      if Length (Digs) = 0 then
         if Has_D and then I = B'Length then
            Result.Digits_Text := To_Unbounded_String ("0");
            return;
         end if;
         Bad (I, "no digits");
      end if;
      if I < B'Length then
         if Is_Exp_Letter (Ch (I)) then
            I := I + 1;
         elsif Ch (I) not in '+' | '-' then
            Bad (I, "unexpected character in number");
         end if;
         if Ch (I) in '+' | '-' then
            Eneg := Ch (I) = '-';
            I := I + 1;
         end if;
         declare
            Start : constant Natural := I;
         begin
            while Is_Digit (I) loop
               Ev := Long_Long_Integer'Min (Ev * 10 + Character'Pos (Ch (I)) - 48, Big_Limit);
               I := I + 1;
            end loop;
            if I = Start then
               Bad (I, "missing digits of the exponent");
            elsif I /= B'Length then
               Bad (I, "unexpected character after the exponent");
            end if;
         end;
         Has_Exp := True;
         if Eneg then
            Ev := -Ev;
         end if;
      end if;
      Frac_Eff := (if Has_Point then Frac_Len else Long_Long_Integer (if Has_D then D else 0));
      Result.Exp10 := Ev - Frac_Eff;
      if not Has_Exp then
         Result.Exp10 := Result.Exp10 - Long_Long_Integer (Scale);
      end if;
      First := 1;
      while First < Length (Digs) and then Element (Digs, First) = '0' loop
         First := First + 1;
      end loop;
      Result.Digits_Text := Unbounded_Slice (Digs, First, Length (Digs));
   end Scan;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   --  The Real that is nearest to the scanned number, for a float with Prec bits, least exponent Emin of the
   --  last bit, and the largest binary exponent Emax.
   function To_Float (S : Scanned; Prec : Positive; Emin, Emax : Integer) return Real is
      Zero_Value : constant Real := Real'Copy_Sign (0.0, (if S.Neg then -1.0 else 1.0));
      Infinite : constant Real := Real'Copy_Sign (From_Bits (Exp_Mask), (if S.Neg then -1.0 else 1.0));
      Text : constant String := To_String (S.Digits_Text);
      Mag  : constant Long_Long_Integer := Long_Long_Integer (Text'Length) + S.Exp10;
   begin
      case S.Kind is
         when Inf =>
            return Infinite;
         when Nan =>
            return From_Bits (Exp_Mask or 16#0008_0000_0000_0000#);
         when Finite =>
            if Text = "0" or else Mag < -400 then
               return Zero_Value;
            elsif Mag > 400 then
               return Infinite;
            end if;
      end case;
      declare
         Num : Big := From_String (Text);
         Den : Big := To_Big_Integer (1);
      begin
         if S.Exp10 >= 0 then
            Num := Num * Ten ** Natural (S.Exp10);
         else
            Den := Ten ** Natural (-S.Exp10);
         end if;
         declare
            Kk : constant Integer := Bit_Length (Num) - Bit_Length (Den);
            Ge : constant Boolean :=
              (if Kk >= 0 then Num >= Den * Two ** Kk else Num * Two ** (-Kk) >= Den);
            K  : constant Integer := (if Ge then Kk else Kk - 1);
            E2 : constant Integer := Integer'Max (K - (Prec - 1), Emin);
            Q  : constant Big :=
              (if E2 < 0 then Round_Ratio (Num * Two ** (-E2), Den) else Round_Ratio (Num, Den * Two ** E2));
         begin
            if Q = To_Big_Integer (0) then
               return Zero_Value;
            elsif Bit_Length (Q) + E2 > Emax then
               return Infinite;
            end if;
            return Real'Copy_Sign (Real'Scaling (Real (Conv.From_Big_Integer (Q)), E2),
                                   (if S.Neg then -1.0 else 1.0));
         end;
      end;
   end To_Float;

   function Free_Scan (Text : String) return Scanned is
      Start : Natural := 0;
      Stop  : Natural := Text'Length;
      Result : Scanned;
      function Blank (K : Natural) return Boolean is (Text (Text'First + K) in ' ' | ASCII.HT);
   begin
      while Start < Stop and then Blank (Start) loop
         Start := Start + 1;
      end loop;
      while Stop > Start and then Blank (Stop - 1) loop
         Stop := Stop - 1;
      end loop;
      if Start = Stop then
         Errors.Fail (BadNumber, Arg, "empty text, a number is missing", Text'Length);
      end if;
      declare
         Map : Pos_Array (1 .. Stop - Start);
      begin
         for K in Map'Range loop
            Map (K) := Start + K - 1;
         end loop;
         Scan (Text (Text'First + Start .. Text'First + Stop - 1), Map, Text'Length, False, 0, 0, Result);
      end;
      return Result;
   end Free_Scan;

   function Parse_Real_Free (Text : String) return Real is (To_Float (Free_Scan (Text), 53, -1074, 1024));

   function Parse_Real_Free_Single (Text : String) return Real is (To_Float (Free_Scan (Text), 24, -149, 128));

   --  The field cleaned: blanks are removed, or are zeros after the first character (BZ).
   procedure Clean_Field (Text : String; W : Natural; Mode : Blanks; B : out Unbounded_String; Map : out Pos_Array;
                          Count : out Natural)
   is
   begin
      B := Null_Unbounded_String;
      Count := 0;
      for K in 0 .. Natural'Min (Text'Length, W) - 1 loop
         declare
            C : constant Character := Text (Text'First + K);
         begin
            if C /= ' ' or else (Mode = Zero_Blanks and then Count > 0) then
               Count := Count + 1;
               Append (B, (if C = ' ' then '0' else C));
               Map (Count) := K;
            end if;
         end;
      end loop;
   end Clean_Field;

   function Field_Scan (Text : String; W : Natural; D : Natural; Scale : Integer; Mode : Blanks; Empty : out Boolean)
     return Scanned
   is
      Map    : Pos_Array (1 .. Natural'Min (Text'Length, W) + 1);
      B      : Unbounded_String;
      Count  : Natural;
      Result : Scanned;
   begin
      Clean_Field (Text, W, Mode, B, Map, Count);
      Empty := Count = 0;
      if not Empty then
         Scan (To_String (B), Map (1 .. Count), Natural'Min (Text'Length, W), True, D, Scale, Result);
      end if;
      return Result;
   end Field_Scan;

   function Parse_Real_Field
     (Text : String; W : Natural; D : Natural; Scale : Integer := 0; Mode : Blanks := Null_Blanks) return Real
   is
      Empty : Boolean;
      S     : constant Scanned := Field_Scan (Text, W, D, Scale, Mode, Empty);
   begin
      return (if Empty then 0.0 else To_Float (S, 53, -1074, 1024));
   end Parse_Real_Field;

   procedure Digits_Field
     (Text : String; W : Natural; Radix : Natural; Mode : Blanks; Neg : out Boolean; V : out Unsigned_64)
   is
      Map   : Pos_Array (1 .. Natural'Min (Text'Length, W) + 1);
      Buf   : Unbounded_String;
      Count : Natural;
      I     : Natural := 1;
      End_P : constant Natural := Natural'Min (Text'Length, W);
   begin
      Clean_Field (Text, W, Mode, Buf, Map, Count);
      Neg := False;
      V := 0;
      if Count = 0 then
         return;
      end if;
      declare
         B : constant String := To_String (Buf);
      begin
         if B (1) in '+' | '-' then
            Neg := B (1) = '-';
            I := 2;
         end if;
         if I > Count then
            Errors.Fail (BadNumber, Arg, "no digits", End_P);
         end if;
         while I <= Count loop
            declare
               C   : constant Character := B (I);
               Dig : constant Integer :=
                 (case C is
                     when '0' .. '9' => Character'Pos (C) - 48,
                     when 'a' .. 'f' => Character'Pos (C) - 87,
                     when 'A' .. 'F' => Character'Pos (C) - 55,
                     when others => 99);
            begin
               if Dig >= Radix then
                  Errors.Fail (BadNumber, Arg, "not a digit of this base", Map (I));
               elsif V > (Unsigned_64'Last - Unsigned_64 (Dig)) / Unsigned_64 (Radix) then
                  Errors.Fail (Overflow, Arg, "value too large for 64 bits", Map (I));
               end if;
               V := V * Unsigned_64 (Radix) + Unsigned_64 (Dig);
            end;
            I := I + 1;
         end loop;
      end;
   end Digits_Field;

   function Parse_Int_Field (Text : String; W : Natural; Mode : Blanks := Null_Blanks) return Long_Long_Integer is
      Neg : Boolean;
      V   : Unsigned_64;
   begin
      Digits_Field (Text, W, 10, Mode, Neg, V);
      if V = 0 then
         return 0;
      elsif Neg and then V <= 2 ** 63 then
         return -Long_Long_Integer (V - 1) - 1;
      elsif not Neg and then V < 2 ** 63 then
         return Long_Long_Integer (V);
      end if;
      Errors.Fail (Overflow, Arg, "value too large for i64");
   end Parse_Int_Field;

   function Parse_Radix_Field
     (Text : String; W : Natural; Radix : Natural; Mode : Blanks := Null_Blanks) return Unsigned_64
   is
      Neg : Boolean;
      V   : Unsigned_64;
   begin
      if Radix not in 2 | 8 | 16 then
         Errors.Fail (BadNumber, "radix", "base must be 2, 8 or 16");
      end if;
      Digits_Field (Text, W, Radix, Mode, Neg, V);
      return (if Neg then -V else V);
   end Parse_Radix_Field;

   function Parse_Logical_Field (Text : String; W : Natural) return Boolean is
      N : constant Natural := Natural'Min (Text'Length, W);
      I : Natural := 0;
      function Ch (K : Natural) return Character is (Text (Text'First + K));
   begin
      while I < N and then Ch (I) = ' ' loop
         I := I + 1;
      end loop;
      if I < N and then Ch (I) = '.' then
         I := I + 1;
      end if;
      if I >= N then
         Errors.Fail (BadLogical, Arg, "the field has no T or F", I);
      elsif Ch (I) in 'T' | 't' then
         return True;
      elsif Ch (I) in 'F' | 'f' then
         return False;
      end if;
      Errors.Fail (BadLogical, Arg, "expected T or F", I);
   end Parse_Logical_Field;

end Ricemath_Fortranio.Number;
