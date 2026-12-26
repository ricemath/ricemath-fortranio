with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Interfaces;

package Ricemath_Fortranio.Format is

   --  FORMAT is stored as a flat list of items. A group starts with an item of kind Group (or Unlimited) and
   --  ends with an item of kind Group_End; Span of the first is the index of the second.
   type Item_Kind is
     (Int, Float_Item, G0, Logical, Char, Text, X, T, TL, TR, Slash, Colon, Sign, Scale, Blank, Decimal, Round,
      Group, Unlimited, Group_End);

   type Item is record
      Kind   : Item_Kind := Slash;
      Repeat : Natural := 1;
      Letter : Character := ' ';
      --  Int: I B O Z; Float_Item: F E D G; Sign: A (S), P (SP), S (SS); Blank: N Z; Decimal: C P; Round: U D Z N C P
      Mode   : Character := ' ';   --  Real: N (EN), S (ES), X (EX) or a blank
      W      : Integer := -1;      --  width; count of X, T, TL, TR; value of the scale factor; -1: none
      D      : Integer := -1;
      E      : Integer := -1;
      M      : Integer := -1;
      Text   : Ada.Strings.Unbounded.Unbounded_String;
      Span   : Natural := 0;
   end record;

   package Item_Vectors is new Ada.Containers.Vectors (Natural, Item);

   type Format is record
      Items : Item_Vectors.Vector;
   end record;

   type Value_Kind is (Int4, Int8, Real4, Real8, Logical, Text);

   type Value is record
      Kind  : Value_Kind := Int4;
      Int   : Long_Long_Integer := 0;
      Num   : Ricemath_Fortranio.Real := 0.0;
      Bits  : Interfaces.Unsigned_64 := 0;   --  the bits of the number, for B, O and Z
      Flag  : Boolean := False;
      Chars : Ada.Strings.Unbounded.Unbounded_String;
   end record;

   type Value_Array is array (Positive range <>) of Value;

   package Record_Vectors is new Ada.Containers.Vectors (Natural, Ada.Strings.Unbounded.Unbounded_String,
                                                         Ada.Strings.Unbounded."=");

   function Int4_Value (V : Interfaces.Integer_32) return Value;
   function Int8_Value (V : Long_Long_Integer) return Value;
   function Real4_Value (Bits : Interfaces.Unsigned_32) return Value;
   function Real8_Value (X : Ricemath_Fortranio.Real) return Value;
   function Logical_Value (B : Boolean) return Value;
   function Text_Value (S : String) return Value;

   function Parse (Text : String) return Format;
   --  With or without the outer parentheses. Raises Fortranio_Error for a text that is not a FORMAT.

   function Image (F : Format) return String;
   --  The normal form: outer parentheses, upper case, no blanks, commas between items.

   function Write_Formatted (F : Format; Values : Value_Array) return Record_Vectors.Vector;
   --  The records (without line ends) of the values written with F, as gfortran writes them.

end Ricemath_Fortranio.Format;
