with Ada.Strings.Unbounded;
with Ricemath_Fortranio.Format;

package Ricemath_Fortranio.List is

   --  List-directed input and output, as the Rust module `list` (rules in spec/list.md).

   type Kind is (Int4, Int8, Real4, Real8, Logical, Text, Complex4, Complex8);

   type Kind_Spec is record
      Kind   : List.Kind := Real8;
      Length : Natural := 0;   --  the length of a Text
   end record;

   type Kind_Array is array (Positive range <>) of Kind_Spec;

   --  Real4 and Complex4 hold the value of a 4-byte real in Re and Im.
   type Value is record
      Kind  : List.Kind := Real8;
      Int   : Long_Long_Integer := 0;
      Re    : Ricemath_Fortranio.Real := 0.0;
      Im    : Ricemath_Fortranio.Real := 0.0;
      Flag  : Boolean := False;
      Chars : Ada.Strings.Unbounded.Unbounded_String;
   end record;

   type Value_Array is array (Positive range <>) of Value;
   type Flag_Array is array (Positive range <>) of Boolean;

   procedure Read_List
     (Text          : String;
      Kinds         : Kind_Array;
      Values        : in out Value_Array;
      Set           : out Flag_Array;
      Decimal_Comma : Boolean := False);
   --  Kinds, Values and Set must have the same length (else Mismatch). A null value leaves its Values entry as it
   --  is; Set tells which entries were read. Values read before an error stay in Values.

   function Write_List (Values : Value_Array; Line_Length : Natural := 0) return Format.Record_Vectors.Vector;
   --  The records of PRINT * as gfortran writes them, without line ends.

end Ricemath_Fortranio.List;
