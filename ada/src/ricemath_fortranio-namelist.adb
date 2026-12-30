with Ada.Characters.Handling;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ricemath_Fortranio.Errors;
with Ricemath_Fortranio.Format;
with Ricemath_Fortranio.List;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio.Tables;

package body Ricemath_Fortranio.Namelist is

   use Ricemath_Fortranio.Tables;
   use type Part_Vectors.Vector;
   use type Ada.Containers.Count_Type;

   package Natural_Vectors is new Ada.Containers.Vectors (Natural, Natural);

   Bad_Target : exception;

   -----------------------------------------------------------------------------------------------------------
   --  Small helpers

   function Img (N : Long_Long_Integer) return String is
      S : constant String := Long_Long_Integer'Image (N);
   begin
      return (if S (S'First) = ' ' then S (S'First + 1 .. S'Last) else S);
   end Img;

   function Is_Space (C : Character) return Boolean is (C in ' ' | ASCII.HT | ASCII.CR | ASCII.LF | ASCII.VT | ASCII.FF);

   function Trim (S : String) return String is
      First : Natural := S'First;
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

   function Lower (S : String) return String is (Ada.Characters.Handling.To_Lower (S));
   function Upper (S : String) return String is (Ada.Characters.Handling.To_Upper (S));

   function Is_Ident_Start (C : Character) return Boolean is
     (C in 'a' .. 'z' | 'A' .. 'Z' | '_');
   function Is_Ident (C : Character) return Boolean is
     (Is_Ident_Start (C) or else C in '0' .. '9');
   function Is_Digit (C : Character) return Boolean is (C in '0' .. '9');

   function Pad_Right (S : String; W : Natural) return String is
     (S & Ada.Strings.Fixed."*" (Natural'Max (0, W - S'Length), ' '));

   -----------------------------------------------------------------------------------------------------------
   --  Typed values

   function Try_Real (Text : String; Ok : out Boolean) return Real is
   begin
      Ok := True;
      return Number.Parse_Real_Free (Text);
   exception
      when Fortranio_Error =>
         Ok := False;
         return 0.0;
   end Try_Real;

   function Try_Int (Text : String; Ok : out Boolean) return Long_Long_Integer is
      Start : Natural := Text'First;
   begin
      Ok := False;
      if Text'Length > 0 and then Text (Start) in '+' | '-' then
         Start := Start + 1;
      end if;
      if Start > Text'Last then
         return 0;
      end if;
      for I in Start .. Text'Last loop
         if not Is_Digit (Text (I)) then
            return 0;
         end if;
      end loop;
      Ok := True;
      return Long_Long_Integer'Value (Text);
   exception
      when Constraint_Error =>
         Ok := False;
         return 0;
   end Try_Int;

   function Real_Of (V : Raw_Value) return Real is
   begin
      if V.Value.Kind = Word then
         return Number.Parse_Real_Free (To_String (V.Value.A));
      end if;
      Errors.Fail (BadNumber, "value", "a real number is needed", V.Offset);
   end Real_Of;

   function Int_Of (V : Raw_Value) return Long_Long_Integer is
      Ok : Boolean := False;
      X  : Long_Long_Integer := 0;
   begin
      if V.Value.Kind = Word then
         X := Try_Int (To_String (V.Value.A), Ok);
      end if;
      if not Ok then
         Errors.Fail (BadNumber, "value", "an integer is needed", V.Offset);
      end if;
      return X;
   end Int_Of;

   function Logical_Of (V : Raw_Value) return Boolean is
   begin
      if V.Value.Kind = Word then
         declare
            W     : constant String := Lower (To_String (V.Value.A));
            First : Natural := W'First;
            Last  : Natural := W'Last;
         begin
            while First <= Last and then W (First) = '.' loop
               First := First + 1;
            end loop;
            while Last >= First and then W (Last) = '.' loop
               Last := Last - 1;
            end loop;
            if W (First .. Last) in "t" | "true" then
               return True;
            elsif W (First .. Last) in "f" | "false" then
               return False;
            end if;
         end;
      end if;
      Errors.Fail (BadLogical, "value", "a logical is needed", V.Offset);
   end Logical_Of;

   function Text_Of (V : Raw_Value) return Unbounded_String is
   begin
      if V.Value.Kind in Word | Text then
         return V.Value.A;
      end if;
      Errors.Fail (Mismatch, "value", "a text is needed", V.Offset);
   end Text_Of;

   function Complex_Of (V : Raw_Value) return Complex_Pair is
   begin
      if V.Value.Kind = Complex then
         return (Re => Number.Parse_Real_Free (To_String (V.Value.A)),
                 Im => Number.Parse_Real_Free (To_String (V.Value.B)));
      end if;
      Errors.Fail (BadNumber, "value", "a complex value is needed", V.Offset);
   end Complex_Of;

   -----------------------------------------------------------------------------------------------------------
   --  Parser

   type Scan (Len : Natural) is record
      T      : String (1 .. Len);
      I      : Natural := 0;   --  the offset of the next character
      Style  : Dialect;
      Starts : Natural_Vectors.Vector;
   end record;

   function Make (Text : String; Style : Dialect) return Scan is
      Starts : Natural_Vectors.Vector;
   begin
      Starts.Append (0);
      for K in Text'Range loop
         if Text (K) = ASCII.LF then
            Starts.Append (K - Text'First + 1);
         end if;
      end loop;
      return (Len => Text'Length, T => Text, I => 0, Style => Style, Starts => Starts);
   end Make;

   function At_Char (S : Scan; K : Natural) return Character is
     (if K < S.Len then S.T (K + 1) else ASCII.NUL);

   procedure Loc (S : Scan; Offset : Natural; Line, Column : out Positive) is
      Lo : Natural := 0;
      Hi : Natural := Natural (S.Starts.Length);   --  the count of starts <= Offset lies in Lo .. Hi
   begin
      while Lo < Hi loop
         declare
            Mid : constant Natural := (Lo + Hi) / 2;
         begin
            if S.Starts (Mid) <= Offset then
               Lo := Mid + 1;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      Line := Lo;
      Column := Offset - S.Starts (Lo - 1) + 1;
   end Loc;

   procedure Fail_Bad (S : Scan; Reason : String) is
   begin
      Errors.Fail (BadFormat, "text", Reason, S.I);
   end Fail_Bad;

   procedure Skip (S : in out Scan) is
   begin
      while S.I < S.Len loop
         case S.T (S.I + 1) is
            when ' ' | ASCII.HT | ASCII.CR | ASCII.LF =>
               S.I := S.I + 1;
            when '!' =>
               while S.I < S.Len and then S.T (S.I + 1) /= ASCII.LF loop
                  S.I := S.I + 1;
               end loop;
            when others =>
               return;
         end case;
      end loop;
   end Skip;

   function Ident (S : in out Scan) return String is
      Start : constant Natural := S.I;
   begin
      if not Is_Ident_Start (At_Char (S, S.I)) then
         return "";
      end if;
      while Is_Ident (At_Char (S, S.I)) loop
         S.I := S.I + 1;
      end loop;
      return Lower (S.T (Start + 1 .. S.I));
   end Ident;

   procedure Skip_Blanks (S : in out Scan) is
   begin
      while At_Char (S, S.I) in ' ' | ASCII.HT loop
         S.I := S.I + 1;
      end loop;
   end Skip_Blanks;

   procedure Read_Int (S : in out Scan; Found : out Boolean; Value : out Long_Long_Integer) is
      Start : Natural;
   begin
      Skip_Blanks (S);
      Start := S.I;
      Value := 0;
      if At_Char (S, S.I) in '+' | '-' then
         S.I := S.I + 1;
      end if;
      while Is_Digit (At_Char (S, S.I)) loop
         S.I := S.I + 1;
      end loop;
      Found := S.I /= Start;
      if not Found then
         return;
      end if;
      begin
         Value := Long_Long_Integer'Value (S.T (Start + 1 .. S.I));
      exception
         when Constraint_Error =>
            Errors.Fail (Overflow, "text", "bad subscript number", Start);
      end;
      Skip_Blanks (S);
   end Read_Int;

   function Read_Subs (S : in out Scan) return Sub_Vectors.Vector is
      Result : Sub_Vectors.Vector;
   begin
      S.I := S.I + 1;   --  (
      loop
         declare
            A_Found, B_Found, C_Found : Boolean := False;
            A, B, C : Long_Long_Integer := 0;
         begin
            Read_Int (S, A_Found, A);
            if At_Char (S, S.I) = ':' then
               S.I := S.I + 1;
               Read_Int (S, B_Found, B);
               if At_Char (S, S.I) = ':' then
                  S.I := S.I + 1;
                  Read_Int (S, C_Found, C);
               end if;
               Result.Append
                 (Sub'(Is_Range => True, Index => 0, Has_Low => A_Found, Has_High => B_Found, Has_Step => C_Found,
                   Low => A, High => B, Step => C));
            elsif A_Found then
               Result.Append (Sub'(Is_Range => False, Index => A, others => <>));
            else
               Fail_Bad (S, "a subscript is needed");
            end if;
         end;
         case At_Char (S, S.I) is
            when ',' =>
               S.I := S.I + 1;
            when ')' =>
               S.I := S.I + 1;
               return Result;
            when others =>
               Fail_Bad (S, "`,` or `)` is needed in the subscripts");
         end case;
         if Result.Length > 7 then
            Fail_Bad (S, "more than 7 subscripts");
         end if;
      end loop;
   end Read_Subs;

   function Target (S : in out Scan) return Part_Vectors.Vector is
      Parts : Part_Vectors.Vector;
   begin
      loop
         declare
            Name : constant String := Ident (S);
            P    : Part;
         begin
            if Name = "" then
               Fail_Bad (S, "a name is needed");
            end if;
            P.Name := To_Unbounded_String (Name);
            if At_Char (S, S.I) = '(' then
               P.Subs := Read_Subs (S);
            end if;
            Parts.Append (P);
         end;
         if At_Char (S, S.I) = '%' then
            S.I := S.I + 1;
         else
            return Parts;
         end if;
         if Parts.Length > 16 then
            Fail_Bad (S, "too many components");
         end if;
      end loop;
   end Target;

   function Is_New_Name (S : Scan) return Boolean is
      K : Natural := S.I;
   begin
      if not Is_Ident_Start (At_Char (S, K)) then
         return False;
      end if;
      loop
         while Is_Ident (At_Char (S, K)) loop
            K := K + 1;
         end loop;
         while Is_Space (At_Char (S, K)) and then K < S.Len loop
            K := K + 1;
         end loop;
         if At_Char (S, K) = '(' then
            while K < S.Len and then S.T (K + 1) /= ')' loop
               K := K + 1;
            end loop;
            K := K + 1;
            while Is_Space (At_Char (S, K)) and then K < S.Len loop
               K := K + 1;
            end loop;
         end if;
         case At_Char (S, K) is
            when '=' =>
               return True;
            when '%' =>
               K := K + 1;
               while Is_Space (At_Char (S, K)) and then K < S.Len loop
                  K := K + 1;
               end loop;
               if not Is_Ident_Start (At_Char (S, K)) then
                  return False;
               end if;
            when others =>
               return False;
         end case;
      end loop;
   end Is_New_Name;

   function Is_End (S : Scan) return Natural is
      C : constant Character := At_Char (S, S.I);
   begin
      if C = '/' then
         return 1;
      elsif C in '$' | '&' then
         declare
            Tail : constant String :=
              (if S.I + 1 < S.Len then S.T (S.I + 2 .. Natural'Min (S.Len, S.I + 4)) else "");
         begin
            if Tail'Length >= 3 and then Lower (Tail (Tail'First .. Tail'First + 2)) = "end"
              and then not Is_Ident (At_Char (S, S.I + 4))
            then
               return 4;
            elsif C = '$' and then not Is_Ident_Start (At_Char (S, S.I + 1)) then
               return 1;
            end if;
         end;
      end if;
      return 0;
   end Is_End;

   function Quoted (S : in out Scan) return Unbounded_String is
      Q      : constant Character := S.T (S.I + 1);
      Start  : constant Natural := S.I;
      Result : Unbounded_String;
   begin
      S.I := S.I + 1;
      loop
         if S.I >= S.Len then
            Errors.Fail (EndOfInput, "text", "a text in quotes is not closed", Start);
         end if;
         declare
            C : constant Character := S.T (S.I + 1);
         begin
            S.I := S.I + 1;
            if C = Q then
               if At_Char (S, S.I) = Q then
                  Append (Result, Q);
                  S.I := S.I + 1;
               else
                  return Result;
               end if;
            else
               Append (Result, C);
            end if;
         end;
      end loop;
   end Quoted;

   function Complex_Raw (S : in out Scan) return Raw is
      Start : constant Natural := S.I;
      Close : Natural := Start;
   begin
      while Close < S.Len and then S.T (Close + 1) /= ')' loop
         Close := Close + 1;
      end loop;
      if Close >= S.Len then
         Fail_Bad (S, "a complex value is not closed");
      end if;
      declare
         Inner : constant String := S.T (Start + 2 .. Close);
         Comma : constant Natural := Ada.Strings.Fixed.Index (Inner, ",");
      begin
         if Comma = 0 then
            Fail_Bad (S, "a complex value needs two parts");
         end if;
         S.I := Close + 1;
         return (Kind => Complex,
                 A => To_Unbounded_String (Trim (Inner (Inner'First .. Comma - 1))),
                 B => To_Unbounded_String (Trim (Inner (Comma + 1 .. Inner'Last))));
      end;
   end Complex_Raw;

   function Read_Value (S : in out Scan) return Raw_Value is
      Start : constant Natural := S.I;
      Result : Raw_Value;
      C : constant Character := At_Char (S, S.I);
   begin
      Result.Offset := Start;
      Loc (S, Start, Result.Line, Result.Column);
      if C in ''' | '"' then
         Result.Value := (Kind => Text, A => Quoted (S), B => Null_Unbounded_String);
         return Result;
      elsif C = '(' then
         Result.Value := Complex_Raw (S);
         return Result;
      end if;
      while S.I < S.Len
        and then At_Char (S, S.I) not in ' ' | ASCII.HT | ASCII.CR | ASCII.LF | ',' | '/' | '!' | '=' | '(' | '$'
                                       | ''' | '"'
      loop
         S.I := S.I + 1;
      end loop;
      declare
         Token : constant String := S.T (Start + 1 .. S.I);
         Star : constant Natural := Ada.Strings.Fixed.Index (Token, "*");
      begin
         if Token = "" then
            Fail_Bad (S, "a value is needed");
         end if;
         if Star > Token'First and then (for all K in Token'First .. Star - 1 => Is_Digit (Token (K))) then
            declare
               N    : Long_Long_Integer := 0;
               Rest : constant String := Token (Star + 1 .. Token'Last);
               Bad  : Boolean := False;
            begin
               begin
                  N := Long_Long_Integer'Value (Token (Token'First .. Star - 1));
                  Bad := N not in 1 .. 1_000_000_000;
               exception
                  when Constraint_Error =>
                     Bad := True;
               end;
               if Bad then
                  Errors.Fail (Limit, "text", "bad repeat count", Start);
               end if;
               Result.Repeat := Positive (N);
               if Rest /= "" then
                  Result.Value := (Kind => Word, A => To_Unbounded_String (Rest), B => Null_Unbounded_String);
                  return Result;
               end if;
               declare
                  D : constant Character := At_Char (S, S.I);
               begin
                  if D in ''' | '"' then
                     Result.Value := (Kind => Text, A => Quoted (S), B => Null_Unbounded_String);
                  elsif D = '(' then
                     Result.Value := Complex_Raw (S);
                  else
                     Result.Value := (Kind => Null_Value, others => <>);
                  end if;
                  return Result;
               end;
            end;
         end if;
         Result.Value := (Kind => Word, A => To_Unbounded_String (Token), B => Null_Unbounded_String);
         return Result;
      end;
   end Read_Value;

   function Read_Assignment (S : in out Scan) return Assignment is
      Result : Assignment;
   begin
      Result.Offset := S.I;
      Loc (S, S.I, Result.Line, Result.Column);
      Result.Parts := Target (S);
      Skip (S);
      if At_Char (S, S.I) /= '=' then
         Fail_Bad (S, "`=` is needed after the name");
      end if;
      S.I := S.I + 1;
      loop
         Skip (S);
         exit when S.I >= S.Len or else Is_End (S) /= 0
           or else (At_Char (S, S.I) = '&' and then S.Style = Standard);
         if At_Char (S, S.I) = ',' then
            declare
               V : Raw_Value;
            begin
               V.Offset := S.I;
               Loc (S, S.I, V.Line, V.Column);
               Result.Values.Append (V);
               S.I := S.I + 1;
            end;
         else
            exit when Is_New_Name (S);
            Result.Values.Append (Read_Value (S));
            Skip (S);
            if At_Char (S, S.I) = ',' then
               S.I := S.I + 1;
            end if;
         end if;
      end loop;
      return Result;
   end Read_Assignment;

   --  The next group, or False when the text has no more.
   procedure Read_Group (S : in out Scan; Found : out Boolean; Result : out Group) is
      Ignore : Positive;
   begin
      Found := False;
      loop
         if S.I >= S.Len then
            return;
         end if;
         if S.Style = Datcom then
            declare
               At_Line_Start : constant Boolean := S.I = 0 or else S.T (S.I) = ASCII.LF;
            begin
               if At_Line_Start and then At_Char (S, S.I) not in ' ' | '$' | ASCII.LF | ASCII.CR | ASCII.HT then
                  while S.I < S.Len and then S.T (S.I + 1) /= ASCII.LF loop
                     S.I := S.I + 1;
                  end loop;
                  pragma Annotate (GNATcheck, Exempt_On, "Goto_Statements", "a goto to the loop end replaces a deeply nested else branch");
                  goto Continue;
                  pragma Annotate (GNATcheck, Exempt_Off, "Goto_Statements");
               end if;
            end;
         end if;
         if At_Char (S, S.I) in '&' | '$' and then Is_Ident_Start (At_Char (S, S.I + 1)) then
            exit;
         end if;
         S.I := S.I + 1;
         <<Continue>>
      end loop;
      Loc (S, S.I, Result.Line, Ignore);
      S.I := S.I + 1;
      declare
         Name : constant String := Ident (S);
      begin
         if Name = "" then
            Fail_Bad (S, "a group name is needed");
         end if;
         Result.Name := To_Unbounded_String (Name);
      end;
      loop
         Skip (S);
         while At_Char (S, S.I) = ',' loop
            S.I := S.I + 1;
            Skip (S);
         end loop;
         if S.I >= S.Len then
            Errors.Fail (EndOfInput, "text", "the group is not closed", S.I);
         end if;
         declare
            N : constant Natural := Is_End (S);
         begin
            if N /= 0 then
               S.I := S.I + N;
               exit;
            end if;
         end;
         exit when S.Style = Datcom and then At_Char (S, S.I) = '$';
         Result.Assignments.Append (Read_Assignment (S));
      end loop;
      Found := True;
   end Read_Group;

   function Parse (Text : String; Style : Dialect := Standard) return Namelist is
      S      : Scan := Make (Text, Style);
      Result : Namelist;
      Found  : Boolean;
      G      : Group;
   begin
      loop
         G := (others => <>);
         Read_Group (S, Found, G);
         exit when not Found;
         Result.Groups.Append (G);
      end loop;
      return Result;
   end Parse;

   function Select_Group (List : Namelist; Group_Name : String) return Namelist is
      Result : Namelist;
      Wanted : constant String := Lower (Group_Name);
   begin
      for G of List.Groups loop
         if To_String (G.Name) = Wanted then
            Result.Groups.Append (G);
         end if;
      end loop;
      return Result;
   end Select_Group;

   -----------------------------------------------------------------------------------------------------------
   --  Getting typed values

   function Key (Parts : Part_Vectors.Vector) return String is
      Result : Unbounded_String;
   begin
      for K in Parts.First_Index .. Parts.Last_Index loop
         if K > 0 then
            Append (Result, '%');
         end if;
         Append (Result, Parts (K).Name);
      end loop;
      return To_String (Result);
   end Key;

   function Parse_Name (Name : String) return Part_Vectors.Vector is
      S     : Scan := Make (Name, Standard);
      Parts : constant Part_Vectors.Vector := Target (S);
   begin
      if S.I /= S.Len then
         Fail_Bad (S, "the name has extra text");
      end if;
      return Parts;
   end Parse_Name;

   package Position_Vectors renames Natural_Vectors;

   --  The flat positions (column-major) that an assignment writes, in order. Raises Bad_Target with the reason.
   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   function Targets
     (Subs : Sub_Vectors.Vector; Dims : Shape; Lower : Lower_Bounds) return Position_Vectors.Vector
   is
      Rank   : constant Natural := Dims'Length;
      Total  : Natural := 1;
      Result : Position_Vectors.Vector;

      function Low (K : Natural) return Long_Long_Integer is
        (if Lower'Length = 0 then 1 else Lower (Lower'First + K));
      function Extent (K : Natural) return Natural is (Dims (Dims'First + K));
   begin
      for K in 0 .. Rank - 1 loop
         if Extent (K) /= 0 and then Total > 2 ** 24 / Extent (K) then
            raise Bad_Target with "the array is too large";
         end if;
         Total := Total * Extent (K);
      end loop;
      if Lower'Length /= 0 and then Lower'Length /= Rank then
         raise Bad_Target with "the lower bounds do not fit the shape";
      end if;
      if Subs.Is_Empty then
         for K in 0 .. Total - 1 loop
            Result.Append (K);
         end loop;
         return Result;
      end if;
      if Natural (Subs.Length) /= Rank then
         raise Bad_Target with "the number of subscripts is not the rank of the array";
      end if;
      declare
         Stride : array (0 .. Rank - 1) of Natural := [others => 1];

         function Off (K : Natural; I : Long_Long_Integer) return Natural is
            O : constant Long_Long_Integer := I - Low (K);
         begin
            if O < 0 or else O >= Long_Long_Integer (Extent (K)) then
               raise Bad_Target with "subscript out of range";
            end if;
            return Natural (O);
         exception
            when Constraint_Error =>
               raise Bad_Target with "subscript out of range";
         end Off;
      begin
         for K in 1 .. Rank - 1 loop
            Stride (K) := Stride (K - 1) * Extent (K - 1);
         end loop;
         if (for all Item of Subs => not Item.Is_Range) then
            declare
               Start : Natural := 0;
            begin
               for K in 0 .. Rank - 1 loop
                  Start := Start + Off (K, Subs (K).Index) * Stride (K);
               end loop;
               for P in Start .. Total - 1 loop
                  Result.Append (P);
               end loop;
               return Result;
            end;
         end if;
         declare
            Lists : array (0 .. Rank - 1) of Position_Vectors.Vector;
         begin
            for K in 0 .. Rank - 1 loop
               declare
                  Item : constant Sub := Subs (K);
               begin
                  if not Item.Is_Range then
                     Lists (K).Append (Off (K, Item.Index));
                  else
                     declare
                        Step : constant Long_Long_Integer := (if Item.Has_Step then Item.Step else 1);
                        A    : constant Long_Long_Integer := (if Item.Has_Low then Item.Low else Low (K));
                        B    : constant Long_Long_Integer :=
                          (if Item.Has_High then Item.High else Low (K) + Long_Long_Integer (Extent (K)) - 1);
                        I    : Long_Long_Integer := A;
                     begin
                        if Step = 0 then
                           raise Bad_Target with "the step of a section is 0";
                        end if;
                        while (Step > 0 and then I <= B) or else (Step < 0 and then I >= B) loop
                           Lists (K).Append (Off (K, I));
                           I := I + Step;
                        end loop;
                     end;
                  end if;
               end;
            end loop;
            if (for some L of Lists => L.Is_Empty) then
               return Result;
            end if;
            declare
               Idx : array (0 .. Rank - 1) of Natural := [others => 0];
               K   : Natural;
               P   : Natural;
            begin
               loop
                  P := 0;
                  for D in 0 .. Rank - 1 loop
                     P := P + Lists (D) (Idx (D)) * Stride (D);
                  end loop;
                  Result.Append (P);
                  K := 0;
                  while K < Rank loop
                     Idx (K) := Idx (K) + 1;
                     exit when Idx (K) < Natural (Lists (K).Length);
                     Idx (K) := 0;
                     K := K + 1;
                  end loop;
                  if K = Rank then
                     return Result;
                  end if;
               end loop;
            end;
         end;
      end;
   exception
      when Constraint_Error =>
         raise Bad_Target with "subscript out of range";
   end Targets;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   generic
      type Element is private;
      with function From_Raw (V : Raw_Value) return Element;
   function Scalar (List : Namelist; Name : String; Default : Element) return Element;

   function Scalar (List : Namelist; Name : String; Default : Element) return Element is
      Want   : constant Part_Vectors.Vector := Parse_Name (Name);
      Result : Element := Default;
   begin
      for G of List.Groups loop
         for A of G.Assignments loop
            if A.Parts = Want and then not A.Values.Is_Empty
              and then A.Values.First_Element.Value.Kind /= Null_Value
            then
               Result := From_Raw (A.Values.First_Element);
            end if;
         end loop;
      end loop;
      return Result;
   end Scalar;

   function Scalar_Real is new Scalar (Real, Real_Of);
   function Scalar_Int is new Scalar (Long_Long_Integer, Int_Of);
   function Scalar_Logical is new Scalar (Boolean, Logical_Of);
   function Scalar_Text is new Scalar (Unbounded_String, Text_Of);
   function Scalar_Complex is new Scalar (Complex_Pair, Complex_Of);

   function Get_Real (List : Namelist; Name : String; Default : Real) return Real is
     (Scalar_Real (List, Name, Default));
   function Get_Int (List : Namelist; Name : String; Default : Long_Long_Integer) return Long_Long_Integer is
     (Scalar_Int (List, Name, Default));
   function Get_Logical (List : Namelist; Name : String; Default : Boolean) return Boolean is
     (Scalar_Logical (List, Name, Default));
   function Get_Text (List : Namelist; Name : String; Default : String) return String is
     (To_String (Scalar_Text (List, Name, To_Unbounded_String (Default))));
   function Get_Complex (List : Namelist; Name : String; Default : Complex_Pair) return Complex_Pair is
     (Scalar_Complex (List, Name, Default));

   generic
      type Element is private;
      type Element_Array is array (Positive range <>) of Element;
      with function From_Raw (V : Raw_Value) return Element;
   function Array_Of (List : Namelist; Name : String; Dims : Shape; Default : Element; Lower : Lower_Bounds)
      return Element_Array;

   function Array_Of (List : Namelist; Name : String; Dims : Shape; Default : Element; Lower : Lower_Bounds)
      return Element_Array
   is
      Want  : constant String := Key (Parse_Name (Name));
      Total : Long_Long_Integer := 1;
   begin
      for N of Dims loop
         Total := Total * Long_Long_Integer (N);
         if Total > 2 ** 24 then
            Errors.Fail (Limit, "dims", "the array is too large", 0);
         end if;
      end loop;
      declare
         Result : Element_Array (1 .. Natural (Total)) := [others => Default];
      begin
         for G of List.Groups loop
            for A of G.Assignments loop
               if Key (A.Parts) = Want
                 and then (for all K in A.Parts.First_Index .. A.Parts.Last_Index - 1 =>
                             A.Parts (K).Subs.Is_Empty)
               then
                  declare
                     Pos : Position_Vectors.Vector;
                     P   : Long_Long_Integer := 0;
                  begin
                     begin
                        Pos := Targets (A.Parts.Last_Element.Subs, Dims, Lower);
                     exception
                        when E : Bad_Target =>
                           Errors.Fail (Limit, "name", Ada.Exceptions.Exception_Message (E), A.Offset);
                     end;
                     for V of A.Values loop
                        if P + Long_Long_Integer (V.Repeat) > Long_Long_Integer (Pos.Length) then
                           Errors.Fail (Limit, "value", "too many values for the array", V.Offset);
                        end if;
                        if V.Value.Kind = Null_Value then
                           P := P + Long_Long_Integer (V.Repeat);
                        else
                           declare
                              X : constant Element := From_Raw (V);
                           begin
                              for R in 1 .. V.Repeat loop
                                 Result (Pos (Natural (P)) + 1) := X;
                                 P := P + 1;
                              end loop;
                           end;
                        end if;
                     end loop;
                  end;
               end if;
            end loop;
         end loop;
         return Result;
      end;
   end Array_Of;

   function Array_Real is new Array_Of (Real, Real_Array, Real_Of);
   function Array_Int is new Array_Of (Long_Long_Integer, Int_Array, Int_Of);
   function Array_Logical is new Array_Of (Boolean, Logical_Array, Logical_Of);
   function Array_Text is new Array_Of (Unbounded_String, Text_Array, Text_Of);
   function Array_Complex is new Array_Of (Complex_Pair, Complex_Array, Complex_Of);

   function Get_Real_Array
     (List : Namelist; Name : String; Dims : Shape; Default : Real; Lower : Lower_Bounds := [1 .. 0 => 0])
      return Real_Array is (Array_Real (List, Name, Dims, Default, Lower));
   function Get_Int_Array
     (List : Namelist; Name : String; Dims : Shape; Default : Long_Long_Integer;
      Lower : Lower_Bounds := [1 .. 0 => 0]) return Int_Array is (Array_Int (List, Name, Dims, Default, Lower));
   function Get_Logical_Array
     (List : Namelist; Name : String; Dims : Shape; Default : Boolean; Lower : Lower_Bounds := [1 .. 0 => 0])
      return Logical_Array is (Array_Logical (List, Name, Dims, Default, Lower));
   function Get_Text_Array
     (List : Namelist; Name : String; Dims : Shape; Default : String; Lower : Lower_Bounds := [1 .. 0 => 0])
      return Text_Array is (Array_Text (List, Name, Dims, To_Unbounded_String (Default), Lower));
   function Get_Complex_Array
     (List : Namelist; Name : String; Dims : Shape; Default : Complex_Pair;
      Lower : Lower_Bounds := [1 .. 0 => 0]) return Complex_Array is
     (Array_Complex (List, Name, Dims, Default, Lower));

   -----------------------------------------------------------------------------------------------------------
   --  Writing

   type Item_Kind is (Null_Item, Int_Item, Real_Item, Logical_Item, Text_Item, Complex_Item);

   type Item is record
      Kind  : Item_Kind := Null_Item;
      Int   : Long_Long_Integer := 0;
      Re    : Real := 0.0;
      Im    : Real := 0.0;
      Flag  : Boolean := False;
      Chars : Unbounded_String;
   end record;

   function Same (A, B : Item) return Boolean is
     (A.Kind = B.Kind
      and then (case A.Kind is
                   when Null_Item => True,
                   when Int_Item => A.Int = B.Int,
                   when Real_Item => A.Re = B.Re,
                   when Logical_Item => A.Flag = B.Flag,
                   when Text_Item => A.Chars = B.Chars,
                   when Complex_Item => A.Re = B.Re and then A.Im = B.Im));

   function Real_Records (X : Real) return String is
      Values : constant Ricemath_Fortranio.List.Value_Array (1 .. 1) :=
        [1 => (Kind => Ricemath_Fortranio.List.Real8, Re => X, others => <>)];
      Records : constant Format.Record_Vectors.Vector := Ricemath_Fortranio.List.Write_List (Values, 0);
   begin
      return (if Records.Is_Empty then "" else To_String (Records.First_Element));
   end Real_Records;

   function Real_Text (X : Real) return String is (Trim (Real_Records (X)));

   function Classify (V : Raw) return Item is
   begin
      case V.Kind is
         when Null_Value =>
            return (Kind => Null_Item, others => <>);
         when Text =>
            return (Kind => Text_Item, Chars => V.A, others => <>);
         when Complex =>
            declare
               Ok_A, Ok_B : Boolean;
               X : constant Real := Try_Real (To_String (V.A), Ok_A);
               Y : constant Real := Try_Real (To_String (V.B), Ok_B);
            begin
               if Ok_A and then Ok_B then
                  return (Kind => Complex_Item, Re => X, Im => Y, others => <>);
               end if;
               return (Kind => Text_Item, Chars => "(" & V.A & "," & V.B & ")", others => <>);
            end;
         when Word =>
            declare
               W : constant String := To_String (V.A);
               Ok : Boolean;
               I : constant Long_Long_Integer := Try_Int (W, Ok);
            begin
               if Ok then
                  return (Kind => Int_Item, Int => I, others => <>);
               end if;
               declare
                  Lw : constant String := Lower (W);
                  First : Natural := Lw'First;
                  Last  : Natural := Lw'Last;
               begin
                  while First <= Last and then Lw (First) = '.' loop
                     First := First + 1;
                  end loop;
                  while Last >= First and then Lw (Last) = '.' loop
                     Last := Last - 1;
                  end loop;
                  if Lw (First .. Last) in "t" | "true" then
                     return (Kind => Logical_Item, Flag => True, others => <>);
                  elsif Lw (First .. Last) in "f" | "false" then
                     return (Kind => Logical_Item, Flag => False, others => <>);
                  end if;
               end;
               declare
                  X : constant Real := Try_Real (W, Ok);
               begin
                  if Ok then
                     return (Kind => Real_Item, Re => X, others => <>);
                  end if;
               end;
               return (Kind => Text_Item, Chars => V.A, others => <>);
            end;
      end case;
   end Classify;

   function Quote_Doubled (S : String; Q : Character) return String is
      Result : Unbounded_String;
   begin
      for C of S loop
         Append (Result, C);
         if C = Q then
            Append (Result, C);
         end if;
      end loop;
      return To_String (Result);
   end Quote_Doubled;

   function Gfortran_Item (It : Item; Count : Long_Long_Integer) return String is
      Wide : Natural := 0;
      Body_Text : Unbounded_String;
   begin
      case It.Kind is
         when Null_Item =>
            null;
         when Int_Item =>
            Body_Text := To_Unbounded_String (Img (It.Int));
            Wide := 11;
         when Real_Item =>
            Body_Text := To_Unbounded_String (Real_Text (It.Re));
            Wide := 25;
         when Logical_Item =>
            Body_Text := To_Unbounded_String (if It.Flag then "T" else "F");
         when Text_Item =>
            Body_Text := To_Unbounded_String ('"' & Quote_Doubled (To_String (It.Chars), '"') & '"');
         when Complex_Item =>
            Body_Text := To_Unbounded_String ("(" & Real_Text (It.Re) & "," & Real_Text (It.Im) & ")");
      end case;
      if Count > 1 then
         return " " & Img (Count) & "*" & Pad_Right (To_String (Body_Text), Wide);
      end if;
      if It.Kind = Real_Item then
         declare
            Line : constant String := Real_Records (It.Re);
         begin
            return (if Line'Length >= 1 then Line (Line'First + 1 .. Line'Last) else "");
         end;
      end if;
      return Pad_Right (To_String (Body_Text), Wide);
   end Gfortran_Item;

   function Name_Text (Parts : Part_Vectors.Vector; Upper_Case : Boolean) return String is
      Result : Unbounded_String;

      function Num (Has : Boolean; V : Long_Long_Integer) return String is (if Has then Img (V) else "");
   begin
      for K in Parts.First_Index .. Parts.Last_Index loop
         if K > 0 then
            Append (Result, '%');
         end if;
         Append (Result, Parts (K).Name);
         if not Parts (K).Subs.Is_Empty then
            Append (Result, '(');
            for J in Parts (K).Subs.First_Index .. Parts (K).Subs.Last_Index loop
               declare
                  Item : constant Sub := Parts (K).Subs (J);
               begin
                  if J > 0 then
                     Append (Result, ',');
                  end if;
                  if not Item.Is_Range then
                     Append (Result, Img (Item.Index));
                  elsif not Item.Has_Step then
                     Append (Result, Num (Item.Has_Low, Item.Low) & ":" & Num (Item.Has_High, Item.High));
                  else
                     Append (Result, Num (Item.Has_Low, Item.Low) & ":" & Num (Item.Has_High, Item.High)
                             & ":" & Num (True, Item.Step));
                  end if;
               end;
            end loop;
            Append (Result, ')');
         end if;
      end loop;
      return (if Upper_Case then Upper (To_String (Result)) else To_String (Result));
   end Name_Text;

   function Plain_Value (V : Raw_Value) return String is
      Body_Text : constant String :=
        (case V.Value.Kind is
            when Null_Value => (if V.Repeat = 1 then "1*" else "*"),
            when Word => To_String (V.Value.A),
            when Text => "'" & Quote_Doubled (To_String (V.Value.A), ''') & "'",
            when Complex => "(" & To_String (V.Value.A) & "," & To_String (V.Value.B) & ")");
      Count : constant String := Img (Long_Long_Integer (V.Repeat));
   begin
      if V.Value.Kind = Null_Value then
         return (if V.Repeat = 1 then Body_Text else Count & "*");
      end if;
      return (if V.Repeat = 1 then Body_Text else Count & "*" & Body_Text);
   end Plain_Value;

   function Write (List : Namelist; Style : Form := Plain; Group_Style : Dialect := Standard) return String is
      Gf     : constant Boolean := Style = Gfortran;
      Is_Datcom : constant Boolean := Group_Style = Datcom;
      Result : Unbounded_String;
      LF     : constant Character := ASCII.LF;
   begin
      for G of List.Groups loop
         Append (Result, (if Is_Datcom then " $" else "&"));
         Append (Result, (if Gf or else Is_Datcom then Upper (To_String (G.Name)) else To_String (G.Name)));
         Append (Result, LF);
         for A of G.Assignments loop
            declare
               Name : constant String := Name_Text (A.Parts, Gf or else Is_Datcom);
            begin
               Append (Result, (if Gf or else Is_Datcom then " " & Name & "=" else "  " & Name & " = "));
            end;
            if Gf then
               declare
                  type Run is record
                     It : Item;
                     N  : Long_Long_Integer;
                  end record;
                  package Run_Vectors is new Ada.Containers.Vectors (Natural, Run);
                  Runs : Run_Vectors.Vector;
               begin
                  for V of A.Values loop
                     declare
                        It : constant Item := Classify (V.Value);
                     begin
                        if not Runs.Is_Empty and then Same (Runs.Last_Element.It, It) then
                           Runs.Reference (Runs.Last_Index).N :=
                             Runs.Last_Element.N + Long_Long_Integer (V.Repeat);
                        else
                           Runs.Append (Run'(It => It, N => Long_Long_Integer (V.Repeat)));
                        end if;
                     end;
                  end loop;
                  for R of Runs loop
                     Append (Result, Gfortran_Item (R.It, R.N) & ",");
                  end loop;
               end;
            else
               for K in A.Values.First_Index .. A.Values.Last_Index loop
                  if K > 0 then
                     Append (Result, ", ");
                  end if;
                  Append (Result, Plain_Value (A.Values (K)));
               end loop;
               if Is_Datcom then
                  Append (Result, ',');
               end if;
            end if;
            Append (Result, LF);
         end loop;
         Append (Result, (if Is_Datcom then " $" & LF elsif Gf then " /" & LF else "/" & LF));
      end loop;
      return To_String (Result);
   end Write;

   -----------------------------------------------------------------------------------------------------------
   --  Checking

   function Distance (A, B : String) return Natural is
      Row  : array (0 .. B'Length) of Natural;
      Prev : Natural;
      Cur  : Natural;
   begin
      for J in Row'Range loop
         Row (J) := J;
      end loop;
      for I in A'Range loop
         Prev := Row (0);
         Row (0) := I - A'First + 1;
         for J in B'Range loop
            declare
               K : constant Natural := J - B'First;
            begin
               Cur := Row (K + 1);
               Row (K + 1) :=
                 Natural'Min (Natural'Min (Prev + (if A (I) /= B (J) then 1 else 0), Row (K) + 1), Cur + 1);
               Prev := Cur;
            end;
         end loop;
      end loop;
      return Row (B'Length);
   end Distance;

   function Type_Name (T : Value_Type) return String is
     (case T is
         when Real_Type => "Real",
         when Int_Type => "Int",
         when Logical_Type => "Logical",
         when Text_Type => "Text",
         when Complex_Type => "Complex");

   procedure Touch (B : Boolean) is null;
   procedure Touch (T : Unbounded_String) is null;
   procedure Touch (C : Complex_Pair) is null;

   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   function Check (List : Namelist; Spec : Schema) return Finding_Vectors.Vector is
      Result : Finding_Vectors.Vector;

      procedure Add (Kind : Finding_Kind; Offset : Natural; Line, Column : Positive; Message : String) is
      begin
         Result.Append (Finding'(Kind => Kind, Line => Line, Column => Column, Offset => Offset,
                         Message => To_Unbounded_String (Message), others => <>));
      end Add;
   begin
      for G of List.Groups loop
         for A of G.Assignments loop
            declare
               K     : constant String := Key (A.Parts);
               Found : Boolean := False;
               E     : Entry_Spec;
            begin
               for Candidate of Spec.Entries loop
                  if To_String (Candidate.Name) = K then
                     Found := True;
                     E := Candidate;
                     exit;
                  end if;
               end loop;
               if not Found then
                  declare
                     Near : Unbounded_String;
                     Best : Natural := Natural'Last;
                  begin
                     for Candidate of Spec.Entries loop
                        if Distance (To_String (Candidate.Name), K) < Best then
                           Best := Distance (To_String (Candidate.Name), K);
                           Near := Candidate.Name;
                        end if;
                     end loop;
                     Result.Append
                       (Finding'(Kind => Unknown_Name, Line => A.Line, Column => A.Column, Offset => A.Offset,
                         Message => To_Unbounded_String
                           ("unknown name `" & K & "`"
                            & (if Spec.Entries.Is_Empty then "" else "; nearest known name is `"
                               & To_String (Near) & "`")),
                         Nearest => Near, Has_Nearest => not Spec.Entries.Is_Empty));
                  end;
               else
                  declare
                     Room : Natural := 0;
                     Used : Long_Long_Integer := 0;
                     Ok   : Boolean := True;
                  begin
                     begin
                        Room := Natural
                          (Targets (A.Parts.Last_Element.Subs, E.Dims (1 .. E.Rank), [1 .. 0 => 0]).Length);
                     exception
                        when X : Bad_Target =>
                           Add (Too_Many_Values, A.Offset, A.Line, A.Column,
                                "`" & K & "`: " & Ada.Exceptions.Exception_Message (X));
                           Ok := False;
                     end;
                     if Ok then
                        for V of A.Values loop
                           Used := Used + Long_Long_Integer (V.Repeat);
                           if Used > Long_Long_Integer (Room) then
                              Add (Too_Many_Values, V.Offset, V.Line, V.Column,
                                   "too many values for `" & K & "`: it holds " & Img (Long_Long_Integer (Room)));
                              exit;
                           end if;
                           if V.Value.Kind /= Null_Value then
                              declare
                                 Good   : Boolean := True;
                                 Number_Known : Boolean := False;
                                 X      : Real := 0.0;
                              begin
                                 begin
                                    case E.Kind is
                                       when Real_Type =>
                                          X := Real_Of (V);
                                          Number_Known := True;
                                       when Int_Type =>
                                          X := Real (Int_Of (V));
                                          Number_Known := True;
                                       when Logical_Type =>
                                          Touch (Logical_Of (V));
                                       when Text_Type =>
                                          Touch (Text_Of (V));
                                       when Complex_Type =>
                                          Touch (Complex_Of (V));
                                    end case;
                                 exception
                                    when Fortranio_Error =>
                                       Good := False;
                                 end;
                                 if not Good then
                                    Add (Wrong_Type, V.Offset, V.Line, V.Column,
                                         "wrong type for `" & K & "`: " & Type_Name (E.Kind) & " needed");
                                 elsif Number_Known
                                   and then ((E.Has_Min and then X < E.Min) or else (E.Has_Max and then X > E.Max))
                                 then
                                    Add (Out_Of_Range, V.Offset, V.Line, V.Column,
                                         "`" & K & "` = " & Real'Image (X) & " is outside of the limits "
                                         & To_String (E.Unit));
                                 end if;
                              end;
                           end if;
                        end loop;
                     end if;
                  end;
               end if;
            end;
         end loop;
      end loop;
      --  stable sort by offset (the findings are nearly in order already)
      for I in Result.First_Index + 1 .. Result.Last_Index loop
         declare
            Moving : constant Finding := Result (I);
            J      : Integer := I - 1;
         begin
            while J >= Result.First_Index and then Result (J).Offset > Moving.Offset loop
               Result (J + 1) := Result (J);
               J := J - 1;
            end loop;
            Result (J + 1) := Moving;
         end;
      end loop;
      return Result;
   end Check;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

end Ricemath_Fortranio.Namelist;
