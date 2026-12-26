with Ada.Containers.Vectors;
with Interfaces;
with Ricemath_Fortranio.List;

package Ricemath_Fortranio.Unformatted is

   --  Unformatted sequential, direct and stream records, as the Rust module `unformatted` (rules in
   --  spec/unformatted.md). Bytes are in a Byte_Vector, indexed from 0.

   use type Interfaces.Unsigned_8;
   package Byte_Vectors is new Ada.Containers.Vectors (Natural, Interfaces.Unsigned_8);
   subtype Byte_Vector is Byte_Vectors.Vector;
   use type Byte_Vectors.Vector;

   type Endian is (Little, Big);
   type Marker_Size is (Four, Eight);

   type Layout is record
      Marker     : Marker_Size := Four;
      Byte_Order : Endian := Little;
   end record;

   type Layout_Array is array (Positive range <>) of Layout;

   All_Layouts : constant Layout_Array (1 .. 4) :=
     [(Four, Little), (Four, Big), (Eight, Little), (Eight, Big)];

   Default_Max_Subrecord : constant := 2_147_483_639;
   Max_Layout_Items      : constant := 4096;
   Max_Repeat            : constant := 1_000_000;

   function New_Layout (Marker : Marker_Size; Byte_Order : Endian) return Layout is ((Marker, Byte_Order));

   function Marker_Bytes (Size : Marker_Size) return Positive is (if Size = Four then 4 else 8);

   function Image (Item : Layout) return String;
   --  "4-byte little-endian markers" and the like.

   ---------------------------------------------------------------------------------------------------------------
   --  Sequential files

   type Records is private;

   function New_Records (Data : Byte_Vector; Item : Layout) return Records;
   function Open_File_Records (Name : String; Item : Layout) return Records;
   --  The records of the file Name (an unreadable file raises Fortranio_Error, kind IO).
   function Position (Source : Records) return Natural;

   procedure Next (Source : in out Records; Item : out Byte_Vector; Found : out Boolean);
   --  The next record with its subrecords joined. Found is False at the end of the data. After an error
   --  (Fortranio_Error) Found is False for each later call.

   type Record_Writer is private;

   function New_Writer (Item : Layout) return Record_Writer;
   function With_Max_Subrecord (Writer : Record_Writer; Size : Natural) return Record_Writer;
   --  Records longer than Size are split into subrecords. Size is kept between 1 and the largest marker.
   procedure Write_Record (Writer : in out Record_Writer; Data : Byte_Vector);
   function As_Bytes (Writer : Record_Writer) return Byte_Vector;
   function Into_Bytes (Writer : Record_Writer) return Byte_Vector renames As_Bytes;
   procedure Flush_To (Writer : in out Record_Writer; Target : in out Byte_Vector);
   --  Appends the bytes written so far to Target and empties the writer.

   type Detection (Count : Natural) is record
      Layouts : Layout_Array (1 .. Count);
   end record;
   --  Count 0: no layout fits; 1: one layout; more: several fit.

   function Detect_Layout (First : Byte_Vector; File_Length : Interfaces.Unsigned_64) return Detection;

   ---------------------------------------------------------------------------------------------------------------
   --  Direct files

   type Direct_File is record
      Record_Length : Natural := 0;
      Unit_Bytes    : Natural := 1;
   end record;

   function New_Direct_File (Record_Length : Natural) return Direct_File is ((Record_Length, 1));
   function Record_Bytes (File : Direct_File) return Interfaces.Unsigned_64;
   function Offset (File : Direct_File; N : Interfaces.Unsigned_64) return Interfaces.Unsigned_64;
   function Record_At (File : Direct_File; Data : Byte_Vector; N : Interfaces.Unsigned_64) return Byte_Vector;
   function Record_Count (File : Direct_File; File_Length : Interfaces.Unsigned_64) return Interfaces.Unsigned_64;
   procedure Write_Record
     (File : Direct_File; Target : in out Byte_Vector; N : Interfaces.Unsigned_64; Data : Byte_Vector);
   function Read_From (File : Direct_File; Name : String; N : Interfaces.Unsigned_64) return Byte_Vector;
   --  Reads record N of the file Name only.

   ---------------------------------------------------------------------------------------------------------------
   --  Items of one record

   type Real_Array is array (Positive range <>) of Real;
   type Int_Array is array (Positive range <>) of Long_Long_Integer;

   type Record_Reader is private;

   function New_Reader (Data : Byte_Vector; Order : Endian) return Record_Reader;
   function For_Record (Source : Record_Reader; Number : Natural) return Record_Reader;
   function Reader_Position (Source : Record_Reader) return Natural;
   function Remaining (Source : Record_Reader) return Natural;
   procedure Seek (Source : in out Record_Reader; Position : Natural);
   function Get_Bytes (Source : in out Record_Reader; Count : Natural) return Byte_Vector;
   function Get_Int (Source : in out Record_Reader; Size : Positive) return Long_Long_Integer;
   --  Size is 1, 2, 4 or 8.
   function Get_Real (Source : in out Record_Reader; Size : Positive) return Real;
   --  Size is 4 or 8.
   function Get_Int_Array (Source : in out Record_Reader; Count : Natural; Size : Positive) return Int_Array;
   function Get_Real_Array (Source : in out Record_Reader; Count : Natural; Size : Positive) return Real_Array;
   procedure Get_Complex (Source : in out Record_Reader; Size : Positive; Re, Im : out Real);
   function Get_Logical (Source : in out Record_Reader; Kind : Positive) return Boolean;
   function Get_Text (Source : in out Record_Reader; Count : Natural) return String;
   --  The bytes must be UTF-8 (else BADVALUE).
   procedure Finish (Source : Record_Reader);
   --  Raises BYTESLEFT when bytes are left.

   type Field_Kind is (Int_Field, Real_Field, Complex_Field, Logical_Field, Text_Field);

   type Field_Spec is record
      Repeat : Natural := 1;
      Field  : Field_Kind := Int_Field;
      Size   : Natural := 4;   --  bytes; for Text_Field the length
   end record;

   package Spec_Vectors is new Ada.Containers.Vectors (Natural, Field_Spec);
   use type List.Value;
   package Value_Vectors is new Ada.Containers.Vectors (Natural, List.Value);

   function Parse_Layout (Text : String) return Spec_Vectors.Vector;
   --  For example "i4,3*r8,a10". Letters: i integer, r real, c complex, l logical, a text.

   function Read_Fields
     (Source : in out Record_Reader; Specs : Spec_Vectors.Vector; Max_Values : Natural) return Value_Vectors.Vector;
   --  Integers are List.Int8 values, 4-byte reals List.Real4, texts List.Text.

   type Record_Encoder is private;

   function New_Encoder (Order : Endian) return Record_Encoder;
   procedure Put_Int (Target : in out Record_Encoder; Value : Long_Long_Integer; Size : Positive);
   procedure Put_Real (Target : in out Record_Encoder; Value : Real; Size : Positive);
   procedure Put_Real_Array (Target : in out Record_Encoder; Values : Real_Array; Size : Positive);
   procedure Put_Int_Array (Target : in out Record_Encoder; Values : Int_Array; Size : Positive);
   procedure Put_Complex (Target : in out Record_Encoder; Re, Im : Real; Size : Positive);
   procedure Put_Logical (Target : in out Record_Encoder; Kind : Positive; Value : Boolean);
   procedure Put_Text (Target : in out Record_Encoder; Text : String; Width : Natural);
   --  Cut or padded with blanks to Width.
   function Encoded_Bytes (Target : Record_Encoder) return Byte_Vector;

private

   type Records is record
      Data      : Byte_Vector;
      Item      : Layout;
      Pos       : Natural := 0;
      Record_No : Natural := 0;
      Failed    : Boolean := False;
   end record;

   type Record_Writer is record
      Item   : Layout;
      Max    : Natural := Default_Max_Subrecord;
      Output : Byte_Vector;
   end record;

   type Record_Reader is record
      Data      : Byte_Vector;
      Pos       : Natural := 0;
      Order     : Endian := Little;
      Record_No : Natural := 0;
   end record;

   type Record_Encoder is record
      Output : Byte_Vector;
      Order  : Endian := Little;
   end record;

end Ricemath_Fortranio.Unformatted;
