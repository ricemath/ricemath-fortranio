with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ricemath_Fortranio.Errors;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio.Tables;

package body Ricemath_Fortranio.Format is

   use Ada.Strings.Unbounded;
   use Interfaces;
   use Tables;

   NUL : constant Character := ASCII.NUL;
   Text_Kind : constant Item_Kind := Text;

   function Int4_Value (V : Integer_32) return Value is
     (Kind => Int4, Int => Long_Long_Integer (V), Bits => Unsigned_64 (Unsigned_32'Mod (V)), others => <>);
   function Int8_Value (V : Long_Long_Integer) return Value is
     (Kind => Int8, Int => V, Bits => Unsigned_64'Mod (V), others => <>);
   function Real4_Value (Bits : Unsigned_32) return Value is
     (Kind => Real4, Num => Number.From_Single_Bits (Bits), Bits => Unsigned_64 (Bits), others => <>);
   function Real8_Value (X : Real) return Value is
     (Kind => Real8, Num => X, Bits => Number.To_Bits (X), others => <>);
   function Logical_Value (B : Boolean) return Value is (Kind => Logical, Flag => B, others => <>);
   function Text_Value (S : String) return Value is (Kind => Text, Chars => To_Unbounded_String (S), others => <>);

   function Trim (N : Integer) return String is (Ada.Strings.Fixed.Trim (Integer'Image (N), Ada.Strings.Both));

   function Is_Data (K : Item_Kind) return Boolean is (K in Int | Float_Item | G0 | Logical | Char);

   ---------------------------------------------------------------------------------------------------------------
   --  Parser

   function Parse (Text : String) return Format is
      Arg   : constant String := "format";
      Pos   : Natural := 0;
      Items : Item_Vectors.Vector;

      function Raw (K : Natural) return Character is (if K < Text'Length then Text (Text'First + K) else NUL);

      procedure Bad (Reason : String; At_Pos : Natural) is
      begin
         Errors.Fail (BadFormat, Arg, Reason, At_Pos);
      end Bad;

      procedure Skip is
      begin
         while Pos < Text'Length and then Raw (Pos) in ' ' | ASCII.HT loop
            Pos := Pos + 1;
         end loop;
      end Skip;

      function At_End return Boolean is
      begin
         Skip;
         return Pos >= Text'Length;
      end At_End;

      function Peek return Character is
      begin
         Skip;
         return Ada.Characters.Handling.To_Upper (Raw (Pos));
      end Peek;

      function Eat (C : Character) return Boolean is
      begin
         if not At_End and then Peek = C then
            Pos := Pos + 1;
            return True;
         end if;
         return False;
      end Eat;

      function Number (What : String) return Natural is
         Start : Natural;
         V     : Long_Long_Integer := 0;
         Seen  : Boolean := False;
      begin
         Skip;
         Start := Pos;
         while Pos < Text'Length and then Raw (Pos) in '0' .. '9' | ' ' | ASCII.HT loop
            if Raw (Pos) in '0' .. '9' then
               Seen := True;
               V := Long_Long_Integer'Min (V * 10 + Character'Pos (Raw (Pos)) - 48, 1_000_000_000);
            end if;
            Pos := Pos + 1;
         end loop;
         if not Seen then
            Bad ("missing " & What, Start);
         elsif V > Max_Number then
            Errors.Fail (Limit, Arg, What & " is larger than" & Integer'Image (Max_Number), Start);
         end if;
         return Natural (V);
      end Number;

      function Dot_Number (What : String) return Natural is
      begin
         if not Eat ('.') then
            Bad ("missing '.' before " & What, Pos);
         end if;
         return Number (What);
      end Dot_Number;

      function Text_Item (Quote : Character) return Item is
         Start : constant Natural := Pos;
         Out_T : Unbounded_String;
      begin
         Pos := Pos + 1;
         loop
            if Pos >= Text'Length then
               Bad ("the text has no closing quote", Start);
            elsif Raw (Pos) = Quote then
               if Raw (Pos + 1) = Quote and then Pos + 1 < Text'Length then
                  Append (Out_T, Quote);
                  Pos := Pos + 2;
               else
                  Pos := Pos + 1;
                  exit;
               end if;
            else
               Append (Out_T, Raw (Pos));
               Pos := Pos + 1;
            end if;
         end loop;
         return (Kind => Text_Kind, Text => Out_T, others => <>);
      end Text_Item;

      function Hollerith (N : Natural) return Item is
         Start : constant Natural := Pos;
      begin
         Pos := Pos + 1;
         if Pos + N > Text'Length then
            Bad ("the H text is shorter than its count", Start);
         end if;
         Pos := Pos + N;
         return (Kind => Text_Kind,
                 Text => To_Unbounded_String (Text (Text'First + Pos - N .. Text'First + Pos - 1)), others => <>);
      end Hollerith;

      pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
      function Descriptor return Item is
         Start : Natural;
         C     : Character;
         It    : Item;
      begin
         C := Peek;
         Start := Pos;
         Pos := Pos + 1;
         case C is
            when 'I' | 'B' | 'O' | 'Z' =>
               if C = 'B' and then not At_End and then Peek in 'N' | 'Z' then
                  Pos := Pos + 1;
                  return (Kind => Blank, Letter => Ada.Characters.Handling.To_Upper (Raw (Pos - 1)), others => <>);
               end if;
               It := (Kind => Int, Letter => C, W => Number ("width"), others => <>);
               if not At_End and then Peek = '.' then
                  It.M := Dot_Number ("minimum digits");
               end if;
               return It;
            when 'F' =>
               It := (Kind => Float_Item, Letter => 'F', W => Number ("width"), others => <>);
               It.D := Dot_Number ("digits after the point");
               return It;
            when 'D' | 'E' | 'G' =>
               if C = 'D' and then not At_End and then Peek in 'C' | 'P' then
                  Pos := Pos + 1;
                  return (Kind => Decimal, Letter => Ada.Characters.Handling.To_Upper (Raw (Pos - 1)), others => <>);
               end if;
               It := (Kind => Float_Item, Letter => C, others => <>);
               if C = 'E' and then not At_End and then Peek in 'N' | 'S' | 'X' then
                  It.Mode := Peek;
                  Pos := Pos + 1;
               end if;
               It.W := Number ("width");
               if C = 'G' and then It.W = 0 then
                  It.Kind := G0;
                  if not At_End and then Peek = '.' then
                     It.D := Dot_Number ("digits");
                  end if;
                  return It;
               end if;
               It.D := Dot_Number ("digits after the point");
               if C /= 'D' and then not At_End and then Peek = 'E' then
                  Pos := Pos + 1;
                  It.E := Number ("exponent width");
               end if;
               return It;
            when 'L' =>
               return (Kind => Logical, W => Number ("width"), others => <>);
            when 'A' =>
               It := (Kind => Char, others => <>);
               if not At_End and then Peek in '0' .. '9' then
                  It.W := Number ("width");
               end if;
               return It;
            when 'X' =>
               return (Kind => X, W => 1, others => <>);
            when 'T' =>
               if not At_End and then Peek in 'L' | 'R' then
                  Pos := Pos + 1;
                  return (Kind => (if Raw (Pos - 1) in 'L' | 'l' then TL else TR), W => Number ("position"),
                          others => <>);
               end if;
               It := (Kind => T, W => Number ("position"), others => <>);
               if It.W = 0 then
                  Bad ("the position of T must be at least 1", Start);
               end if;
               return It;
            when 'S' =>
               if not At_End and then Peek in 'P' | 'S' then
                  Pos := Pos + 1;
                  return (Kind => Sign, Letter => (if Raw (Pos - 1) in 'P' | 'p' then 'P' else 'S'), others => <>);
               end if;
               return (Kind => Sign, Letter => 'A', others => <>);
            when 'R' =>
               if not At_End and then Peek in 'U' | 'D' | 'Z' | 'N' | 'C' | 'P' then
                  Pos := Pos + 1;
                  return (Kind => Round, Letter => Ada.Characters.Handling.To_Upper (Raw (Pos - 1)), others => <>);
               end if;
               Bad ("unknown rounding mode after 'R'", Start);
            when others =>
               Bad ("unknown edit descriptor", Start);
         end case;
         return It;
      end Descriptor;
      pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

      pragma Annotate (GNATcheck, Exempt_On, "Recursive_Subprograms", "the grammar is recursive by nature");
      function Node (Depth : Natural) return Item_Kind;
      pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

      pragma Annotate (GNATcheck, Exempt_On, "Recursive_Subprograms", "the grammar is recursive by nature");
      procedure Parse_List (Depth : Natural);
      pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

      pragma Annotate (GNATcheck, Exempt_On, "Recursive_Subprograms", "the grammar is recursive by nature");
      procedure Open_Group (Depth : Natural; Kind : Item_Kind; Repeat : Natural) is
         Index : Natural;
         Start : constant Natural := Pos;
      begin
         if Depth > Max_Depth then
            Errors.Fail (Limit, Arg, "more than 8 nested groups", Pos);
         end if;
         Pos := Pos + 1;
         Items.Append (Item'(Kind => Kind, Repeat => Repeat, others => <>));
         Index := Items.Last_Index;
         Parse_List (Depth);
         if not Eat (')') then
            Bad ("missing ')' to close the group", Start);
         end if;
         Items.Append (Item'(Kind => Group_End, others => <>));
         Items.Replace_Element (Index, (Items (Index) with delta Span => Items.Last_Index));
      end Open_Group;
      pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

      pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
      function Node (Depth : Natural) return Item_Kind is
         Start_Item : Natural;
         C          : Character;
         It         : Item;
         N          : Natural;
      begin
         Skip;
         Start_Item := Pos;
         C := Peek;
         if C = ',' then
            Bad ("missing item before ','", Pos);
         elsif C = '*' then
            Pos := Pos + 1;
            if At_End or else Peek /= '(' then
               Bad ("missing '(' after '*'", Pos);
            end if;
            Open_Group (Depth + 1, Unlimited, 1);
            if not At_End and then Peek /= ')' then
               Bad ("the unlimited group must be the last item", Pos);
            end if;
            return Unlimited;
         elsif C in '+' | '-' then
            Pos := Pos + 1;
            N := Number ("shift count before P");
            if not Eat ('P') then
               Bad ("missing 'P' after the signed number", Pos);
            end if;
            Items.Append (Item'(Kind => Scale, W => (if C = '-' then -N else N), others => <>));
            return Scale;
         elsif C in '0' .. '9' then
            N := Number ("repeat count");
            C := (if At_End then NUL else Peek);
            case C is
               when 'X' =>
                  Pos := Pos + 1;
                  Items.Append (Item'(Kind => X, W => N, others => <>));
                  return X;
               when 'P' =>
                  Pos := Pos + 1;
                  Items.Append (Item'(Kind => Scale, W => N, others => <>));
                  return Scale;
               when 'H' =>
                  Items.Append (Hollerith (N));
                  return Text_Kind;
               when others =>
                  null;
            end case;
            if N = 0 then
               Bad ("the repeat count must be at least 1", Start_Item);
            end if;
            case C is
               when '(' =>
                  Open_Group (Depth + 1, Group, N);
                  return Group;
               when '/' =>
                  Pos := Pos + 1;
                  Items.Append (Item'(Kind => Slash, Repeat => N, others => <>));
                  return Slash;
               when 'I' | 'B' | 'O' | 'Z' | 'F' | 'E' | 'D' | 'G' | 'L' | 'A' =>
                  It := Descriptor;
                  if not Is_Data (It.Kind) then
                     Bad ("this item has no repeat count", Start_Item);
                  end if;
                  It.Repeat := N;
                  Items.Append (It);
                  return It.Kind;
               when others =>
                  Bad ("missing edit descriptor after the repeat count", Pos);
            end case;
         end if;
         case C is
            when '(' =>
               Open_Group (Depth + 1, Group, 1);
               return Group;
            when ''' | '"' =>
               Skip;
               Items.Append (Text_Item (Raw (Pos)));
               return Text_Kind;
            when '/' =>
               Pos := Pos + 1;
               Items.Append (Item'(Kind => Slash, others => <>));
               return Slash;
            when ':' =>
               Pos := Pos + 1;
               Items.Append (Item'(Kind => Colon, others => <>));
               return Colon;
            when others =>
               It := Descriptor;
               Items.Append (It);
               return It.Kind;
         end case;
      end Node;
      pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

      procedure Parse_List (Depth : Natural) is
         Kind : Item_Kind;
      begin
         while not At_End and then Peek /= ')' loop
            Kind := Node (Depth);
            if Eat (',') then
               if At_End or else Peek = ')' then
                  Bad ("missing item after ','", Pos);
               end if;
            elsif not At_End and then Peek /= ')' and then Kind not in Slash | Colon | Scale
              and then Peek not in '/' | ':'
            then
               Bad ("missing ',' between items", Pos);
            end if;
         end loop;
      end Parse_List;

      Result : Format;
   begin
      if not At_End and then Peek = '(' then
         Pos := Pos + 1;
         Parse_List (0);
         if not Eat (')') then
            Bad ("missing ')' to close the group", Pos);
         elsif not At_End then
            Bad ("text after the closing ')'", Pos);
         end if;
      else
         Parse_List (0);
         if not At_End then
            Bad ("unmatched ')'", Pos);
         end if;
      end if;
      Result.Items := Items;
      return Result;
   end Parse;

   ---------------------------------------------------------------------------------------------------------------
   --  Normal form

   pragma Annotate (GNATcheck, Exempt_On, "Recursive_Subprograms", "the grammar is recursive by nature");
   function Image_Range (Items : Item_Vectors.Vector; First, Last : Integer) return String is
      I      : Integer := First;
      Result : Unbounded_String;

      pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
      function Node_Image (It : Item) return String is
         Rep : constant String := (if It.Repeat /= 1 then Trim (It.Repeat) else "");
         function Opt (Prefix : String; V : Integer) return String is (if V >= 0 then Prefix & Trim (V) else "");
      begin
         return Rep &
           (case It.Kind is
               when Int      => It.Letter & Trim (It.W) & Opt (".", It.M),
               when Float_Item     =>
                 (if It.Mode /= ' ' then "E" & It.Mode else String'(1 => It.Letter)) & Trim (It.W) & "."
                 & Trim (It.D) & Opt ("E", It.E),
               when G0       => "G0" & Opt (".", It.D),
               when Logical  => "L" & Trim (It.W),
               when Char     => "A" & Opt ("", It.W),
               when Text     =>
                 "'" & Ada.Strings.Fixed.Trim
                   (To_String (It.Text), Ada.Strings.Maps.Null_Set, Ada.Strings.Maps.Null_Set) & "'",
               when X        => Trim (It.W) & "X",
               when T        => "T" & Trim (It.W),
               when TL       => "TL" & Trim (It.W),
               when TR       => "TR" & Trim (It.W),
               when Slash    => "/",
               when Colon    => ":",
               when Sign     => (case It.Letter is when 'P' => "SP", when 'S' => "SS", when others => "S"),
               when Scale    => Trim (It.W) & "P",
               when Blank    => "B" & It.Letter,
               when Decimal  => "D" & It.Letter,
               when Round    => "R" & It.Letter,
               when Group | Unlimited | Group_End => "");
      end Node_Image;
      pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");
   begin
      while I <= Last loop
         if I > First then
            Append (Result, ',');
         end if;
         case Items (I).Kind is
            when Group | Unlimited =>
               Append (Result, (if Items (I).Repeat /= 1 then Trim (Items (I).Repeat) else ""));
               Append (Result, (if Items (I).Kind = Unlimited then "*(" else "(")
                       & Image_Range (Items, I + 1, Items (I).Span - 1) & ")");
               I := Items (I).Span;
            when Text =>
               declare
                  Q : Unbounded_String;
               begin
                  for C of To_String (Items (I).Text) loop
                     Append (Q, (if C = ''' then "''" else String'(1 => C)));
                  end loop;
                  Append (Result, "'" & To_String (Q) & "'");
               end;
            when others =>
               Append (Result, Node_Image (Items (I)));
         end case;
         I := I + 1;
      end loop;
      return To_String (Result);
   end Image_Range;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

   function Image (F : Format) return String is
     ("(" & Image_Range (F.Items, F.Items.First_Index, F.Items.Last_Index) & ")");

   ---------------------------------------------------------------------------------------------------------------
   --  Writer

   type Mode_Kind is (Even, Up, Down, Zero, Away);

   Max_Work : constant := 20_000_000;

   type State (N : Natural) is record
      Vals    : Value_Array (1 .. N);
      Vi      : Natural := 0;
      Rec     : Unbounded_String;
      Pos     : Natural := 0;
      Records : Record_Vectors.Vector;
      Scale   : Integer := 0;
      Plus    : Boolean := False;
      Mode    : Mode_Kind := Even;
      Comma   : Boolean := False;
      Budget  : Long_Long_Integer := Max_Work;
      Kind4   : Boolean := False;
   end record;

   procedure Fail (Kind : Error_Kind; Reason : String) is
   begin
      Errors.Fail (Kind, "values", Reason);
   end Fail;

   function Stars (W : Natural) return String is [1 .. W => '*'];

   function Right (S : String; W : Natural) return String is
     (if S'Length >= W then S else [1 .. W - S'Length => ' '] & S);

   function Format_U (V : Unsigned_64; Radix : Positive) return String is
      Chars : constant String := "0123456789ABCDEF";
      T     : Unsigned_64 := V;
      R     : Unbounded_String;
   begin
      if V = 0 then
         return "0";
      end if;
      while T > 0 loop
         Insert (R, 1, String'(1 => Chars (Chars'First + Natural (T mod Unsigned_64 (Radix)))));
         T := T / Unsigned_64 (Radix);
      end loop;
      return To_String (R);
   end Format_U;

   --  Value = 0.ds * 10^pt, ds without leading and trailing zeros (empty for zero).
   procedure Expand (X : Real; Ds : out Unbounded_String; Pt : out Integer) is
      A : constant Real := abs X;
      E : Integer;
      M : Long_Long_Integer;
   begin
      Ds := Null_Unbounded_String;
      Pt := 0;
      if A = 0.0 or else not Number.Is_Finite (A) then
         return;
      end if;
      M := Long_Long_Integer (Real'Scaling (Real'Fraction (A), 53));
      E := Real'Exponent (A) - 53;
      while M mod 2 = 0 loop
         M := M / 2;
         E := E + 1;
      end loop;
      declare
         S       : constant String := Number.Digits_Fixed (A, Natural'Max (0, -E));
         Dot     : constant Natural := Ada.Strings.Fixed.Index (S, ".");
         Int_Len : constant Natural := (if Dot = 0 then S'Length else Dot - 1);
         All_D   : Unbounded_String;
         Lz      : Natural := 0;
      begin
         for C of S loop
            if C /= '.' then
               Append (All_D, C);
            end if;
         end loop;
         while Lz < Length (All_D) and then Element (All_D, Lz + 1) = '0' loop
            Lz := Lz + 1;
         end loop;
         Delete (All_D, 1, Lz);
         while Length (All_D) > 0 and then Element (All_D, Length (All_D)) = '0' loop
            Delete (All_D, Length (All_D), Length (All_D));
         end loop;
         Ds := All_D;
         Pt := Int_Len - Lz;
      end;
   end Expand;

   --  The first Keep digits of Ds (zero padded), rounded by the rest. The result has Keep digits, or Keep + 1
   --  when the rounding carries out.
   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   function Round_Int (Ds : String; Keep : Long_Long_Integer; Neg : Boolean; Mode : Mode_Kind) return String is
      Kp   : constant Natural := Natural (Long_Long_Integer'Max (Keep, 0));
      N    : String (1 .. Kp);
      Rest : Natural;   --  0 exact, 1 below half, 2 half, 3 above half
      Incr : Boolean;
   begin
      for I in 1 .. Kp loop
         N (I) := (if I <= Ds'Length then Ds (Ds'First + I - 1) else '0');
      end loop;
      if Ds'Length = 0 or else (Keep >= 0 and then Ds'Length <= Kp) then
         Rest := 0;
      elsif Keep < 0 or else Ds (Ds'First + Kp) < '5' then
         Rest := 1;
      elsif Ds (Ds'First + Kp) = '5' then
         Rest := (if Ds'Length > Kp + 1 then 3 else 2);
      else
         Rest := 3;
      end if;
      if Rest = 0 or else Mode = Zero then
         Incr := False;
      elsif Mode = Up then
         Incr := not Neg;
      elsif Mode = Down then
         Incr := Neg;
      elsif Rest = 1 then
         Incr := False;
      elsif Rest = 3 or else Mode = Away then
         Incr := True;
      else
         Incr := Kp > 0 and then (Character'Pos (N (Kp)) - 48) mod 2 = 1;
      end if;
      if Incr then
         for I in reverse 1 .. Kp loop
            if N (I) = '9' then
               N (I) := '0';
            else
               N (I) := Character'Succ (N (I));
               return N;
            end if;
         end loop;
         return '1' & N;
      end if;
      return N;
   end Round_Int;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   --  gfortran first rounds to nearest at 20 digits below the last written digit, then applies the directed
   --  rounding to the digits that are left.
   procedure Limit_Digits (Ds : String; Pt : Integer; Keep : Long_Long_Integer;
                           Out_Ds : out Unbounded_String; Out_Pt : out Integer)
   is
      Ext : constant Long_Long_Integer := Keep + 20;
   begin
      Out_Pt := Pt;
      if Ext >= Long_Long_Integer (Ds'Length) then
         Out_Ds := To_Unbounded_String (Ds);
      elsif Ext < 0 then
         Out_Ds := Null_Unbounded_String;
      else
         Out_Ds := To_Unbounded_String (Round_Int (Ds, Ext, False, Even));
         if Long_Long_Integer (Length (Out_Ds)) > Ext then
            Out_Ds := To_Unbounded_String ("1");
            Out_Pt := Pt + 1;
         end if;
         while Length (Out_Ds) > 0 and then Element (Out_Ds, Length (Out_Ds)) = '0' loop
            Delete (Out_Ds, Length (Out_Ds), Length (Out_Ds));
         end loop;
      end if;
   end Limit_Digits;

   function Non_Finite (X : Real; Plus : Boolean; W : Natural) return String is
      Neg  : constant Boolean := (Number.To_Bits (X) and 16#8000_0000_0000_0000#) /= 0;
      Sign : constant String := (if Neg then "-" elsif Plus then "+" else "");
   begin
      if (Number.To_Bits (X) and 16#000F_FFFF_FFFF_FFFF#) /= 0 then
         return (if W = 0 then "NaN" elsif W >= 3 then Right ("NaN", W) else Stars (W));
      elsif W /= 0 and then Sign'Length + 8 <= W then
         return Right (Sign & "Infinity", W);
      elsif W = 0 or else Sign'Length + 3 <= W then
         return Right (Sign & "Inf", W);
      end if;
      return Stars (W);
   end Non_Finite;

   procedure Spend (S : in out State; N : Natural) is
   begin
      if Long_Long_Integer (N) > S.Budget then
         Fail (Limit, "the work of one call is limited");
      end if;
      S.Budget := S.Budget - Long_Long_Integer (N);
   end Spend;

   procedure Put (S : in out State; Text : String) is
   begin
      Spend (S, Text'Length + 1);
      if S.Pos > Length (S.Rec) then
         Append (S.Rec, String'[1 .. S.Pos - Length (S.Rec) => ' ']);
      end if;
      Overwrite (S.Rec, S.Pos + 1, Text);
      S.Pos := S.Pos + Text'Length;
   end Put;

   procedure End_Record (S : in out State) is
   begin
      Spend (S, Length (S.Rec) + 1);
      S.Records.Append (S.Rec);
      S.Rec := Null_Unbounded_String;
      S.Pos := 0;
   end End_Record;

   function Sign_Str (S : State; Neg : Boolean) return String is (if Neg then "-" elsif S.Plus then "+" else "");

   function Fit (S : String; W : Natural) return String is
     (if W = 0 then S elsif S'Length > W then Stars (W) else Right (S, W));

   function Point (S : State) return String is (if S.Comma then "," else ".");

   function Pad_Min (D : String; M : Integer) return String is
     (if M > D'Length then [1 .. M - D'Length => '0'] & D else D);

   function Fmt_Int (S : State; Neg : Boolean; Mag : Unsigned_64; W : Natural; M : Integer) return String is
      Dg : constant String := (if Mag = 0 and then M = 0 then "" else Pad_Min (Format_U (Mag, 10), M));
   begin
      if M > 0 and then W > 0 and then M > W then
         Fail (BadFormat, "minimum digits larger than the width");
      end if;
      return (if Dg'Length = 0 then [1 .. Natural'Max (W, 1) => ' '] else Fit (Sign_Str (S, Neg) & Dg, W));
   end Fmt_Int;

   function Fmt_Radix (Bits : Unsigned_64; Radix : Positive; W : Natural; M : Integer) return String is
      Dg : constant String := (if Bits = 0 and then M = 0 then "" else Pad_Min (Format_U (Bits, Radix), M));
   begin
      if M > 0 and then W > 0 and then M > W then
         Fail (BadFormat, "minimum digits larger than the width");
      end if;
      return Fit (Dg, W);
   end Fmt_Radix;

   function Is_Neg (X : Real) return Boolean is ((Number.To_Bits (X) and 16#8000_0000_0000_0000#) /= 0);

   function Fmt_F (S : State; X : Real; W, D : Natural; Scale : Integer; Lead0 : Boolean) return String is
      Neg   : constant Boolean := Is_Neg (X);
      Ds0   : Unbounded_String;
      Pt0   : Integer;
      Ds    : Unbounded_String;
      Pt    : Integer;
   begin
      if not Number.Is_Finite (X) then
         return Non_Finite (X, S.Plus, W);
      end if;
      Expand (X, Ds0, Pt0);
      Ds := Ds0;
      Pt := Pt0;
      declare
         Keep : Long_Long_Integer :=
           Long_Long_Integer (Pt0) + (if Length (Ds0) > 0 then Long_Long_Integer (Scale) else 0) + Long_Long_Integer (D);
      begin
         if S.Mode in Up | Down then
            Limit_Digits (To_String (Ds0), Pt0, Keep, Ds, Pt);
            Keep := Keep + Long_Long_Integer (Pt - Pt0);
         end if;
         declare
            N0    : constant String := Round_Int (To_String (Ds), Keep, Neg, S.Mode);
            N     : constant String := (if N0'Length < D then [1 .. D - N0'Length => '0'] & N0 else N0);
            Split : constant Natural := N'Length - D;
            Lead  : Natural := 0;
         begin
            while Lead < Split and then N (N'First + Lead) = '0' loop
               Lead := Lead + 1;
            end loop;
            declare
               Int_S : constant String := N (N'First + Lead .. N'First + Split - 1);
               Frac  : constant String := N (N'First + Split .. N'Last);
               Sign  : constant String := Sign_Str (S, Neg);
               function Build (Zero : Boolean) return String is
                 (Sign & (if Int_S'Length = 0 and then Zero then "0" else "") & Int_S & Point (S) & Frac);
            begin
               if Int_S'Length > 0 then
                  return Fit (Build (False), W);
               elsif W = 0 then
                  return Build (D = 0 or else Lead0);
               elsif Build (True)'Length <= W then
                  return Right (Build (True), W);
               elsif D = 0 or else Build (False)'Length > W then
                  return Stars (W);
               end if;
               return Right (Build (False), W);
            end;
         end;
      end;
   end Fmt_F;

   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   function Fmt_Exp (S : State; X : Real; Form, Letter : Character; W, D : Natural; E : Integer) return String is
      Neg  : constant Boolean := Is_Neg (X);
      Ds   : Unbounded_String;
      Pt   : Integer;
      Zero : Boolean;
      K    : constant Long_Long_Integer := Long_Long_Integer (S.Scale);
      Di   : constant Long_Long_Integer := Long_Long_Integer (D);
      E10  : Long_Long_Integer;
      Nd   : Long_Long_Integer;
      Intd : Long_Long_Integer;
   begin
      Expand (X, Ds, Pt);
      Zero := Length (Ds) = 0;
      E10 := (if Zero then 0 else Long_Long_Integer (Pt));
      if Form = 'S' then
         Nd := Di + 1;
         Intd := 1;
      elsif Form = 'N' then
         declare
            Sci : constant Long_Long_Integer := (if Zero then 0 else E10 - 1);
            Q   : constant Long_Long_Integer := (Sci - (Sci mod 3));
         begin
            Nd := Di + Sci - Q + 1;
            Intd := Sci - Q + 1;
         end;
      elsif K > 0 then
         Nd := Di + 1;
         Intd := K;
      else
         Nd := Di + K;
         Intd := K;
      end if;
      if Nd <= 0 or else (Form = 'E' and then K > Di + 1) then
         Fail (BadFormat, "scale factor out of range for the digits");
      end if;
      declare
         Ndu : constant Natural := Natural (Nd);
         N   : Unbounded_String :=
           To_Unbounded_String (if Zero then String'[1 .. Ndu => '0'] else Round_Int (To_String (Ds), Nd, Neg, S.Mode));
      begin
         if Length (N) > Ndu then
            Head (N, Ndu);
            E10 := E10 + 1;
            if Form = 'N' then
               declare
                  Sci : constant Long_Long_Integer := E10 - 1;
               begin
                  Intd := Sci mod 3 + 1;
                  N := To_Unbounded_String (String'[1 .. Natural (Di + Intd) => '0']);
                  Replace_Element (N, 1, '1');
               end;
            end if;
         end if;
         declare
            Exp_V : constant Long_Long_Integer :=
              (if Zero then 0
               elsif Form = 'S' then E10 - 1
               elsif Form = 'N' then (E10 - 1) - ((E10 - 1) mod 3)
               else E10 - K);
            A        : constant Unsigned_64 := Unsigned_64 (abs Exp_V);
            Overflow : constant Natural := (if Neg or else S.Plus then 1 else 0) + 1 + D;
            Ee       : constant Integer := (if W = 0 and then E < 0 then (if S.Kind4 then 2 else 3) else E);
            Es       : Unbounded_String;
            Sgn      : constant Character := (if Exp_V < 0 then '-' else '+');
         begin
            if Ee >= 0 then
               if Ee < 20 and then A >= 10 ** Ee then
                  return Stars (if W = 0 then Overflow else W);
               end if;
               Es := To_Unbounded_String (Letter & Sgn & Pad_Min (Format_U (A, 10), Ee));
            elsif A <= 99 then
               Es := To_Unbounded_String (Letter & Sgn & Pad_Min (Format_U (A, 10), 2));
            elsif A <= 999 then
               Es := To_Unbounded_String (Sgn & Format_U (A, 10));
            else
               return Stars (W);
            end if;
            declare
               Digs : constant String := To_String (N);
               function Build (Lead : Boolean) return String is
                  Sign : constant String := Sign_Str (S, Neg);
               begin
                  if Intd > 0 then
                     return Sign & Digs (1 .. Natural (Intd)) & Point (S) & Digs (Natural (Intd) + 1 .. Digs'Last)
                       & To_String (Es);
                  end if;
                  return Sign & (if Lead then "0" else "") & Point (S) & String'[1 .. Natural (-Intd) => '0']
                    & Digs & To_String (Es);
               end Build;
            begin
               if W = 0 then
                  return Build (True);
               elsif Build (True)'Length <= W then
                  return Right (Build (True), W);
               elsif Intd <= 0 and then Build (False)'Length <= W then
                  return Right (Build (False), W);
               end if;
               return Stars (W);
            end;
         end;
      end;
   end Fmt_Exp;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Fmt_G (S : State; X : Real; W, D : Natural; E : Integer; Letter : Character) return String is
      Ds, D16 : Unbounded_String;
      Pt, Pt16 : Integer;
      Di      : constant Long_Long_Integer := Long_Long_Integer (D);
      E10     : Long_Long_Integer;
   begin
      if not Number.Is_Finite (X) then
         return Non_Finite (X, S.Plus, W);
      elsif D = 0 and then S.Scale <= 0 then
         Fail (BadFormat, "G needs d above 0 for a real");
      end if;
      Expand (X, Ds, Pt);
      E10 := (if Length (Ds) = 0 then 1 else Long_Long_Integer (Pt));
      if Length (Ds) > 0 then
         --  the choice looks at the value rounded to 16 digits, then a tie goes away from zero
         Limit_Digits (To_String (Ds), Pt, -4, D16, Pt16);
         E10 := Long_Long_Integer (Pt16);
         if Long_Long_Integer'(Round_Int (To_String (D16), Di, Is_Neg (X), (if S.Mode = Even then Away else S.Mode))'Length)
           > Di
         then
            E10 := E10 + 1;
         end if;
      end if;
      if E10 in 0 .. Di then
         declare
            Dd   : constant Natural := Natural (Di - E10);
            Tail : constant Natural := (if E >= 0 then E + 2 else 4);
         begin
            if W = 0 then
               return Fmt_F (S, X, 0, Dd, 0, True);
            elsif W <= Tail then
               return Stars (W);
            end if;
            declare
               F : constant String := Fmt_F (S, X, W - Tail, Dd, 0, False);
            begin
               return (if F (F'First) = '*' then Stars (W) else F & String'[1 .. Tail => ' ']);
            end;
         end;
      end if;
      return Fmt_Exp (S, X, 'E', Letter, W, D, E);
   end Fmt_G;

   function Fmt_A (T : String; W : Integer) return String is
     (if W < 0 then T elsif T'Length >= W then T (T'First .. T'First + W - 1) else Right (T, W));

   function Fmt_L (B : Boolean; W : Natural) return String is
      C : constant String := (if B then "T" else "F");
   begin
      return (if W = 0 then C else Right (C, W));
   end Fmt_L;

   function Exp_Or_Special (S : State; X : Real; Form, Letter : Character; W, D : Natural; E : Integer) return String
   is (if Number.Is_Finite (X) then Fmt_Exp (S, X, Form, Letter, W, D, E) else Non_Finite (X, S.Plus, W));

   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   procedure Data (S : in out State; It : Item) is
      V : constant Value := S.Vals (S.Vi + 1);
      Is_Int : constant Boolean := V.Kind in Int4 | Int8;
      Is_Rl  : constant Boolean := V.Kind in Real4 | Real8;
      Mag    : constant Unsigned_64 := (if V.Int < 0 then Unsigned_64 (-(V.Int + 1)) + 1 else Unsigned_64 (V.Int));
      Nonzero : constant Boolean := (if Is_Int then V.Int /= 0 else (V.Bits * 2) /= 0);
   begin
      S.Vi := S.Vi + 1;
      S.Kind4 := V.Kind = Real4;
      if It.Kind = Int and then It.Letter = 'I' and then Is_Int then
         Put (S, Fmt_Int (S, V.Int < 0, Mag, It.W, It.M));
      elsif It.Kind = Int and then It.Letter /= 'I' and then (Is_Int or else Is_Rl) then
         Put (S, Fmt_Radix (V.Bits, (case It.Letter is when 'B' => 2, when 'O' => 8, when others => 16), It.W, It.M));
      elsif It.Kind = Float_Item and then Is_Rl then
         if It.Letter = 'F' then
            Put (S, Fmt_F (S, V.Num, It.W, It.D, S.Scale, False));
         elsif It.Letter = 'G' then
            Put (S, Fmt_G (S, V.Num, It.W, It.D, It.E, 'E'));
         elsif It.Mode in 'N' | 'S' then
            Put (S, Exp_Or_Special (S, V.Num, It.Mode, 'E', It.W, It.D, It.E));
         elsif It.Mode = ' ' then
            Put (S, Exp_Or_Special (S, V.Num, 'E', It.Letter, It.W, It.D, It.E));
         else
            Fail (Unsupported, "this edit descriptor is not written");
         end if;
      elsif It.Kind = G0 and then Is_Rl then
         Put (S, Fmt_G (S, V.Num, 0, (if It.D >= 0 then It.D elsif V.Kind = Real4 then 9 else 17), -1, 'E'));
      elsif It.Kind = Logical and then V.Kind = Logical then
         Put (S, Fmt_L (V.Flag, It.W));
      elsif It.Kind = Logical and then (Is_Int or else Is_Rl) then
         Put (S, Fmt_L (Nonzero, It.W));
      elsif It.Kind = Char and then V.Kind = Text then
         Put (S, Fmt_A (To_String (V.Chars), It.W));
      elsif It.Kind = Float_Item and then It.Letter = 'G' and then Is_Int then
         Put (S, Fmt_Int (S, V.Int < 0, Mag, It.W, -1));
      elsif It.Kind = Float_Item and then It.Letter = 'G' and then V.Kind = Logical then
         Put (S, Fmt_L (V.Flag, It.W));
      elsif It.Kind = Float_Item and then It.Letter = 'G' and then V.Kind = Text then
         Put (S, Fmt_A (To_String (V.Chars), (if It.W = 0 then -1 else It.W)));
      elsif It.Kind = G0 and then Is_Int then
         Put (S, Fmt_Int (S, V.Int < 0, Mag, 0, -1));
      elsif It.Kind = G0 and then V.Kind = Logical then
         Put (S, Fmt_L (V.Flag, 1));
      elsif It.Kind = G0 and then V.Kind = Text then
         Put (S, To_String (V.Chars));
      else
         Fail (Mismatch, "the value does not agree with the edit descriptor");
      end if;
   end Data;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Has_Data (Items : Item_Vectors.Vector; First, Last : Integer) return Boolean is
     (for some I in First .. Last => Is_Data (Items (I).Kind));

   --  Runs the items First .. Last; returns True when the output ends (no value for a data descriptor, or ':').
   pragma Annotate (GNATcheck, Exempt_On, "Recursive_Subprograms", "the grammar is recursive by nature");
   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   function Run (S : in out State; Items : Item_Vectors.Vector; First, Last : Integer) return Boolean is
      I : Integer := First;
   begin
      while I <= Last loop
         declare
            It : constant Item := Items (I);
            Last_Item : constant Integer := (if It.Kind in Group | Unlimited then It.Span else I);
         begin
            for Count in 1 .. It.Repeat loop
               Spend (S, 1);
               case It.Kind is
                  when Int | Float_Item | G0 | Logical | Char =>
                     if S.Vi >= S.N then
                        return True;
                     end if;
                     Data (S, It);
                  when Text =>
                     Put (S, To_String (It.Text));
                  when X | TR =>
                     S.Pos := S.Pos + It.W;
                  when T =>
                     S.Pos := It.W - 1;
                  when TL =>
                     S.Pos := (if It.W > S.Pos then 0 else S.Pos - It.W);
                  when Slash =>
                     End_Record (S);
                  when Colon =>
                     if S.Vi >= S.N then
                        return True;
                     end if;
                  when Sign =>
                     S.Plus := It.Letter = 'P';
                  when Scale =>
                     S.Scale := It.W;
                  when Blank | Group_End =>
                     null;
                  when Decimal =>
                     S.Comma := It.Letter = 'C';
                  when Round =>
                     S.Mode := (case It.Letter is
                                   when 'U' => Up, when 'D' => Down, when 'Z' => Zero, when 'C' => Away,
                                   when others => Even);
                  when Group =>
                     if Run (S, Items, I + 1, It.Span - 1) then
                        return True;
                     end if;
                  when Unlimited =>
                     if not Has_Data (Items, I + 1, It.Span - 1) then
                        Fail (NoData, "the unlimited group has no data descriptor");
                     end if;
                     loop
                        if Run (S, Items, I + 1, It.Span - 1) then
                           return True;
                        end if;
                     end loop;
               end case;
            end loop;
            I := Last_Item + 1;
         end;
      end loop;
      return False;
   end Run;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Write_Formatted (F : Format; Values : Value_Array) return Record_Vectors.Vector is
      S       : State (Values'Length);
      Items   : Item_Vectors.Vector renames F.Items;
      Restart : Integer := Items.First_Index;
      Start   : Integer;
      I       : Integer := Items.First_Index;
   begin
      S.Vals := Values;
      while I <= Items.Last_Index loop   --  the last group of the first level
         if Items (I).Kind in Group | Unlimited then
            Restart := I;
            I := Items (I).Span;
         end if;
         I := I + 1;
      end loop;
      Start := Items.First_Index;
      loop
         if Run (S, Items, Start, Items.Last_Index) or else S.Vi >= S.N then
            exit;
         elsif not Has_Data (Items, Restart, Items.Last_Index) then
            Fail (NoData, "values are left and the format has no data descriptor");
         end if;
         End_Record (S);
         Start := Restart;
      end loop;
      End_Record (S);
      return S.Records;
   end Write_Formatted;

end Ricemath_Fortranio.Format;
