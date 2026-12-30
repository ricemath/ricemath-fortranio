with Ada.Characters.Handling;
with Ada.Streams.Stream_IO;
with Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Ricemath_Fortranio.Errors;
with Ricemath_Fortranio.Tables;

package body Ricemath_Fortranio.Unformatted is

   use Interfaces;

   subtype U64 is Unsigned_64;
   subtype I64 is Long_Long_Integer;

   function To_I64 is new Ada.Unchecked_Conversion (U64, I64);
   function To_U64 is new Ada.Unchecked_Conversion (I64, U64);
   function Real_To_Bits is new Ada.Unchecked_Conversion (Long_Float, U64);
   function Bits_To_Real is new Ada.Unchecked_Conversion (U64, Long_Float);
   function Single_To_Bits is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function Bits_To_Single is new Ada.Unchecked_Conversion (Unsigned_32, Float);

   --  A position or number that does not fit in Natural is cut to Natural'Last.
   function Clamp (Value : U64) return Natural is
     (if Value > U64 (Natural'Last) then Natural'Last else Natural (Value));

   procedure Fail
     (Kind : Tables.Unformatted_Error_Kind; Argument, Reason : String; Position : U64; Record_No : Natural := 0)
   with No_Return;

   procedure Fail
     (Kind : Tables.Unformatted_Error_Kind; Argument, Reason : String; Position : U64; Record_No : Natural := 0)
   is
   begin
      Errors.Fail_Unformatted (Kind, Argument, Reason, Position, Record_No);
   end Fail;

   --  Number of bytes in the vector.
   function Size_Of (Data : Byte_Vector) return Natural is (Natural (Data.Length));

   ---------------------------------------------------------------------------------------------------------------
   --  Bytes and markers

   --  N bytes from At_Pos as an unsigned number; bytes after the end of Data are 0.
   function Decode (Data : Byte_Vector; At_Pos, N : Natural; Order : Endian) return U64 is
      Value : U64 := 0;
   begin
      for I in 0 .. N - 1 loop
         declare
            Index : constant Natural := At_Pos + (if Order = Little then N - 1 - I else I);
            Byte  : constant U64 := (if Index <= Data.Last_Index then U64 (Data.Element (Index)) else 0);
         begin
            Value := Value * 256 + Byte;
         end;
      end loop;
      return Value;
   end Decode;

   procedure Encode (Target : in out Byte_Vector; Value : U64; N : Natural; Order : Endian) is
   begin
      for I in 0 .. N - 1 loop
         declare
            Shift : constant Natural := 8 * (if Order = Little then I else N - 1 - I);
         begin
            Target.Append (Unsigned_8 (Shift_Right (Value, Shift) and 16#FF#));
         end;
      end loop;
   end Encode;

   --  The unsigned value taken as a signed number of N bytes.
   function Signed (Value : U64; N : Positive) return I64 is
   begin
      if N < 8 and then (Value and Shift_Left (1, 8 * N - 1)) /= 0 then
         return To_I64 (Value or not (Shift_Left (1, 8 * N) - 1));
      end if;
      return To_I64 (Value);
   end Signed;

   function Magnitude (Value : I64) return U64 is
     (if Value >= 0 then U64 (Value) else 0 - To_U64 (Value));

   function Read_Marker (Data : Byte_Vector; At_Pos : Natural; Item : Layout) return I64 is
      N : constant Positive := Marker_Bytes (Item.Marker);
   begin
      return Signed (Decode (Data, At_Pos, N, Item.Byte_Order), N);
   end Read_Marker;

   procedure Push_Marker (Target : in out Byte_Vector; Item : Layout; Value : I64) is
      N : constant Positive := Marker_Bytes (Item.Marker);
      V : constant I64 := (if N = 4 and then Value > I64 (Integer_32'Last) then I64 (Integer_32'Last) else Value);
   begin
      Encode (Target, To_U64 (V), N, Item.Byte_Order);
   end Push_Marker;

   function Image (Item : Layout) return String is
     ((if Item.Marker = Four then "4" else "8") & "-byte "
      & (if Item.Byte_Order = Little then "little-endian" else "big-endian") & " markers");

   ---------------------------------------------------------------------------------------------------------------
   --  Sequential files

   --  Marker length checks of the Rust crate: Len is the unsigned marker, Pos the byte position of the marker.
   procedure Check_Len (Len, Pos : U64; M : Positive; File_Len : U64; Record_No : Natural) is
   begin
      if Len > File_Len then
         Fail (Tables.MarkerTooLarge, "data", "the marker is larger than the file", Pos, Record_No);
      end if;
      if Pos + U64 (M) * 2 + Len > File_Len then
         Fail (Tables.Truncated, "data", "the file ends inside the record", File_Len, Record_No);
      end if;
   end Check_Len;

   function After_Ok (M2 : I64; Len : U64; In_Record : Boolean) return Boolean is
      Want : constant I64 := I64 (Len);
   begin
      return M2 = (if In_Record then -Want else Want);
   end After_Ok;

   function New_Records (Data : Byte_Vector; Item : Layout) return Records is
     ((Data => Data, Item => Item, others => <>));

   function Position (Source : Records) return Natural is (Source.Pos);

   function Open_File_Records (Name : String; Item : Layout) return Records is
      File   : Ada.Streams.Stream_IO.File_Type;
      Data   : Byte_Vector;
   begin
      Ada.Streams.Stream_IO.Open (File, Ada.Streams.Stream_IO.In_File, Name);
      declare
         Count  : constant Natural := Natural (Ada.Streams.Stream_IO.Size (File));
         Buffer : Ada.Streams.Stream_Element_Array (1 .. Ada.Streams.Stream_Element_Offset (Count));
         Last   : Ada.Streams.Stream_Element_Offset;
      begin
         Ada.Streams.Stream_IO.Read (File, Buffer, Last);
         for I in Buffer'First .. Last loop
            Data.Append (Unsigned_8 (Buffer (I)));
         end loop;
      end;
      Ada.Streams.Stream_IO.Close (File);
      return New_Records (Data, Item);
   exception
      when Ada.Streams.Stream_IO.Name_Error | Ada.Streams.Stream_IO.Use_Error | Ada.Streams.Stream_IO.Device_Error
         | Ada.Streams.Stream_IO.End_Error =>
         if Ada.Streams.Stream_IO.Is_Open (File) then
            Ada.Streams.Stream_IO.Close (File);
         end if;
         Fail (Tables.Io, "file", "the file cannot be read", 0);
   end Open_File_Records;

   procedure Read_Subrecord
     (Source : in out Records; In_Record : Boolean; Joined : in out Byte_Vector; More : out Boolean)
   is
      M        : constant Positive := Marker_Bytes (Source.Item.Marker);
      Pos      : constant Natural := Source.Pos;
      File_Len : constant U64 := U64 (Size_Of (Source.Data));
   begin
      if Size_Of (Source.Data) - Pos < M then
         Fail (Tables.Truncated, "data", "the file ends inside a marker", File_Len, Source.Record_No);
      end if;
      declare
         M1    : constant I64 := Read_Marker (Source.Data, Pos, Source.Item);
         Len64 : constant U64 := Magnitude (M1);
      begin
         Check_Len (Len64, U64 (Pos), M, File_Len, Source.Record_No);
         declare
            Len   : constant Natural := Natural (Len64);
            After : constant Natural := Pos + M + Len;
         begin
            if not After_Ok (Read_Marker (Source.Data, After, Source.Item), Len64, In_Record) then
               Fail (Tables.MarkerMismatch, "data", "the marker after the data differs from the marker before it",
                     U64 (After), Source.Record_No);
            end if;
            for I in Pos + M .. Pos + M + Len - 1 loop
               Joined.Append (Source.Data (I));
            end loop;
            Source.Pos := After + M;
            More := M1 < 0;
         end;
      end;
   end Read_Subrecord;

   procedure Next_Record (Source : in out Records; Item : out Byte_Vector) is
      More : Boolean;
   begin
      Read_Subrecord (Source, False, Item, More);
      while More loop
         if Source.Pos >= Size_Of (Source.Data) then
            Fail (Tables.Truncated, "data", "the file ends before the last subrecord of the record",
                  U64 (Size_Of (Source.Data)), Source.Record_No);
         end if;
         Read_Subrecord (Source, True, Item, More);
      end loop;
   end Next_Record;

   procedure Next (Source : in out Records; Item : out Byte_Vector; Found : out Boolean) is
   begin
      Item.Clear;
      Found := False;
      if Source.Failed or else Source.Pos >= Size_Of (Source.Data) then
         return;
      end if;
      Source.Record_No := Source.Record_No + 1;
      begin
         Next_Record (Source, Item);
      exception
         when others =>
            Source.Failed := True;
            Item.Clear;
            raise;
      end;
      Found := True;
   end Next;

   function New_Writer (Item : Layout) return Record_Writer is ((Item => Item, others => <>));

   function With_Max_Subrecord (Writer : Record_Writer; Size : Natural) return Record_Writer is
      Top    : constant Natural := (if Writer.Item.Marker = Four then Natural (Integer_32'Last) else Natural'Last);
      Result : Record_Writer := Writer;
   begin
      Result.Max := Natural'Max (1, Natural'Min (Size, Top));
      return Result;
   end With_Max_Subrecord;

   procedure Write_Record (Writer : in out Record_Writer; Data : Byte_Vector) is
      Total : constant Natural := Size_Of (Data);
      Count : constant Natural := (Total + Writer.Max - 1) / Writer.Max;
      Start : Natural := 0;
   begin
      if Total = 0 then
         Push_Marker (Writer.Output, Writer.Item, 0);
         Push_Marker (Writer.Output, Writer.Item, 0);
         return;
      end if;
      for I in 0 .. Count - 1 loop
         declare
            Len    : constant Natural := Natural'Min (Writer.Max, Total - Start);
            Before : constant I64 := (if I + 1 < Count then -I64 (Len) else I64 (Len));
            After  : constant I64 := (if I = 0 then I64 (Len) else -I64 (Len));
         begin
            Push_Marker (Writer.Output, Writer.Item, Before);
            for K in Start .. Start + Len - 1 loop
               Writer.Output.Append (Data (K));
            end loop;
            Push_Marker (Writer.Output, Writer.Item, After);
            Start := Start + Len;
         end;
      end loop;
   end Write_Record;

   function As_Bytes (Writer : Record_Writer) return Byte_Vector is (Writer.Output);

   procedure Flush_To (Writer : in out Record_Writer; Target : in out Byte_Vector) is
   begin
      Target.Append_Vector (Writer.Output);
      Writer.Output.Clear;
   end Flush_To;

   --  True when the first bytes (of a file of File_Length bytes) fit the layout.
   function Fits (First : Byte_Vector; File_Length : U64; Item : Layout) return Boolean is
      M         : constant Positive := Marker_Bytes (Item.Marker);
      Size      : constant Natural := Size_Of (First);
      Pos       : Natural := 0;
      In_Record : Boolean := False;
      Checked   : Natural := 0;
   begin
      loop
         if Pos = Size then
            if U64 (Pos) >= File_Length and then In_Record then
               return False;
            end if;
            exit;
         end if;
         if Size - Pos < M then
            if U64 (Size) >= File_Length then
               return False;
            end if;
            exit;
         end if;
         declare
            M1  : constant I64 := Read_Marker (First, Pos, Item);
            Len : constant U64 := Magnitude (M1);
         begin
            if Len > File_Length or else U64 (Pos) + U64 (M) * 2 + Len > File_Length then
               return False;
            end if;
            Checked := Checked + 1;
            if U64 (Pos) + U64 (M) * 2 + Len > U64 (Size) then
               exit;   --  the second marker is not in the bytes given
            end if;
            declare
               After : constant Natural := Pos + M + Natural (Len);
            begin
               if not After_Ok (Read_Marker (First, After, Item), Len, In_Record) then
                  return False;
               end if;
               In_Record := M1 < 0;
               Pos := After + M;
            end;
         end;
      end loop;
      return Checked > 0;
   end Fits;

   function Detect_Layout (First : Byte_Vector; File_Length : U64) return Detection is
      Found : Layout_Array (1 .. 4);
      Count : Natural := 0;
   begin
      for Item of All_Layouts loop
         if Fits (First, File_Length, Item) then
            Count := Count + 1;
            Found (Count) := Item;
         end if;
      end loop;
      return (Count => Count, Layouts => Found (1 .. Count));
   end Detect_Layout;

   ---------------------------------------------------------------------------------------------------------------
   --  Direct files

   function Record_Bytes (File : Direct_File) return U64 is (U64 (File.Record_Length) * U64 (File.Unit_Bytes));

   function Offset (File : Direct_File; N : U64) return U64 is
      Size : constant U64 := Record_Bytes (File);
   begin
      if N = 0 or else (Size /= 0 and then N - 1 > U64'Last / Size) then
         Fail (Tables.BadRecordNumber, "n", "the record number is 0 or too large", 0, Clamp (N));
      end if;
      return (N - 1) * Size;
   end Offset;

   function Record_At (File : Direct_File; Data : Byte_Vector; N : U64) return Byte_Vector is
      Start  : constant U64 := Offset (File, N);
      Size   : constant U64 := Record_Bytes (File);
      Result : Byte_Vector;
   begin
      if Start + Size > U64 (Size_Of (Data)) then
         Fail (Tables.Truncated, "data", "the file ends before the end of the record", U64 (Size_Of (Data)),
               Clamp (N));
      end if;
      for I in Natural (Start) .. Natural (Start + Size) - 1 loop
         Result.Append (Data (I));
      end loop;
      return Result;
   end Record_At;

   function Record_Count (File : Direct_File; File_Length : U64) return U64 is
     (if Record_Bytes (File) > 0 then File_Length / Record_Bytes (File) else 0);

   procedure Write_Record (File : Direct_File; Target : in out Byte_Vector; N : U64; Data : Byte_Vector) is
      Start : constant U64 := Offset (File, N);
      Size  : constant U64 := Record_Bytes (File);
   begin
      if U64 (Size_Of (Data)) > Size then
         Fail (Tables.Limit, "data", "the data is longer than the record", 0, Clamp (N));
      end if;
      if Start + Size > U64 (Natural'Last) then
         Fail (Tables.Limit, "n", "the offset does not fit in memory", Start, Clamp (N));
      end if;
      declare
         First : constant Natural := Natural (Start);
         Last  : constant Natural := First + Natural (Size);   --  one after the record
      begin
         while Size_Of (Target) < Last loop
            Target.Append (0);
         end loop;
         for I in 0 .. Size_Of (Data) - 1 loop
            Target.Replace_Element (First + I, Data (I));
         end loop;
         for I in First + Size_Of (Data) .. Last - 1 loop
            Target.Replace_Element (I, 0);
         end loop;
      end;
   end Write_Record;

   function Read_From (File : Direct_File; Name : String; N : U64) return Byte_Vector is
      use Ada.Streams;
      Start  : constant U64 := Offset (File, N);
      Size   : constant Natural := Clamp (Record_Bytes (File));
      Handle : Stream_IO.File_Type;
      Result : Byte_Vector;
   begin
      Stream_IO.Open (Handle, Stream_IO.In_File, Name);
      if Start + U64 (Size) > U64 (Stream_IO.Size (Handle)) then
         declare
            Length : constant U64 := U64 (Stream_IO.Size (Handle));
         begin
            Stream_IO.Close (Handle);
            Fail (Tables.Truncated, "file", "the file ends before the end of the record", Length, Clamp (N));
         end;
      end if;
      Stream_IO.Set_Index (Handle, Stream_IO.Positive_Count (Start + 1));
      declare
         Buffer : Stream_Element_Array (1 .. Stream_Element_Offset (Size));
         Last   : Stream_Element_Offset;
      begin
         Stream_IO.Read (Handle, Buffer, Last);
         for I in Buffer'First .. Last loop
            Result.Append (Unsigned_8 (Buffer (I)));
         end loop;
      end;
      Stream_IO.Close (Handle);
      return Result;
   exception
      when Stream_IO.Name_Error | Stream_IO.Use_Error | Stream_IO.Device_Error | Stream_IO.End_Error =>
         if Stream_IO.Is_Open (Handle) then
            Stream_IO.Close (Handle);
         end if;
         Fail (Tables.Io, "file", "the reader failed", Start, Clamp (N));
   end Read_From;

   ---------------------------------------------------------------------------------------------------------------
   --  Items of one record

   function New_Reader (Data : Byte_Vector; Order : Endian) return Record_Reader is
     ((Data => Data, Order => Order, others => <>));

   function For_Record (Source : Record_Reader; Number : Natural) return Record_Reader is
      Result : Record_Reader := Source;
   begin
      Result.Record_No := Number;
      return Result;
   end For_Record;

   function Reader_Position (Source : Record_Reader) return Natural is (Source.Pos);
   function Remaining (Source : Record_Reader) return Natural is (Size_Of (Source.Data) - Source.Pos);

   procedure End_Error (Source : Record_Reader) is
   begin
      Fail (Tables.EndOfRecord, "data", "the record has no more bytes", U64 (Source.Pos), Source.Record_No);
   end End_Error;

   procedure Seek (Source : in out Record_Reader; Position : Natural) is
   begin
      if Position > Size_Of (Source.Data) then
         End_Error (Source);
      end if;
      Source.Pos := Position;
   end Seek;

   function Get_Bytes (Source : in out Record_Reader; Count : Natural) return Byte_Vector is
      Result : Byte_Vector;
   begin
      if Count > Remaining (Source) then
         End_Error (Source);
      end if;
      for I in Source.Pos .. Source.Pos + Count - 1 loop
         Result.Append (Source.Data (I));
      end loop;
      Source.Pos := Source.Pos + Count;
      return Result;
   end Get_Bytes;

   --  Takes N bytes of the record as an unsigned number.
   function Take (Source : in out Record_Reader; N : Positive) return U64 is
   begin
      if N > Remaining (Source) then
         End_Error (Source);
      end if;
      return Value : constant U64 := Decode (Source.Data, Source.Pos, N, Source.Order) do
         Source.Pos := Source.Pos + N;
      end return;
   end Take;

   procedure Check_Size (Source : Record_Reader; Size : Positive; Real_Item : Boolean) is
   begin
      if (if Real_Item then Size /= 4 and then Size /= 8 else Size not in 1 | 2 | 4 | 8) then
         Fail (Tables.BadValue, "size", "the size is not a size of the kind", U64 (Source.Pos), Source.Record_No);
      end if;
   end Check_Size;

   function Get_Int (Source : in out Record_Reader; Size : Positive) return I64 is
   begin
      Check_Size (Source, Size, False);
      return Signed (Take (Source, Size), Size);
   end Get_Int;

   function Get_Real (Source : in out Record_Reader; Size : Positive) return Real is
   begin
      Check_Size (Source, Size, True);
      if Size = 4 then
         return Real (Bits_To_Single (Unsigned_32 (Take (Source, 4))));
      end if;
      return Bits_To_Real (Take (Source, 8));
   end Get_Real;

   function Get_Int_Array (Source : in out Record_Reader; Count : Natural; Size : Positive) return Int_Array is
   begin
      Check_Size (Source, Size, False);
      if Size * Count > Remaining (Source) then
         End_Error (Source);
      end if;
      return Result : Int_Array (1 .. Count) do
         for I in Result'Range loop
            Result (I) := Get_Int (Source, Size);
         end loop;
      end return;
   end Get_Int_Array;

   function Get_Real_Array (Source : in out Record_Reader; Count : Natural; Size : Positive) return Real_Array is
   begin
      Check_Size (Source, Size, True);
      if Size * Count > Remaining (Source) then
         End_Error (Source);
      end if;
      return Result : Real_Array (1 .. Count) do
         for I in Result'Range loop
            Result (I) := Get_Real (Source, Size);
         end loop;
      end return;
   end Get_Real_Array;

   procedure Get_Complex (Source : in out Record_Reader; Size : Positive; Re, Im : out Real) is
   begin
      Re := Get_Real (Source, Size);
      Im := Get_Real (Source, Size);
   end Get_Complex;

   function Get_Logical (Source : in out Record_Reader; Kind : Positive) return Boolean is
   begin
      if Kind not in 1 | 2 | 4 | 8 then
         Fail (Tables.BadValue, "kind", "a logical has 1, 2, 4 or 8 bytes", U64 (Source.Pos), Source.Record_No);
      end if;
      return Take (Source, Kind) /= 0;
   end Get_Logical;

   --  True when the bytes are well-formed UTF-8.
   function Is_Utf8 (Data : Byte_Vector) return Boolean is
      I : Natural := 0;
   begin
      while I < Size_Of (Data) loop
         declare
            B     : constant Unsigned_8 := Data (I);
            Extra : constant Natural :=
              (if B < 16#80# then 0 elsif B in 16#C2# .. 16#DF# then 1 elsif B in 16#E0# .. 16#EF# then 2
               elsif B in 16#F0# .. 16#F4# then 3 else 99);
         begin
            if Extra = 99 or else I + Extra >= Size_Of (Data) + (if Extra = 0 then 1 else 0) then
               return False;
            end if;
            for K in 1 .. Extra loop
               if (Data (I + K) and 16#C0#) /= 16#80# then
                  return False;
               end if;
            end loop;
            if (B = 16#E0# and then Data (I + 1) < 16#A0#) or else (B = 16#ED# and then Data (I + 1) >= 16#A0#)
              or else (B = 16#F0# and then Data (I + 1) < 16#90#) or else (B = 16#F4# and then Data (I + 1) >= 16#90#)
            then
               return False;
            end if;
            I := I + Extra + 1;
         end;
      end loop;
      return True;
   end Is_Utf8;

   function Get_Text (Source : in out Record_Reader; Count : Natural) return String is
      At_Pos : constant Natural := Source.Pos;
      Data   : constant Byte_Vector := Get_Bytes (Source, Count);
      Result : String (1 .. Count);
   begin
      if not Is_Utf8 (Data) then
         Fail (Tables.BadValue, "text", "the text is not UTF-8", U64 (At_Pos), Source.Record_No);
      end if;
      for I in Result'Range loop
         Result (I) := Character'Val (Data (I - 1));
      end loop;
      return Result;
   end Get_Text;

   procedure Finish (Source : Record_Reader) is
   begin
      if Remaining (Source) /= 0 then
         Fail (Tables.BytesLeft, "data", "bytes are left in the record", U64 (Source.Pos), Source.Record_No);
      end if;
   end Finish;

   function Is_Blank (C : Character) return Boolean is (C in ' ' | ASCII.HT | ASCII.LF | ASCII.CR);

   function Parse_Layout (Text : String) return Spec_Vectors.Vector is
      Result : Spec_Vectors.Vector;
      Start  : Natural := Text'First;

      --  One item of the layout between Text (First) and Text (Last).
      pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
      procedure Item (First, Last : Integer) is
         Low  : Integer := First;
         High : Integer := Last;
         At_Pos : U64;
         Repeat : U64 := 1;

         procedure Bad (Why : String) is
         begin
            Fail (Tables.BadLayout, "text", Why, At_Pos);
         end Bad;

         --  The unsigned number of Text (A .. B), or False when it is not a number.
         function Number (A, B : Integer; Value : out U64) return Boolean is
         begin
            Value := 0;
            if A > B or else B - A > 18 then
               return False;
            end if;
            for I in A .. B loop
               if Text (I) not in '0' .. '9' then
                  return False;
               end if;
               Value := Value * 10 + U64 (Character'Pos (Text (I)) - 48);
            end loop;
            return True;
         end Number;

         Size  : U64;
         Field : Field_Kind := Int_Field;
         Star  : Integer := 0;
      begin
         while Low <= High and then Is_Blank (Text (Low)) loop
            Low := Low + 1;
         end loop;
         while High >= Low and then Is_Blank (Text (High)) loop
            High := High - 1;
         end loop;
         At_Pos := U64 (Low - Text'First);
         if Natural (Result.Length) >= Max_Layout_Items then
            Fail (Tables.Limit, "text", "too many items in the layout", At_Pos);
         end if;
         for I in Low .. High loop
            if Text (I) = '*' then
               Star := I;
               exit;
            end if;
         end loop;
         if Star /= 0 then
            declare
               A : Integer := Low;
               B : Integer := Star - 1;
            begin
               while A <= B and then Is_Blank (Text (A)) loop A := A + 1; end loop;
               while B >= A and then Is_Blank (Text (B)) loop B := B - 1; end loop;
               if not Number (A, B, Repeat) then
                  Bad ("the repeat count is not a number");
               end if;
            end;
            if Repeat = 0 then
               Bad ("the repeat count is 0");
            end if;
            if Repeat > Max_Repeat then
               Fail (Tables.Limit, "text", "the repeat count is too large", At_Pos);
            end if;
            Low := Star + 1;
            while Low <= High and then Is_Blank (Text (Low)) loop Low := Low + 1; end loop;
         end if;
         if Low > High or else not Number (Low + 1, High, Size) then
            Bad ("the item needs a letter and a size, for example i4");
         end if;
         case Ada.Characters.Handling.To_Lower (Text (Low)) is
            when 'i' => Field := Int_Field;
            when 'r' => Field := Real_Field;
            when 'c' => Field := Complex_Field;
            when 'l' => Field := Logical_Field;
            when 'a' => Field := Text_Field;
            when others => Bad ("unknown item or size");
         end case;
         if (case Field is
               when Int_Field | Logical_Field => Size not in 1 | 2 | 4 | 8,
               when Real_Field | Complex_Field => Size not in 4 | 8,
               when Text_Field => Size = 0 or else Size > U64 (Natural'Last))
         then
            Bad ("unknown item or size");
         end if;
         Result.Append (Field_Spec'(Repeat => Natural (Repeat), Field => Field, Size => Natural (Size)));
      end Item;
      pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");
   begin
      for I in Text'Range loop
         if Text (I) = ',' then
            Item (Start, I - 1);
            Start := I + 1;
         end if;
      end loop;
      Item (Start, Text'Last);
      return Result;
   end Parse_Layout;

   function Read_Fields
     (Source : in out Record_Reader; Specs : Spec_Vectors.Vector; Max_Values : Natural) return Value_Vectors.Vector
   is
      Result : Value_Vectors.Vector;
   begin
      for Spec of Specs loop
         for K in 1 .. Spec.Repeat loop
            if Natural (Result.Length) >= Max_Values then
               return Result;
            end if;
            declare
               Item : List.Value;
            begin
               case Spec.Field is
                  when Int_Field =>
                     Item := (Kind => List.Int8, Int => Get_Int (Source, Spec.Size), others => <>);
                  when Real_Field =>
                     Item := (Kind => (if Spec.Size = 4 then List.Real4 else List.Real8),
                              Re => Get_Real (Source, Spec.Size), others => <>);
                  when Complex_Field =>
                     Item.Kind := (if Spec.Size = 4 then List.Complex4 else List.Complex8);
                     Get_Complex (Source, Spec.Size, Item.Re, Item.Im);
                  when Logical_Field =>
                     Item := (Kind => List.Logical, Flag => Get_Logical (Source, Spec.Size), others => <>);
                  when Text_Field =>
                     declare
                        Data : constant Byte_Vector := Get_Bytes (Source, Spec.Size);
                        Text : String (1 .. Spec.Size);
                     begin
                        for I in Text'Range loop
                           Text (I) := Character'Val (Data (I - 1));
                        end loop;
                        Item.Kind := List.Text;
                        Item.Chars := Ada.Strings.Unbounded.To_Unbounded_String (Text);
                     end;
               end case;
               Result.Append (Item);
            end;
         end loop;
      end loop;
      return Result;
   end Read_Fields;

   ---------------------------------------------------------------------------------------------------------------
   --  Encoder

   function New_Encoder (Order : Endian) return Record_Encoder is ((Order => Order, others => <>));

   procedure Put_Int (Target : in out Record_Encoder; Value : I64; Size : Positive) is
   begin
      Encode (Target.Output, To_U64 (Value), Size, Target.Order);
   end Put_Int;

   procedure Put_Real (Target : in out Record_Encoder; Value : Real; Size : Positive) is
   begin
      if Size = 4 then
         Encode (Target.Output, U64 (Single_To_Bits (Float (Value))), 4, Target.Order);
      else
         Encode (Target.Output, Real_To_Bits (Value), 8, Target.Order);
      end if;
   end Put_Real;

   procedure Put_Real_Array (Target : in out Record_Encoder; Values : Real_Array; Size : Positive) is
   begin
      for V of Values loop
         Put_Real (Target, V, Size);
      end loop;
   end Put_Real_Array;

   procedure Put_Int_Array (Target : in out Record_Encoder; Values : Int_Array; Size : Positive) is
   begin
      for V of Values loop
         Put_Int (Target, V, Size);
      end loop;
   end Put_Int_Array;

   procedure Put_Complex (Target : in out Record_Encoder; Re, Im : Real; Size : Positive) is
   begin
      Put_Real (Target, Re, Size);
      Put_Real (Target, Im, Size);
   end Put_Complex;

   procedure Put_Logical (Target : in out Record_Encoder; Kind : Positive; Value : Boolean) is
      Start : constant Natural := Size_Of (Target.Output);
   begin
      if Kind not in 1 | 2 | 4 | 8 then
         Fail (Tables.BadValue, "kind", "a logical has 1, 2, 4 or 8 bytes", U64 (Start));
      end if;
      for I in 1 .. Kind loop
         Target.Output.Append (0);
      end loop;
      if Value then
         Target.Output.Replace_Element ((if Target.Order = Little then Start else Start + Kind - 1), 1);
      end if;
   end Put_Logical;

   procedure Put_Text (Target : in out Record_Encoder; Text : String; Width : Natural) is
   begin
      for I in 1 .. Width loop
         Target.Output.Append
           (Unsigned_8'(if I <= Text'Length then Unsigned_8 (Character'Pos (Text (Text'First + I - 1))) else 32));
      end loop;
   end Put_Text;

   function Encoded_Bytes (Target : Record_Encoder) return Byte_Vector is (Target.Output);

end Ricemath_Fortranio.Unformatted;
