with Ada.Characters.Handling;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Unchecked_Deallocation;
with Ricemath_Fortranio.Errors;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio.Tables;

package body Ricemath_Fortranio.Compare is

   use Interfaces;
   use type Ada.Containers.Count_Type;

   Max_Repeat : constant := 4096;
   --  The most values that one repeat count such as 3*1.5 may give.

   Mark : constant Character := Character'Val (1);

   LF : constant Character := Character'Val (10);

   function Img (N : Natural) return String is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Img64 (N : Unsigned_64) return String is
     (Ada.Strings.Fixed.Trim (Unsigned_64'Image (N), Ada.Strings.Left));

   function Img_Int (N : Integer) return String is
     (Ada.Strings.Fixed.Trim (Integer'Image (N), Ada.Strings.Left));

   function Is_Digit (C : Character) return Boolean is (C in '0' .. '9');

   function Is_Alpha (C : Character) return Boolean is (C in 'a' .. 'z' | 'A' .. 'Z');

   function Word_Byte (C : Character) return Boolean is (Is_Digit (C) or else Is_Alpha (C) or else C = '_');

   function Is_Space (C : Character) return Boolean is
     (C = ' ' or else C in Character'Val (9) .. Character'Val (13));

   function Trim (S : String) return String is
      First : Positive := S'First;
      Last  : Natural := S'Last;
   begin
      while First <= Last and then Is_Space (S (First)) loop
         First := First + 1;
      end loop;
      while Last >= First and then Is_Space (S (Last)) loop
         Last := Last - 1;
      end loop;
      return S (First .. Last);
   end Trim;

   --  Splits at the first white space: the word, and the text after that one character.
   function Split_Once (S : String; Word, Rest : out Unbounded_String) return Boolean is
   begin
      for I in S'Range loop
         if Is_Space (S (I)) then
            Word := To_Unbounded_String (S (S'First .. I - 1));
            Rest := To_Unbounded_String (S (I + 1 .. S'Last));
            return True;
         end if;
      end loop;
      Word := To_Unbounded_String (S);
      Rest := Null_Unbounded_String;
      return False;
   end Split_Once;

   function Split_Words (S : String) return Text_Vectors.Vector is
      Result : Text_Vectors.Vector;
      I      : Natural := S'First;
      J      : Natural;
   begin
      while I <= S'Last loop
         if Is_Space (S (I)) then
            I := I + 1;
         else
            J := I;
            while J <= S'Last and then not Is_Space (S (J)) loop
               J := J + 1;
            end loop;
            Result.Append (To_Unbounded_String (S (I .. J - 1)));
            I := J;
         end if;
      end loop;
      return Result;
   end Split_Words;

   ------------------------------------------------------------------------------------------------------------
   --  Real helpers

   function Bits (X : Real) return Unsigned_64 renames Number.To_Bits;

   function Is_Nan (X : Real) return Boolean is
     ((Bits (X) and 16#7FF0_0000_0000_0000#) = 16#7FF0_0000_0000_0000#
      and then (Bits (X) and 16#000F_FFFF_FFFF_FFFF#) /= 0);

   function Is_Negative (X : Real) return Boolean is ((Bits (X) and 16#8000_0000_0000_0000#) /= 0);

   function Infinity return Real is (Number.From_Bits (16#7FF0_0000_0000_0000#));

   function Quiet_Nan return Real is (Number.From_Bits (16#7FF8_0000_0000_0000#));

   function Larger (A, B : Real) return Real is (if A > B then A else B);

   ------------------------------------------------------------------------------------------------------------
   --  Rust-like text forms of numbers and strings

   procedure Shortest (X : Real; Digs : out Unbounded_String; Exp : out Integer) is
      --  The shortest digits that read back as X (X is finite and positive).
      Last : Natural := 0;
   begin
      Digs := Null_Unbounded_String;
      Exp := 0;
      for N in 1 .. 17 loop
         declare
            D    : constant Number.Exp_Digits := Number.Digits_Exp (X, N);
            Cand : constant String :=
              D.Digits_Text (1 .. 1) & (if N > 1 then "." & D.Digits_Text (2 .. N) else "")
              & "E" & Img_Int (D.Exponent);
         begin
            Digs := To_Unbounded_String (D.Digits_Text);
            Exp := D.Exponent;
            Last := N;
            exit when Bits (Number.Parse_Real_Free (Cand)) = Bits (X);
         end;
      end loop;
      declare
         T : constant String := To_String (Digs);
         K : Natural := Last;
      begin
         while K > 1 and then T (K) = '0' loop
            K := K - 1;
         end loop;
         Digs := To_Unbounded_String (T (1 .. K));
      end;
   end Shortest;

   function Special_Text (X : Real) return String is
     (if Is_Nan (X) then "NaN" elsif Is_Negative (X) then "-inf" else "inf");

   --  Rust `{:e}`.
   function Exp_Form (X : Real) return String is
      Digs : Unbounded_String;
      Exp  : Integer;
   begin
      if not Number.Is_Finite (X) then
         return Special_Text (X);
      elsif X = 0.0 then
         return (if Is_Negative (X) then "-0e0" else "0e0");
      end if;
      Shortest (abs X, Digs, Exp);
      declare
         T    : constant String := To_String (Digs);
         Sign : constant String := (if X < 0.0 then "-" else "");
      begin
         return Sign & T (1 .. 1) & (if T'Length > 1 then "." & T (2 .. T'Last) else "") & "e" & Img_Int (Exp);
      end;
   end Exp_Form;

   --  Rust `{:?}`.
   function Debug_Form (X : Real) return String is
      Digs : Unbounded_String;
      Exp  : Integer;
   begin
      if not Number.Is_Finite (X) then
         return Special_Text (X);
      elsif X = 0.0 then
         return (if Is_Negative (X) then "-0.0" else "0.0");
      elsif abs X >= 1.0e16 or else abs X < 1.0e-4 then
         return Exp_Form (X);
      end if;
      Shortest (abs X, Digs, Exp);
      declare
         T      : constant String := To_String (Digs);
         Sign   : constant String := (if X < 0.0 then "-" else "");
         Body_T : constant String :=
           (if Exp >= 0 then
              (if T'Length <= Exp + 1 then T & [1 .. Exp + 1 - T'Length => '0'] & ".0"
               else T (1 .. Exp + 1) & "." & T (Exp + 2 .. T'Last))
            else "0." & [1 .. -Exp - 1 => '0'] & T);
      begin
         return Sign & Body_T;
      end;
   end Debug_Form;

   pragma Annotate (GNATcheck, Exempt_On, "Recursive_Subprograms", "the grammar is recursive by nature");
   function Hex_Lower (V : Natural) return String is
      Digits_Text : constant String := "0123456789abcdef";
   begin
      if V < 16 then
         return Digits_Text (V + 1 .. V + 1);
      end if;
      return Hex_Lower (V / 16) & Digits_Text (V mod 16 + 1);
   end Hex_Lower;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

   --  Rust `{:?}` of a str.
   function Debug_Str (T : String) return String is
      Result : Unbounded_String := To_Unbounded_String ("""");
   begin
      for C of T loop
         case C is
            when '"'             => Append (Result, "\""");
            when '\'             => Append (Result, "\\");
            when LF              => Append (Result, "\n");
            when Character'Val (13) => Append (Result, "\r");
            when Character'Val (9)  => Append (Result, "\t");
            when Character'Val (0)  => Append (Result, "\0");
            when Character'Val (1) .. Character'Val (8) | Character'Val (11) .. Character'Val (12)
               | Character'Val (14) .. Character'Val (31) | Character'Val (127) =>
               Append (Result, "\u{" & Hex_Lower (Character'Pos (C)) & "}");
            when others          => Append (Result, C);
         end case;
      end loop;
      Append (Result, '"');
      return To_String (Result);
   end Debug_Str;

   function Json_Str (T : String) return String is
      Result : Unbounded_String := To_Unbounded_String ("""");
   begin
      for C of T loop
         case C is
            when '"'             => Append (Result, "\""");
            when '\'             => Append (Result, "\\");
            when LF              => Append (Result, "\n");
            when Character'Val (13) => Append (Result, "\r");
            when Character'Val (9)  => Append (Result, "\t");
            when Character'Val (0) .. Character'Val (8) | Character'Val (11) .. Character'Val (12)
               | Character'Val (14) .. Character'Val (31) =>
               declare
                  H : constant String := Hex_Lower (Character'Pos (C));
               begin
                  Append (Result, "\u" & [1 .. 4 - H'Length => '0'] & H);
               end;
            when others          => Append (Result, C);
         end case;
      end loop;
      Append (Result, '"');
      return To_String (Result);
   end Json_Str;

   function Json_Num (X : Real) return String is (if Number.Is_Finite (X) then Exp_Form (X) else "null");

   ------------------------------------------------------------------------------------------------------------
   --  Patterns and rules

   --  True when the line contains the pattern. '*' stands for any text; there is no other special sign.
   function Contains_Pattern (Line, Pattern : String) return Boolean is
      From  : Positive := Line'First;
      Piece : Positive := Pattern'First;
   begin
      while Piece <= Pattern'Last + 1 loop
         declare
            Stop : Natural := Piece;
         begin
            while Stop <= Pattern'Last and then Pattern (Stop) /= '*' loop
               Stop := Stop + 1;
            end loop;
            if Stop > Piece then
               declare
                  P  : constant String := Pattern (Piece .. Stop - 1);
                  At_Pos : constant Natural :=
                    (if From > Line'Last then 0 else Ada.Strings.Fixed.Index (Line (From .. Line'Last), P));
               begin
                  if At_Pos = 0 then
                     return False;
                  end if;
                  From := At_Pos + P'Length;
               end;
            end if;
            Piece := Stop + 1;
         end;
      end loop;
      return True;
   end Contains_Pattern;

   procedure Bad_Rule (Kind : Tables.Error_Kind; At_Pos, N : Natural; Why : String) with No_Return;

   procedure Bad_Rule (Kind : Tables.Error_Kind; At_Pos, N : Natural; Why : String) is
   begin
      Errors.Fail (Kind, "text", "rules line " & Img (N) & ": " & Why, At_Pos);
   end Bad_Rule;

   function Parse_Tolerance
     (Words : Text_Vectors.Vector; First : Positive; At_Pos, N : Natural) return Tolerance
   is
      Tol : Tolerance;
      I   : Positive := First;
   begin
      while I <= Natural (Words.Length) loop
         declare
            Name     : constant String := To_String (Words (I));
            Is_Abs   : constant Boolean := Name = "abs";
            Is_Rel   : constant Boolean := Name = "rel";
            Value    : Real := 0.0;
            Good     : Boolean := False;
         begin
            if not (Is_Abs or else Is_Rel) then
               Bad_Rule (Tables.Mismatch, At_Pos, N, "expected abs or rel");
            end if;
            if I + 1 <= Natural (Words.Length) then
               begin
                  Value := Number.Parse_Real_Free (To_String (Words (I + 1)));
                  Good := Number.Is_Finite (Value) and then Value >= 0.0;
               exception
                  when Fortranio_Error =>
                     Good := False;
               end;
            end if;
            if not Good then
               Bad_Rule (Tables.BadNumber, At_Pos, N, "bad tolerance");
            end if;
            if Is_Abs then
               Tol.Has_Abs := True;
               Tol.Abs_Tol := Value;
            else
               Tol.Has_Rel := True;
               Tol.Rel_Tol := Value;
            end if;
         end;
         I := I + 2;
      end loop;
      return Tol;
   end Parse_Tolerance;

   function Parse_Rules (Text : String) return Rules is
      Result : Rules;

      pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
      procedure Process (Raw : String; At_Pos, N : Natural) is
         Line : constant String := Trim (Raw);
         Word, Rest_U : Unbounded_String;
         Dummy : Boolean;
      begin
         if Line'Length = 0 or else Line (Line'First) = '#' then
            return;
         end if;
         Dummy := Split_Once (Line, Word, Rest_U);
         declare
            Rest : constant String := Trim (To_String (Rest_U));
            W    : constant String := To_String (Word);
         begin
            if W = "ignore" then
               declare
                  What, Arg_U : Unbounded_String;
               begin
                  if not Split_Once (Rest, What, Arg_U) then
                     Bad_Rule (Tables.Mismatch, At_Pos, N, "missing pattern");
                  end if;
                  declare
                     Arg  : constant String := Trim (To_String (Arg_U));
                     Kind : constant String := To_String (What);
                  begin
                     if Kind = "line" and then Arg'Length > 0 then
                        Result.Ignore_Lines.Append (To_Unbounded_String (Arg));
                     elsif Kind = "from" then
                        declare
                           Cut : constant Natural := Ada.Strings.Fixed.Index (Arg, " to ");
                        begin
                           if Cut = 0 then
                              Bad_Rule (Tables.Mismatch, At_Pos, N, "expected: ignore from <pattern> to <pattern>");
                           end if;
                           declare
                              From_P : constant String := Trim (Arg (Arg'First .. Cut - 1));
                              To_P   : constant String := Trim (Arg (Cut + 4 .. Arg'Last));
                           begin
                              if From_P'Length = 0 or else To_P'Length = 0 then
                                 Bad_Rule (Tables.Mismatch, At_Pos, N, "empty pattern");
                              end if;
                              Result.Ignore_Ranges.Append
                                (Range_Rule'(To_Unbounded_String (From_P), To_Unbounded_String (To_P)));
                           end;
                        end;
                     else
                        Bad_Rule
                          (Tables.Mismatch, At_Pos, N,
                           "expected: ignore line <pattern> or ignore from <pattern> to <pattern>");
                     end if;
                  end;
               end;
            elsif W = "column" then
               declare
                  Words : constant Text_Vectors.Vector := Split_Words (Rest);
                  Col   : Natural := 0;
                  Good  : Boolean := not Words.Is_Empty;
               begin
                  if Good then
                     declare
                        T : constant String := To_String (Words (1));
                        S : constant String :=
                          (if T'Length > 0 and then T (T'First) = '+' then T (T'First + 1 .. T'Last) else T);
                     begin
                        Good := S'Length > 0;
                        for C of S loop
                           if not Is_Digit (C) then
                              Good := False;
                           end if;
                        end loop;
                        if Good then
                           Col := (if S'Length > 9 then Positive'Last else Natural'Value (S));
                        end if;
                     end;
                  end if;
                  if not Good or else Col < 1 then
                     Bad_Rule (Tables.Mismatch, At_Pos, N, "expected a column number from 1");
                  end if;
                  Result.Columns.Append (Column_Rule'(Col, Parse_Tolerance (Words, 2, At_Pos, N)));
               end;
            elsif W = "after" then
               declare
                  Words : constant Text_Vectors.Vector := Split_Words (Rest);
                  Cut   : Natural := Natural (Words.Length) + 1;
               begin
                  for K in 1 .. Natural (Words.Length) loop
                     if To_String (Words (K)) in "abs" | "rel" then
                        Cut := K;
                        exit;
                     end if;
                  end loop;
                  if Cut = 1 then
                     Bad_Rule (Tables.Mismatch, At_Pos, N, "missing pattern");
                  end if;
                  declare
                     Pattern : Unbounded_String;
                  begin
                     for K in 1 .. Cut - 1 loop
                        if K > 1 then
                           Append (Pattern, ' ');
                        end if;
                        Append (Pattern, Words (K));
                     end loop;
                     Result.After.Append (After_Rule'(Pattern, Parse_Tolerance (Words, Cut, At_Pos, N)));
                  end;
               end;
            else
               Bad_Rule (Tables.Mismatch, At_Pos, N, "unknown rule");
            end if;
         end;
      end Process;
      pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

      First  : Positive := Text'First;
      Pos    : Natural := 0;
      Line_N : Natural := 0;
      K      : Natural;
   begin
      loop
         K := First;
         while K <= Text'Last and then Text (K) /= LF loop
            K := K + 1;
         end loop;
         Line_N := Line_N + 1;
         Process (Text (First .. K - 1), Pos, Line_N);
         Pos := Pos + (K - First) + 1;
         exit when K > Text'Last;
         First := K + 1;
      end loop;
      return Result;
   end Parse_Rules;

   ------------------------------------------------------------------------------------------------------------
   --  Scanning of a line

   type Tok is record
      Col  : Natural := 0;   --  column (from 1) of the start of the whole token, with its repeat count
      S, E : Natural := 0;   --  the text of the value: byte offsets from 0, E is one past the end
      Star : Boolean := False;
   end record;

   package Tok_Vectors is new Ada.Containers.Vectors (Positive, Tok);

   --  Length of a Fortran real or integer that starts at offset I (sign allowed), or 0.
   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   function Number_Len (L : String; I : Natural) return Natural is
      N : constant Natural := L'Length;
      function B (K : Natural) return Character is (L (L'First + K));
      J      : Natural := I;
      D0, F0, E0, K, Digit_Count : Natural;
      Point  : Boolean := False;
      Letter : Boolean;
   begin
      if J < N and then B (J) in '+' | '-' then
         J := J + 1;
      end if;
      D0 := J;
      while J < N and then Is_Digit (B (J)) loop
         J := J + 1;
      end loop;
      Digit_Count := J - D0;
      if J < N and then B (J) = '.' then
         Point := True;
         J := J + 1;
         F0 := J;
         while J < N and then Is_Digit (B (J)) loop
            J := J + 1;
         end loop;
         Digit_Count := Digit_Count + (J - F0);
      end if;
      if Digit_Count = 0 then
         return 0;
      end if;
      if J < N then
         K := J;
         Letter := B (K) in 'e' | 'E' | 'd' | 'D' | 'q' | 'Q';
         if Letter then
            K := K + 1;
         end if;
         if K < N and then B (K) in '+' | '-' and then (Letter or else Point) then
            K := K + 1;
         elsif not Letter then
            K := J;
         end if;
         if K > J then
            E0 := K;
            while K < N and then Is_Digit (B (K)) loop
               K := K + 1;
            end loop;
            if K > E0 then
               J := K;
            end if;
         end if;
      end if;
      return J - I;
   end Number_Len;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   --  Length of inf, infinity or nan (with sign) at offset I, or 0.
   function Special_Len (L : String; I : Natural) return Natural is
      N : constant Natural := L'Length;
      J : Natural := I;

      function Starts (W : String) return Boolean is
      begin
         return N - J >= W'Length
           and then Ada.Characters.Handling.To_Lower (L (L'First + J .. L'First + J + W'Length - 1)) = W;
      end Starts;
   begin
      if J < N and then L (L'First + J) in '+' | '-' then
         J := J + 1;
      end if;
      if Starts ("infinity") then
         return J - I + 8;
      elsif Starts ("inf") or else Starts ("nan") then
         return J - I + 3;
      end if;
      return 0;
   end Special_Len;

   --  Scans a line. Fills the tokens and the skeleton (text parts with one mark for each number).
   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   procedure Scan (Line : String; Exact : Boolean; Toks : in out Tok_Vectors.Vector; Skel : out Unbounded_String) is
      N : constant Natural := Line'Length;
      function B (K : Natural) return Character is (Line (Line'First + K));
      function Slice (From, To : Natural) return String is   --  offsets From .. To - 1
        (if To <= From then "" else Line (Line'First + From .. Line'First + To - 1));
      Raw       : Unbounded_String;
      I         : Natural := 0;
      Text_From : Natural := 0;
   begin
      Toks.Clear;
      Skel := Null_Unbounded_String;
      while I < N loop
         declare
            C          : constant Character := B (I);
            Prev_Ok    : constant Boolean := I = 0 or else not Word_Byte (B (I - 1));
            Start_Like : constant Boolean := Is_Digit (C) or else C in '.' | '+' | '-' | '*' or else Is_Alpha (C);
            Len        : Natural := 0;
            Star       : Boolean := False;
            Repeat     : Natural := 1;
            Vs         : Natural := I;
            Ok         : Boolean;
         begin
            if not Start_Like or else not Prev_Ok then
               I := I + 1;
            else
               if C = '*' then
                  declare
                     J : Natural := I;
                  begin
                     while J < N and then B (J) = '*' loop
                        J := J + 1;
                     end loop;
                     Len := J - I;
                     Star := True;
                  end;
               elsif Is_Alpha (C) or else (C in '+' | '-' and then I + 1 < N and then Is_Alpha (B (I + 1))) then
                  Len := Special_Len (Line, I);
               else
                  Len := Number_Len (Line, I);
                  if Len > 0 and then I + Len < N and then B (I + Len) = '*'
                    and then (for all K in I .. I + Len - 1 => Is_Digit (B (K)))
                  then
                     declare
                        V  : constant Natural := I + Len + 1;
                        Vl : constant Natural :=
                          (if V < N then Natural'Max (Number_Len (Line, V), Special_Len (Line, V)) else 0);
                        R  : constant Natural :=
                          (if Len > 9 then Natural'Last else Natural'Value (Slice (I, I + Len)));
                     begin
                        if Vl > 0 and then R in 1 .. Max_Repeat then
                           Repeat := R;
                           Vs := V;
                           Len := (V - I) + Vl;
                        end if;
                     end;
                  end if;
               end if;
               Ok := I + Len >= N or else not Word_Byte (B (I + Len));
               if Len = 0 or else not Ok then
                  --  Not a number: skip this byte and the word that follows.
                  I := I + 1;
                  while I < N and then Word_Byte (B (I)) loop
                     I := I + 1;
                  end loop;
               else
                  Append (Raw, Slice (Text_From, I));
                  for K in 1 .. Repeat loop
                     Append (Raw, Mark);
                     Toks.Append
                       (Tok'(Col  => I + 1,
                         S    => (if Repeat > 1 then Vs else I),
                         E    => I + Len,
                         Star => Star));
                  end loop;
                  I := I + Len;
                  Text_From := I;
               end if;
            end if;
         end;
      end loop;
      Append (Raw, Slice (Text_From, N));
      if Exact then
         Skel := Raw;
         return;
      end if;
      declare
         Pending : Boolean := False;
         S       : constant String := To_String (Raw);
      begin
         for Ch of S loop
            if Ch = ' ' or else Ch = Character'Val (9) then
               Pending := True;
            else
               if Pending and then Length (Skel) > 0 and then Element (Skel, Length (Skel)) /= Mark
                 and then Ch /= Mark
               then
                  Append (Skel, ' ');
               end if;
               Pending := False;
               Append (Skel, Ch);
            end if;
         end loop;
      end;
   end Scan;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   ------------------------------------------------------------------------------------------------------------
   --  Numbers

   function Pow10 (K : Integer) return Real is
      Kc : constant Integer := Integer'Max (-340, Integer'Min (340, K));
      R  : Real := 1.0;
   begin
      for Unused in 1 .. abs Kc loop
         R := R * 10.0;
      end loop;
      return (if Kc < 0 then 1.0 / R else R);
   end Pow10;

   --  Exponent of 10 of the last printed place of a number text.
   function Last_Place (T : String) return Integer is
      N        : constant Natural := T'Length;
      function B (K : Natural) return Character is (T (T'First + K));
      Frac     : Integer := 0;
      In_Frac  : Boolean := False;
      Exp      : Integer := 0;
      I        : Natural := 0;
      J        : Natural;
      V        : Integer;
      Neg      : Boolean;
   begin
      while I < N loop
         if B (I) = '.' then
            In_Frac := True;
         elsif Is_Digit (B (I)) and then In_Frac then
            Frac := Frac + 1;
         elsif I > 0 and then B (I) in 'e' | 'E' | 'd' | 'D' | 'q' | 'Q' | '+' | '-' then
            J := I;
            if Is_Alpha (B (J)) then
               J := J + 1;
            end if;
            Neg := J < N and then B (J) = '-';
            if J < N and then B (J) in '+' | '-' then
               J := J + 1;
            end if;
            V := 0;
            while J < N and then Is_Digit (B (J)) loop
               if V < 100_000_000 then
                  V := V * 10 + (Character'Pos (B (J)) - Character'Pos ('0'));
               end if;
               J := J + 1;
            end loop;
            Exp := (if Neg then -V else V);
            exit;
         end if;
         I := I + 1;
      end loop;
      return Exp - Frac;
   end Last_Place;

   function Parse_Value (T : String) return Real is
      Neg    : constant Boolean := T'Length > 0 and then T (T'First) = '-';
      Signed : constant Boolean := T'Length > 0 and then T (T'First) in '+' | '-';
      Text_B : constant String := (if Signed then T (T'First + 1 .. T'Last) else T);
      V      : Real;
   begin
      if Text_B'Length >= 3
        and then Ada.Characters.Handling.To_Lower (Text_B (Text_B'First .. Text_B'First + 2)) = "nan"
      then
         V := Quiet_Nan;
      elsif Text_B'Length >= 3
        and then Ada.Characters.Handling.To_Lower (Text_B (Text_B'First .. Text_B'First + 2)) = "inf"
      then
         V := Infinity;
      else
         begin
            V := Number.Parse_Real_Free (Text_B);
         exception
            when Fortranio_Error =>
               V := Quiet_Nan;
         end;
      end if;
      return (if Neg then -V else V);
   end Parse_Value;

   function Is_Nan_Text (T : String) return Boolean is
      First : Positive := T'First;
   begin
      while First <= T'Last and then T (First) in '+' | '-' loop
         First := First + 1;
      end loop;
      return T'Last - First + 1 >= 3
        and then Ada.Characters.Handling.To_Lower (T (First .. First + 2)) = "nan";
   end Is_Nan_Text;

   --  Do two values agree? Unit is the unit of the last printed place, when Has_Unit.
   function Agree
     (A, B, Abs_Tol, Rel_Tol : Real; Has_Unit : Boolean; Unit : Real; Nan_Equal : Boolean) return Boolean
   is
      D : Real;
   begin
      if Is_Nan (A) or else Is_Nan (B) then
         return Nan_Equal and then Is_Nan (A) and then Is_Nan (B);
      end if;
      if A = B then
         return True;
      end if;
      if not Number.Is_Finite (A) or else not Number.Is_Finite (B) then
         return False;
      end if;
      D := abs (A - B);
      if D <= Abs_Tol or else D <= Rel_Tol * Larger (abs A, abs B) then
         return True;
      end if;
      return Has_Unit and then D <= Unit * (1.0 + 1.0e-9);
   end Agree;

   function Order_Key (X : Unsigned_64) return Unsigned_64 is
     (if (X and 16#8000_0000_0000_0000#) /= 0 then not X else X or 16#8000_0000_0000_0000#);

   function Order_Key_32 (X : Unsigned_32) return Unsigned_64 is
     (Unsigned_64 (if (X and 16#8000_0000#) /= 0 then not X else X or 16#8000_0000#));

   function Abs_Diff (A, B : Unsigned_64) return Unsigned_64 is (if A > B then A - B else B - A);

   function Clip (S : String) return Unbounded_String is
     (To_Unbounded_String (S (S'First .. S'First + Natural'Min (S'Length, 200) - 1)));

   ------------------------------------------------------------------------------------------------------------
   --  Report

   procedure Push (R : in out Report; D : Difference) is
   begin
      if Natural (R.Differences.Length) < Max_Kept_Differences then
         R.Differences.Append (D);
      end if;
   end Push;

   --  Records the sizes of a pair that was compared.
   procedure Measure (R : in out Report; A, B : Real; Where : Place) is
      D, Q : Real;
   begin
      if not (Number.Is_Finite (A) and then Number.Is_Finite (B)) then
         return;
      end if;
      D := abs (A - B);
      if D = 0.0 then
         return;
      end if;
      Q := D / Larger (abs A, abs B);
      if not R.Max_Abs.Present or else D > R.Max_Abs.Value then
         R.Max_Abs := (True, D, Where, A, B);
      end if;
      if not R.Max_Rel.Present or else Q > R.Max_Rel.Value then
         R.Max_Rel := (True, Q, Where, A, B);
      end if;
   end Measure;

   procedure Finish (R : in out Report) is
   begin
      R.Equal := R.Outside = 0 and then R.Text_Differences = 0 and then R.Only_A_Count = 0 and then R.Only_B_Count = 0;
   end Finish;

   function Difference_Count (R : Report) return Natural is
     (R.Outside + R.Text_Differences + R.Only_A_Count + R.Only_B_Count);

   function Place_Text (P : Place) return String is
      S : Unbounded_String;
   begin
      if not P.Subscripts.Is_Empty then
         declare
            Subs : Unbounded_String;
         begin
            for K in 1 .. Natural (P.Subscripts.Length) loop
               if K > 1 then
                  Append (Subs, ",");
               end if;
               Append (Subs, Img (P.Subscripts (K)));
            end loop;
            return "element (" & To_String (Subs) & ") index " & Img (P.Index);
         end;
      end if;
      if P.Line_A > 0 then
         Append (S, "A line " & Img (P.Line_A));
         if P.Column_A > 0 then
            Append (S, " column " & Img (P.Column_A));
         end if;
      end if;
      if P.Line_B > 0 then
         if Length (S) > 0 then
            Append (S, ", ");
         end if;
         Append (S, "B line " & Img (P.Line_B));
         if P.Column_B > 0 then
            Append (S, " column " & Img (P.Column_B));
         end if;
      end if;
      if P.Index > 0 then
         Append (S, ", number " & Img (P.Index));
      end if;
      return To_String (S);
   end Place_Text;

   function Json_Place (P : Place) return String is
      Subs : Unbounded_String;
   begin
      for K in 1 .. Natural (P.Subscripts.Length) loop
         if K > 1 then
            Append (Subs, ",");
         end if;
         Append (Subs, Img (P.Subscripts (K)));
      end loop;
      return "{""line_a"":" & Img (P.Line_A) & ",""line_b"":" & Img (P.Line_B) & ",""column_a"":" & Img (P.Column_A)
        & ",""column_b"":" & Img (P.Column_B) & ",""index"":" & Img (P.Index) & ",""subscripts"":["
        & To_String (Subs) & "]}";
   end Json_Place;

   function To_Text (R : Report) return String is
      S : Unbounded_String;
   begin
      Append (S, (if R.Equal then "EQUAL" else "DIFFERENT") & LF);
      Append
        (S,
         "numbers compared: " & Img (R.Compared) & "; equal bits: " & Img (R.Equal_Bits) & "; within tolerance: "
         & Img (R.Within_Tolerance) & "; outside tolerance: " & Img (R.Outside) & LF);
      Append
        (S,
         "text differences: " & Img (R.Text_Differences) & "; lines only in A: " & Img (R.Only_A_Count)
         & "; lines only in B: " & Img (R.Only_B_Count) & LF);
      for Which in 1 .. 2 loop
         declare
            L : constant Largest := (if Which = 1 then R.Max_Abs else R.Max_Rel);
         begin
            if L.Present then
               Append
                 (S,
                  "largest " & (if Which = 1 then "absolute" else "relative") & " difference: " & Exp_Form (L.Value)
                  & " (" & Debug_Form (L.A) & " vs " & Debug_Form (L.B) & ") at " & Place_Text (L.Where) & LF);
            end if;
         end;
      end loop;
      if R.Max_Ulps > 0 then
         Append (S, "largest difference in units in the last place: " & Img64 (R.Max_Ulps) & LF);
      end if;
      if R.Has_Note then
         Append (S, "note: " & To_String (R.Note) & LF);
      end if;
      if not R.Differences.Is_Empty then
         Append
           (S,
            "first " & Img (Natural (R.Differences.Length)) & " of " & Img (Difference_Count (R))
            & " differences:" & LF);
         for D of R.Differences loop
            declare
               What : constant String :=
                 (case D.Kind is
                    when Number_Diff => "number " & To_String (D.A) & " vs " & To_String (D.B),
                    when Text_Diff => "text " & Debug_Str (To_String (D.A)) & " vs " & Debug_Str (To_String (D.B)),
                    when Only_A => "only in A " & Debug_Str (To_String (D.A)),
                    when Only_B => "only in B " & Debug_Str (To_String (D.B)));
               Ulps : constant String := (if D.Has_Ulps then " (" & Img64 (D.Ulps) & " ulp)" else "");
            begin
               Append (S, "  " & Place_Text (D.Where) & ": " & What & Ulps & LF);
            end;
         end loop;
      end if;
      return To_String (S);
   end To_Text;

   function To_Json (R : Report) return String is
      S : Unbounded_String;
   begin
      Append
        (S,
         "{""equal"":" & (if R.Equal then "true" else "false") & ",""compared"":" & Img (R.Compared)
         & ",""equal_bits"":" & Img (R.Equal_Bits) & ",""within_tolerance"":" & Img (R.Within_Tolerance)
         & ",""outside"":" & Img (R.Outside) & ",""text_differences"":" & Img (R.Text_Differences)
         & ",""only_a"":" & Img (R.Only_A_Count) & ",""only_b"":" & Img (R.Only_B_Count)
         & ",""max_ulps"":" & Img64 (R.Max_Ulps));
      for Which in 1 .. 2 loop
         declare
            L : constant Largest := (if Which = 1 then R.Max_Abs else R.Max_Rel);
         begin
            Append (S, (if Which = 1 then ",""max_abs"":" else ",""max_rel"":"));
            if not L.Present then
               Append (S, "null");
            else
               Append
                 (S,
                  "{""value"":" & Json_Num (L.Value) & ",""a"":" & Json_Num (L.A) & ",""b"":" & Json_Num (L.B)
                  & ",""place"":" & Json_Place (L.Where) & "}");
            end if;
         end;
      end loop;
      Append (S, ",""note"":" & (if R.Has_Note then Json_Str (To_String (R.Note)) else "null"));
      Append (S, ",""differences"":[");
      for K in 1 .. Natural (R.Differences.Length) loop
         declare
            D    : constant Difference := R.Differences (K);
            Kind : constant String :=
              (case D.Kind is
                 when Number_Diff => "number", when Text_Diff => "text", when Only_A => "only_a", when Only_B => "only_b");
         begin
            if K > 1 then
               Append (S, ",");
            end if;
            Append
              (S,
               "{""kind"":""" & Kind & """,""place"":" & Json_Place (D.Where) & ",""a"":" & Json_Str (To_String (D.A))
               & ",""b"":" & Json_Str (To_String (D.B)) & ",""ulps"":"
               & (if D.Has_Ulps then Img64 (D.Ulps) else "null") & "}");
         end;
      end loop;
      Append (S, "]}");
      return To_String (S);
   end To_Json;

   ------------------------------------------------------------------------------------------------------------
   --  Text comparison

   type Ln is record
      No    : Natural;
      Text  : Unbounded_String;
      After : Natural;   --  0, or the number of the `after` rule in force plus 1... see Select_Lines
   end record;

   package Ln_Vectors is new Ada.Containers.Vectors (Positive, Ln);

   --  Lines of a text that the rules do not ignore. Lines end at LF; a CR before it is dropped.
   function Select_Lines (Text : String; Rule_Set : Rules) return Ln_Vectors.Vector is
      Result   : Ln_Vectors.Vector;
      After    : Natural := 0;
      In_Range : Natural := 0;   --  0, or the number of the range rule that is open
      First    : Positive := Text'First;
      No       : Natural := 0;
      K        : Natural;
   begin
      while First <= Text'Last loop
         K := First;
         while K <= Text'Last and then Text (K) /= LF loop
            K := K + 1;
         end loop;
         No := No + 1;
         declare
            Last : constant Natural := (if K - 1 >= First and then Text (K - 1) = Character'Val (13) then K - 2 else K - 1);
            Line : constant String := Text (First .. Last);
            Ignored : Boolean := False;
         begin
            for R in 1 .. Natural (Rule_Set.After.Length) loop
               if Contains_Pattern (Line, To_String (Rule_Set.After (R).Pattern)) then
                  After := R;
                  exit;
               end if;
            end loop;
            for P of Rule_Set.Ignore_Lines loop
               if Contains_Pattern (Line, To_String (P)) then
                  Ignored := True;
               end if;
            end loop;
            if In_Range > 0 then
               Ignored := True;
               if Contains_Pattern (Line, To_String (Rule_Set.Ignore_Ranges (In_Range).To_Pattern)) then
                  In_Range := 0;
               end if;
            else
               for R in 1 .. Natural (Rule_Set.Ignore_Ranges.Length) loop
                  if Contains_Pattern (Line, To_String (Rule_Set.Ignore_Ranges (R).From_Pattern)) then
                     Ignored := True;
                     if not Contains_Pattern (Line, To_String (Rule_Set.Ignore_Ranges (R).To_Pattern)) then
                        In_Range := R;
                     end if;
                     exit;
                  end if;
               end loop;
            end if;
            if not Ignored then
               Result.Append (Ln'(No, To_Unbounded_String (Line), After));
            end if;
         end;
         First := K + 1;
      end loop;
      return Result;
   end Select_Lines;

   type Work is record
      Ta, Tb : Tok_Vectors.Vector;
      Sa, Sb : Unbounded_String;
   end record;

   type Tol_Pair is record
      Abs_Tol, Rel_Tol : Real;
   end record;

   function Tolerance_For (Opts : Options; After, Index : Natural) return Tol_Pair is
      Result : Tol_Pair := (Opts.Abs_Tol, Opts.Rel_Tol);
   begin
      if After > 0 then
         declare
            T : constant Tolerance := Opts.Rule_Set.After (After).Tol;
         begin
            if T.Has_Abs then
               Result.Abs_Tol := T.Abs_Tol;
            end if;
            if T.Has_Rel then
               Result.Rel_Tol := T.Rel_Tol;
            end if;
         end;
      end if;
      for C of Opts.Rule_Set.Columns loop
         if C.Column = Index then
            if C.Tol.Has_Abs then
               Result.Abs_Tol := C.Tol.Abs_Tol;
            end if;
            if C.Tol.Has_Rel then
               Result.Rel_Tol := C.Tol.Rel_Tol;
            end if;
         end if;
      end loop;
      return Result;
   end Tolerance_For;

   procedure Compare_Pair (La, Lb : Ln; Opts : Options; W : in out Work; Rep : in out Report) is
      Text_A : constant String := To_String (La.Text);
      Text_B : constant String := To_String (Lb.Text);
   begin
      Scan (Text_A, Opts.Exact_Blanks, W.Ta, W.Sa);
      Scan (Text_B, Opts.Exact_Blanks, W.Tb, W.Sb);
      if W.Sa /= W.Sb or else W.Ta.Length /= W.Tb.Length then
         Rep.Text_Differences := Rep.Text_Differences + 1;
         Push
           (Rep,
            (Kind => Text_Diff, Where => (Line_A => La.No, Line_B => Lb.No, others => <>),
             A => Clip (Text_A), B => Clip (Text_B), others => <>));
         return;
      end if;
      for K in 1 .. Natural (W.Ta.Length) loop
         declare
            X      : constant Tok := W.Ta (K);
            Y      : constant Tok := W.Tb (K);
            Ta     : constant String := Text_A (Text_A'First + X.S .. Text_A'First + X.E - 1);
            Tb     : constant String := Text_B (Text_B'First + Y.S .. Text_B'First + Y.E - 1);
            Where  : constant Place :=
              (Line_A => La.No, Line_B => Lb.No, Column_A => X.Col, Column_B => Y.Col, Index => K, others => <>);
            Ok     : Boolean;
            Skip   : Boolean := False;
         begin
            Rep.Compared := Rep.Compared + 1;
            if X.Star or else Y.Star then
               Ok := X.Star and then Y.Star;
               if Ok then
                  Rep.Equal_Bits := Rep.Equal_Bits + 1;
               end if;
            elsif Ta = Tb and then not Is_Nan_Text (Ta) then
               Rep.Equal_Bits := Rep.Equal_Bits + 1;
               Ok := True;
               Skip := True;
            else
               declare
                  Va  : constant Real := Parse_Value (Ta);
                  Vb  : constant Real := Parse_Value (Tb);
                  Tol : constant Tol_Pair := Tolerance_For (Opts, La.After, K);
                  Unit : constant Real :=
                    (if Opts.Printed_Digits then Pow10 (Integer'Max (Last_Place (Ta), Last_Place (Tb))) else 0.0);
               begin
                  Ok := Agree (Va, Vb, Tol.Abs_Tol, Tol.Rel_Tol, Opts.Printed_Digits, Unit, Opts.Nan_Equal);
                  Measure (Rep, Va, Vb, Where);
                  if Ok then
                     if Bits (Va) = Bits (Vb) then
                        Rep.Equal_Bits := Rep.Equal_Bits + 1;
                     else
                        Rep.Within_Tolerance := Rep.Within_Tolerance + 1;
                     end if;
                  end if;
               end;
            end if;
            if not Ok and then not Skip then
               Rep.Outside := Rep.Outside + 1;
               Push
                 (Rep,
                  (Kind => Number_Diff, Where => Where, A => To_Unbounded_String (Ta), B => To_Unbounded_String (Tb),
                   others => <>));
            end if;
         end;
      end loop;
   end Compare_Pair;

   procedure Only (Line : Ln; A_Side : Boolean; Rep : in out Report) is
      Where : Place;
      T     : constant Unbounded_String := Clip (To_String (Line.Text));
   begin
      if A_Side then
         Where.Line_A := Line.No;
         Rep.Only_A_Count := Rep.Only_A_Count + 1;
      else
         Where.Line_B := Line.No;
         Rep.Only_B_Count := Rep.Only_B_Count + 1;
      end if;
      Push
        (Rep,
         (Kind  => (if A_Side then Only_A else Only_B),
          Where => Where,
          A     => (if A_Side then T else Null_Unbounded_String),
          B     => (if A_Side then Null_Unbounded_String else T),
          others => <>));
   end Only;

   type Op is record
      I, J : Natural;   --  1-based index in the middle part of A and B; 0 means none
   end record;

   package Op_Vectors is new Ada.Containers.Vectors (Positive, Op);

   type Table is array (Natural range <>) of Natural;
   type Table_Access is access Table;
   procedure Free is new Ada.Unchecked_Deallocation (Table, Table_Access);

   package Key_Vectors is new Ada.Containers.Vectors (Positive, Unbounded_String);

   --  The pairs of the longest common subsequence, with the lines of one side only as (I, 0) or (0, J).
   function Align
     (La, Lb : Ln_Vectors.Vector; Skip : Natural; X, Y : Natural; Opts : Options; Rep : in out Report)
      return Op_Vectors.Vector
   is
      Ops : Op_Vectors.Vector;
   begin
      if X = 0 or else Y = 0 or else Long_Long_Integer (X) * Long_Long_Integer (Y) > Long_Long_Integer (Opts.Work_Limit)
      then
         if X /= 0 and then Y /= 0 then
            Rep.Has_Note := True;
            Rep.Note := To_Unbounded_String ("the line alignment is too large; lines were compared one by one");
         end if;
         for K in 1 .. Natural'Max (X, Y) loop
            Ops.Append (Op'(I => (if K <= X then K else 0), J => (if K <= Y then K else 0)));
         end loop;
         return Ops;
      end if;
      declare
         Ka, Kb : Key_Vectors.Vector;
         Toks   : Tok_Vectors.Vector;
         Skel   : Unbounded_String;
         Width  : constant Natural := Y + 1;
         T      : Table_Access := new Table'(0 .. (X + 1) * Width - 1 => 0);
         I      : Natural := 1;
         J      : Natural := 1;
      begin
         for K in 1 .. X loop
            Scan (To_String (La (Skip + K).Text), Opts.Exact_Blanks, Toks, Skel);
            Ka.Append (Skel);
         end loop;
         for K in 1 .. Y loop
            Scan (To_String (Lb (Skip + K).Text), Opts.Exact_Blanks, Toks, Skel);
            Kb.Append (Skel);
         end loop;
         --  T (i * Width + j) with i, j from 0 holds the length for the tails that start at line i + 1 and j + 1.
         for P in reverse 0 .. X - 1 loop
            for Q in reverse 0 .. Y - 1 loop
               T (P * Width + Q) :=
                 (if Ka (P + 1) = Kb (Q + 1) then T ((P + 1) * Width + Q + 1) + 1
                  else Natural'Max (T ((P + 1) * Width + Q), T (P * Width + Q + 1)));
            end loop;
         end loop;
         while I <= X and then J <= Y loop
            if Ka (I) = Kb (J) then
               Ops.Append (Op'(I, J));
               I := I + 1;
               J := J + 1;
            elsif T (I * Width + J - 1) >= T ((I - 1) * Width + J) then
               Ops.Append (Op'(I, 0));
               I := I + 1;
            else
               Ops.Append (Op'(0, J));
               J := J + 1;
            end if;
         end loop;
         while I <= X loop
            Ops.Append (Op'(I, 0));
            I := I + 1;
         end loop;
         while J <= Y loop
            Ops.Append (Op'(0, J));
            J := J + 1;
         end loop;
         Free (T);
         return Ops;
      end;
   end Align;

   function Compare_Text (A, B : String; Opts : Options := (others => <>)) return Report is
      La  : constant Ln_Vectors.Vector := Select_Lines (A, Opts.Rule_Set);
      Lb  : constant Ln_Vectors.Vector := Select_Lines (B, Opts.Rule_Set);
      Rep : Report;
      W   : Work;
      N   : constant Natural := Natural (La.Length);
      M   : constant Natural := Natural (Lb.Length);
      P, S : Natural := 0;

      function Same (X, Y : Ln) return Boolean is
      begin
         Scan (To_String (X.Text), Opts.Exact_Blanks, W.Ta, W.Sa);
         Scan (To_String (Y.Text), Opts.Exact_Blanks, W.Tb, W.Sb);
         return W.Sa = W.Sb;
      end Same;
   begin
      if N = M then
         for K in 1 .. N loop
            Compare_Pair (La (K), Lb (K), Opts, W, Rep);
         end loop;
         Finish (Rep);
         return Rep;
      end if;
      --  Common start and end.
      while P < N and then P < M and then Same (La (P + 1), Lb (P + 1)) loop
         Compare_Pair (La (P + 1), Lb (P + 1), Opts, W, Rep);
         P := P + 1;
      end loop;
      while S < N - P and then S < M - P and then Same (La (N - S), Lb (M - S)) loop
         S := S + 1;
      end loop;
      declare
         X   : constant Natural := N - S - P;
         Y   : constant Natural := M - S - P;
         Ops : constant Op_Vectors.Vector := Align (La, Lb, P, X, Y, Opts, Rep);
      begin
         for O of Ops loop
            if O.I > 0 and then O.J > 0 then
               Compare_Pair (La (P + O.I), Lb (P + O.J), Opts, W, Rep);
            elsif O.I > 0 then
               Only (La (P + O.I), True, Rep);
            elsif O.J > 0 then
               Only (Lb (P + O.J), False, Rep);
            end if;
         end loop;
      end;
      for K in reverse 0 .. S - 1 loop
         Compare_Pair (La (N - K), Lb (M - K), Opts, W, Rep);
      end loop;
      Finish (Rep);
      return Rep;
   end Compare_Text;

   ------------------------------------------------------------------------------------------------------------
   --  Arrays

   function Compare_Arrays_With
     (A, B : Real_Array; Shape : Shape_Array; Opts : Options; Single : Boolean) return Report
   is
      Total : Natural := 1;
      Rep   : Report;
   begin
      if Opts.Abs_Tol /= Opts.Abs_Tol or else Opts.Rel_Tol /= Opts.Rel_Tol then
         Errors.Fail (Tables.BadNumber, "tolerance", "a tolerance is NaN");
      end if;
      for D of Shape loop
         if D /= 0 and then Total > Natural'Last / D then
            Errors.Fail (Tables.Limit, "shape", "the shape is too large");
         end if;
         Total := Total * D;
      end loop;
      if A'Length /= Total or else B'Length /= Total then
         Errors.Fail (Tables.Mismatch, "shape", "the length of an array does not match the shape");
      end if;
      for K in 0 .. Total - 1 loop
         declare
            X     : constant Real := A (A'First + K);
            Y     : constant Real := B (B'First + K);
            Where : Place := (Index => K + 1, others => <>);
            Ulps  : Unsigned_64 := 0;
            Has_U : constant Boolean := not (Is_Nan (X) or else Is_Nan (Y));
            Rest  : Natural := K;
         begin
            for D of Shape loop
               Where.Subscripts.Append (Rest mod D + 1);
               Rest := Rest / D;
            end loop;
            Rep.Compared := Rep.Compared + 1;
            if Has_U then
               Ulps :=
                 (if Single then
                    Abs_Diff (Order_Key_32 (Number.To_Single_Bits (X)), Order_Key_32 (Number.To_Single_Bits (Y)))
                  else Abs_Diff (Order_Key (Bits (X)), Order_Key (Bits (Y))));
               Rep.Max_Ulps := Unsigned_64'Max (Rep.Max_Ulps, Ulps);
            end if;
            Measure (Rep, X, Y, Where);
            if Agree (X, Y, Opts.Abs_Tol, Opts.Rel_Tol, False, 0.0, Opts.Nan_Equal) then
               if Bits (X) = Bits (Y) then
                  Rep.Equal_Bits := Rep.Equal_Bits + 1;
               else
                  Rep.Within_Tolerance := Rep.Within_Tolerance + 1;
               end if;
            else
               Rep.Outside := Rep.Outside + 1;
               Push
                 (Rep,
                  (Kind => Number_Diff, Where => Where, A => To_Unbounded_String (Debug_Form (X)),
                   B => To_Unbounded_String (Debug_Form (Y)), Has_Ulps => Has_U, Ulps => Ulps));
            end if;
         end;
      end loop;
      Finish (Rep);
      return Rep;
   end Compare_Arrays_With;

   function Compare_Arrays (A, B : Real_Array; Shape : Shape_Array; Opts : Options := (others => <>)) return Report is
     (Compare_Arrays_With (A, B, Shape, Opts, False));

   function Compare_Arrays_F32 (A, B : Real_Array; Shape : Shape_Array; Opts : Options := (others => <>)) return Report is
     (Compare_Arrays_With (A, B, Shape, Opts, True));

end Ricemath_Fortranio.Compare;
