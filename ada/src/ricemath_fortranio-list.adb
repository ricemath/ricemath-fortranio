with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ricemath_Fortranio.Errors;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio.Tables;
with Interfaces;

package body Ricemath_Fortranio.List is

   use Ada.Strings.Unbounded;
   use Ricemath_Fortranio.Tables;
   use type Interfaces.Unsigned_64;

   function Blank (C : Character) return Boolean is (C in ' ' | ASCII.HT | ASCII.CR | ASCII.LF);

   function Img (N : Long_Long_Integer) return String is
      S : constant String := Long_Long_Integer'Image (N);
   begin
      return (if S (S'First) = ' ' then S (S'First + 1 .. S'Last) else S);
   end Img;

   function Fill (N : Integer; C : Character) return String is (Ada.Strings.Fixed."*" (Natural'Max (0, N), C));

   function Pad_Left (S : String; W : Natural) return String is
     (Fill (W - S'Length, ' ') & S);

   -----------------------------------------------------------------------------------------------------------
   --  Input

   function Unquote (Tok : String; Length : Natural) return Unbounded_String is
      Out_Text : Unbounded_String;
   begin
      if Tok'Length >= 2 and then Tok (Tok'First) in ''' | '"' then
         declare
            Q : constant Character := Tok (Tok'First);
            I : Positive := Tok'First + 1;
         begin
            while I < Tok'Last loop
               if Tok (I) = Q and then I + 1 < Tok'Last and then Tok (I + 1) = Q then
                  Append (Out_Text, Q);
                  I := I + 2;
               else
                  if Tok (I) not in ASCII.LF | ASCII.CR then
                     Append (Out_Text, Tok (I));
                  end if;
                  I := I + 1;
               end if;
            end loop;
         end;
      else
         Append (Out_Text, Tok);
      end if;
      declare
         S : constant String := To_String (Out_Text);
      begin
         if S'Length >= Length then
            return To_Unbounded_String (S (S'First .. S'First + Length - 1));
         end if;
         return To_Unbounded_String (S & Fill (Length - S'Length, ' '));
      end;
   end Unquote;

   function Real_Token (Tok : String; DC, Wide : Boolean; Pos : Natural) return Real is
      T : String := Tok;
   begin
      if DC then
         if Ada.Strings.Fixed.Index (T, ".") > 0 then
            Errors.Fail (BadNumber, "text", "a point is not a decimal mark with decimal comma", Pos);
         end if;
         for C of T loop
            if C = ',' then
               C := '.';
            end if;
         end loop;
      end if;
      return (if Wide then Number.Parse_Real_Free (T) else Number.Parse_Real_Free_Single (T));
   end Real_Token;

   function Convert (Spec : Kind_Spec; Tok : String; Pos : Natural; DC : Boolean) return Value is
      V : Value := (Kind => Spec.Kind, others => <>);
   begin
      case Spec.Kind is
         when Int4 | Int8 =>
            V.Int := Number.Parse_Int_Field (Tok, Tok'Length);
            if Spec.Kind = Int4 and then V.Int not in -2 ** 31 .. 2 ** 31 - 1 then
               Errors.Fail (Overflow, "text", "value too large for 4 bytes", Pos);
            end if;
         when Real4 | Real8 =>
            V.Re := Real_Token (Tok, DC, Spec.Kind = Real8, Pos);
         when Logical =>
            V.Flag := Number.Parse_Logical_Field (Tok, Tok'Length);
         when Text =>
            V.Chars := Unquote (Tok, Spec.Length);
         when Complex4 | Complex8 =>
            if Tok'Length < 2 or else Tok (Tok'First) /= '(' or else Tok (Tok'Last) /= ')' then
               Errors.Fail (BadNumber, "text", "a complex value is (real, imaginary)", Pos);
            end if;
            declare
               Inner : constant String := Tok (Tok'First + 1 .. Tok'Last - 1);
               Sep   : constant Natural := Ada.Strings.Fixed.Index (Inner, (if DC then ";" else ","));
               Wide  : constant Boolean := Spec.Kind = Complex8;
               Trim  : constant Ada.Strings.Maps.Character_Set :=
                 Ada.Strings.Maps.To_Set (" " & ASCII.HT & ASCII.LF & ASCII.CR);
            begin
               if Sep = 0 then
                  Errors.Fail (BadNumber, "text", "a complex value needs two parts", Pos);
               end if;
               V.Re := Real_Token
                 (Ada.Strings.Fixed.Trim (Inner (Inner'First .. Sep - 1), Trim, Trim), DC, Wide, Pos + 1);
               V.Im := Real_Token
                 (Ada.Strings.Fixed.Trim (Inner (Sep + 1 .. Inner'Last), Trim, Trim), DC, Wide, Pos + 1);
            end;
      end case;
      return V;
   end Convert;

   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   procedure Read_List
     (Text          : String;
      Kinds         : Kind_Array;
      Values        : in out Value_Array;
      Set           : out Flag_Array;
      Decimal_Comma : Boolean := False)
   is
      B     : constant String (1 .. Text'Length) := Text;
      N     : constant Natural := Kinds'Length;
      I     : Positive := 1;
      DC    : Boolean := Decimal_Comma;
      Slot  : Natural := 0;   --  0-based

      function Is_Sep (C : Character) return Boolean is (if DC then C = ';' else C = ',');
      function Ends_Token (C : Character) return Boolean is
        (Blank (C) or else C = '/' or else (C = ',' and then not DC) or else C = ';');

      procedure Skip_Blanks is
      begin
         while I <= B'Last and then Blank (B (I)) loop
            I := I + 1;
         end loop;
      end Skip_Blanks;

      procedure Finish_Value is
      begin
         Skip_Blanks;
         if I <= B'Last then
            if Is_Sep (B (I)) then
               I := I + 1;
            elsif B (I) = ';' then
               Errors.Fail (BadNumber, "text", "a semicolon is a separator only with decimal comma", I - 1);
            end if;
         end if;
      end Finish_Value;

      function Token_End (Spec : Kind_Spec) return Positive is
         C : constant Character := B (I);
         J : Positive := I;
      begin
         if C in ''' | '"' then
            J := I + 1;
            while J <= B'Last loop
               if B (J) = C then
                  if J < B'Last and then B (J + 1) = C then
                     J := J + 2;
                  else
                     return J + 1;
                  end if;
               else
                  J := J + 1;
               end if;
            end loop;
            Errors.Fail (EndOfInput, "text", "text in quotes is not closed", B'Last);
         end if;
         if C = '(' and then Spec.Kind in Complex4 | Complex8 then
            for K in I .. B'Last loop
               if B (K) = ')' then
                  return K + 1;
               end if;
            end loop;
            Errors.Fail (EndOfInput, "text", "a complex value is not closed", B'Last);
         end if;
         while J <= B'Last loop
            if (if Spec.Kind = List.Text then Blank (B (J)) or else B (J) = '/' or else Is_Sep (B (J))
                else Ends_Token (B (J)))
            then
               exit;
            end if;
            J := J + 1;
         end loop;
         return J;
      end Token_End;
   begin
      if Values'Length /= N or else Set'Length /= N then
         Errors.Fail (Mismatch, "kinds", "kinds, values and set have different lengths");
      end if;
      Set := [others => False];
      while Slot < N loop
         Skip_Blanks;
         if I > B'Last then
            Errors.Fail (EndOfInput, "text", "the input ends before all values are read", I - 1);
         end if;
         exit when B (I) = '/';
         if Is_Sep (B (I)) or else (DC and then B (I) = ',' and then (I = B'Last or else Blank (B (I + 1)))) then
            I := I + 1;
            Slot := Slot + 1;
            pragma Annotate (GNATcheck, Exempt_On, "Goto_Statements", "a goto to the loop end replaces a deeply nested else branch");
            goto Continue;
            pragma Annotate (GNATcheck, Exempt_Off, "Goto_Statements");
         end if;
         declare
            Repeat : Long_Long_Integer := 1;
            Star   : Boolean := False;
            Count  : Natural := 0;
         begin
            while I + Count <= B'Last and then B (I + Count) in '0' .. '9' loop
               Count := Count + 1;
            end loop;
            if Count > 0 and then I + Count <= B'Last and then B (I + Count) = '*' then
               Repeat := (if Count > 12 then Long_Long_Integer'Last else Long_Long_Integer'Value (B (I .. I + Count - 1)));
               if Repeat = 0 or else Repeat > 1_000_000_000 then
                  Errors.Fail (Mismatch, "text", "the repeat count must be from 1 to 1000000000", I - 1);
               end if;
               Star := True;
               I := I + Count + 1;
            end if;
            if Star and then (I > B'Last or else Ends_Token (B (I)) or else Is_Sep (B (I))) then
               Slot := Natural (Long_Long_Integer'Min (Long_Long_Integer (Slot) + Repeat, Long_Long_Integer (N)));
               Finish_Value;
            else
               if I > B'Last then
                  Errors.Fail (EndOfInput, "text", "a value is missing after the repeat count", I - 1);
               end if;
               declare
                  Start : constant Positive := I;
                  Saved : constant Boolean := DC;
                  Last  : Natural;
               begin
                  if Star then
                     DC := False;
                  end if;
                  Last := Token_End (Kinds (Kinds'First + Slot)) - 1;
                  if not DC and then Kinds (Kinds'First + Slot).Kind in Int4 | Int8
                    and then Last < B'Last and then B (Last + 1) = ';'
                  then
                     Errors.Fail (BadNumber, "text", "a semicolon is a separator only with decimal comma", Last);
                  end if;
                  I := Last + 1;
                  while Repeat > 0 and then Slot < N loop
                     Values (Values'First + Slot) :=
                       Convert (Kinds (Kinds'First + Slot), B (Start .. Last), Start - 1, DC and then not Star);
                     Set (Set'First + Slot) := True;
                     Slot := Slot + 1;
                     Repeat := Repeat - 1;
                  end loop;
                  begin
                     Finish_Value;
                  exception
                     when others =>
                        DC := Saved;
                        raise;
                  end;
                  DC := Saved;
               end;
            end if;
         end;
         <<Continue>>
      end loop;
   end Read_List;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   -----------------------------------------------------------------------------------------------------------
   --  Output

   procedure Real_Text (X : Real; Sig, Exp_Width, Extra : Natural; Inf_Short : Boolean; Text : out Unbounded_String;
                        Is_F : out Boolean)
   is
      Bits : constant Interfaces.Unsigned_64 := Number.To_Bits (X);
      Sign : constant String := (if (Bits and 16#8000_0000_0000_0000#) /= 0 then "-" else "");
   begin
      Is_F := False;
      if not Number.Is_Finite (X) then
         if (Bits and 16#000F_FFFF_FFFF_FFFF#) /= 0 then
            Text := To_Unbounded_String ("NaN");
         else
            Text := To_Unbounded_String (Sign & (if Inf_Short then "Inf" else "Infinity"));
         end if;
         return;
      end if;
      if X = 0.0 then
         Is_F := True;
         Text := To_Unbounded_String (Sign & "0." & Fill (Sig - 1, '0'));
         return;
      end if;
      declare
         A : constant Real := abs X;
         R : constant Number.Exp_Digits := Number.Digits_Exp (A, Sig);
         K : constant Integer := R.Exponent;
      begin
         if K in -1 .. Sig - 1 then
            Is_F := True;
            if K < 0 then
               Text := To_Unbounded_String (Sign & "0." & R.Digits_Text);
            else
               Text := To_Unbounded_String
                 (Sign & R.Digits_Text (1 .. K + 1) & "." & R.Digits_Text (K + 2 .. R.Digits_Text'Last));
            end if;
            return;
         end if;
      end;
      declare
         R   : constant Number.Exp_Digits := Number.Digits_Exp (abs X, Sig + Extra);
         Mag : constant String := Img (Long_Long_Integer (abs R.Exponent));
      begin
         Text := To_Unbounded_String
           (Sign & R.Digits_Text (1 .. 1) & "." & R.Digits_Text (2 .. R.Digits_Text'Last) & 'E'
            & (if R.Exponent < 0 then "-" else "+") & Fill (Exp_Width - Mag'Length, '0') & Mag);
      end;
   end Real_Text;

   function Real_Item (X : Real; Wide : Boolean) return String is
      Sig   : constant Natural := (if Wide then 17 else 9);
      Ed    : constant Natural := (if Wide then 3 else 2);
      Field : constant Natural := (if Wide then 25 else 16);
      T     : Unbounded_String;
      Is_F  : Boolean;
   begin
      Real_Text (X, Sig, Ed, 0, False, T, Is_F);
      if Is_F then
         return Pad_Left (To_String (T), Field - (Ed + 2)) & Fill (Ed + 2, ' ');
      end if;
      return Pad_Left (To_String (T), Field);
   end Real_Item;

   function Complex_Item (Re, Im : Real; Wide : Boolean) return String is
      Sig   : constant Natural := (if Wide then 17 else 9);
      Ed    : constant Natural := (if Wide then 3 else 2);
      Total : constant Natural := (if Wide then 53 else 35);
      A, B  : Unbounded_String;
      Dummy : Boolean;
   begin
      Real_Text (Re, Sig, Ed, 1, True, A, Dummy);
      Real_Text (Im, Sig, Ed, 1, True, B, Dummy);
      return Pad_Left ("(" & To_String (A) & "," & To_String (B) & ")", Total);
   end Complex_Item;

   function Write_List (Values : Value_Array; Line_Length : Natural := 0) return Format.Record_Vectors.Vector is
      Records   : Format.Record_Vectors.Vector;
      Cur       : Unbounded_String;
      Len       : Natural := 0;
      Prev_Text : Boolean := False;
   begin
      for V of Values loop
         declare
            Is_Text : constant Boolean := V.Kind = Text;
            Body_Text : constant String :=
              (case V.Kind is
                  when Int8     => Pad_Left (Img (V.Int), 20),
                  when Int4     => Pad_Left (Img (V.Int), 11),
                  when Real4    => Real_Item (V.Re, False),
                  when Real8    => Real_Item (V.Re, True),
                  when Complex4 => Complex_Item (V.Re, V.Im, False),
                  when Complex8 => Complex_Item (V.Re, V.Im, True),
                  when Logical  => (if V.Flag then "T" else "F"),
                  when Text     => To_String (V.Chars));
            Sep : constant Natural := (if Is_Text and then Prev_Text then 0 else 1);
         begin
            if Line_Length > 0 and then Len > 0 and then Len + Sep + Body_Text'Length > Line_Length then
               Records.Append (Cur);
               Cur := Null_Unbounded_String;
               Len := 0;
            end if;
            if Len = 0 then
               Append (Cur, ' ');
               Len := 1;
            elsif Sep = 1 then
               Append (Cur, ' ');
               Len := Len + 1;
            end if;
            Append (Cur, Body_Text);
            Len := Len + Body_Text'Length;
            Prev_Text := Is_Text;
         end;
      end loop;
      if Len > 0 then
         Records.Append (Cur);
      end if;
      return Records;
   end Write_List;

end Ricemath_Fortranio.List;
