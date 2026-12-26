with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ricemath_Fortranio.Errors;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio.Tables;

package body Ricemath_Fortranio.Format is

   use Ada.Strings.Unbounded;
   use Interfaces;
   use Tables;

   NUL : constant Character := ASCII.NUL;

   function Int4_Value (V : Integer_32) return Value is
     (Kind => Int4, Int => Long_Long_Integer (V), Bits => Unsigned_64 (Unsigned_32'Mod (V)), others => <>);
   function Int8_Value (V : Long_Long_Integer) return Value is
     (Kind => Int8, Int => V, Bits => Unsigned_64'Mod (V), others => <>);
   function Real4_Value (Bits : Unsigned_32) return Value is
     (Kind => Real4, Real => Number.From_Single_Bits (Bits), Bits => Unsigned_64 (Bits), others => <>);
   function Real8_Value (X : Real) return Value is
     (Kind => Real8, Real => X, Bits => Number.To_Bits (X), others => <>);
   function Logical_Value (B : Boolean) return Value is (Kind => Logical, Flag => B, others => <>);
   function Text_Value (S : String) return Value is (Kind => Text, Chars => To_Unbounded_String (S), others => <>);

   function Trim (N : Integer) return String is (Ada.Strings.Fixed.Trim (Integer'Image (N), Ada.Strings.Both));

   function Is_Data (K : Item_Kind) return Boolean is (K in Int | Real | G0 | Logical | Char);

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
         return (Kind => Format.Text, Text => Out_T, others => <>);
      end Text_Item;

      function Hollerith (N : Natural) return Item is
         Start : constant Natural := Pos;
      begin
         Pos := Pos + 1;
         if Pos + N > Text'Length then
            Bad ("the H text is shorter than its count", Start);
         end if;
         Pos := Pos + N;
         return (Kind => Format.Text,
                 Text => To_Unbounded_String (Text (Text'First + Pos - N .. Text'First + Pos - 1)), others => <>);
      end Hollerith;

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
               It := (Kind => Real, Letter => 'F', W => Number ("width"), others => <>);
               It.D := Dot_Number ("digits after the point");
               return It;
            when 'D' | 'E' | 'G' =>
               if C = 'D' and then not At_End and then Peek in 'C' | 'P' then
                  Pos := Pos + 1;
                  return (Kind => Decimal, Letter => Ada.Characters.Handling.To_Upper (Raw (Pos - 1)), others => <>);
               end if;
               It := (Kind => Real, Letter => C, others => <>);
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

      function Node (Depth : Natural) return Item_Kind;

      procedure Open_Group (Depth : Natural; Kind : Item_Kind; Repeat : Natural) is
         Index : Natural;
         Start : constant Natural := Pos;
      begin
         if Depth > Max_Depth then
            Errors.Fail (Limit, Arg, "more than 8 nested groups", Pos);
         end if;
         Pos := Pos + 1;
         Items.Append ((Kind => Kind, Repeat => Repeat, others => <>));
         Index := Items.Last_Index;
         Parse_List (Depth);
         if not Eat (')') then
            Bad ("missing ')' to close the group", Start);
         end if;
         Items.Append ((Kind => Group_End, others => <>));
         Items.Replace_Element (Index, (Items (Index) with delta Span => Items.Last_Index));
      end Open_Group;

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
            Items.Append ((Kind => Scale, W => (if C = '-' then -N else N), others => <>));
            return Scale;
         elsif C in '0' .. '9' then
            N := Number ("repeat count");
            C := (if At_End then NUL else Peek);
            case C is
               when 'X' =>
                  Pos := Pos + 1;
                  Items.Append ((Kind => X, W => N, others => <>));
                  return X;
               when 'P' =>
                  Pos := Pos + 1;
                  Items.Append ((Kind => Scale, W => N, others => <>));
                  return Scale;
               when 'H' =>
                  Items.Append (Hollerith (N));
                  return Text;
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
                  Items.Append ((Kind => Slash, Repeat => N, others => <>));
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
               return Text;
            when '/' =>
               Pos := Pos + 1;
               Items.Append ((Kind => Slash, others => <>));
               return Slash;
            when ':' =>
               Pos := Pos + 1;
               Items.Append ((Kind => Colon, others => <>));
               return Colon;
            when others =>
               It := Descriptor;
               Items.Append (It);
               return It.Kind;
         end case;
      end Node;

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
