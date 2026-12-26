with Interfaces;

package Ricemath_Fortranio.Number is

   type Blanks is (Null_Blanks, Zero_Blanks);
   --  BN and BZ: blanks inside a field are ignored, or are zeros.

   type Exp_Digits (Length : Natural) is record
      Digits_Text : String (1 .. Length);
      Exponent    : Integer;
   end record;

   function Parse_Real_Free (Text : String) return Real;
   function Parse_Real_Free_Single (Text : String) return Real;
   --  Free form number; the second rounds once to a 4-byte real (the value is returned as a Real).

   function Parse_Real_Field
     (Text  : String;
      W     : Natural;
      D     : Natural;
      Scale : Integer := 0;
      Mode  : Blanks := Null_Blanks) return Real;

   function Parse_Int_Field
     (Text : String; W : Natural; Mode : Blanks := Null_Blanks) return Long_Long_Integer;

   function Parse_Radix_Field
     (Text : String; W : Natural; Radix : Natural; Mode : Blanks := Null_Blanks)
      return Interfaces.Unsigned_64;

   function Parse_Logical_Field (Text : String; W : Natural) return Boolean;

   function Digits_Fixed (X : Real; D : Natural) return String;
   --  X with D decimals, exact, ties to even. Empty for a value that is not finite.

   function Digits_Exp (X : Real; N : Natural) return Exp_Digits;
   --  N significant digits and the decimal exponent of the first one.

   function Is_Finite (X : Real) return Boolean;
   function From_Bits (Bits : Interfaces.Unsigned_64) return Real;
   function To_Bits (X : Real) return Interfaces.Unsigned_64;
   function From_Single_Bits (Bits : Interfaces.Unsigned_32) return Real;
   function To_Single_Bits (X : Real) return Interfaces.Unsigned_32;
   --  The 4-byte real that has these bits, as a Real; and the reverse (X must be a 4-byte value).

end Ricemath_Fortranio.Number;
