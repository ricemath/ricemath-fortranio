with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Interfaces;

--  Compare two outputs by their numbers, with tolerances. The rules are in spec/compare.md. Port of src/compare.rs.
package Ricemath_Fortranio.Compare is

   use Ada.Strings.Unbounded;

   Max_Kept_Differences : constant := 20;
   --  How many differences a report keeps.

   type Tolerance is record
      Has_Abs : Boolean := False;
      Abs_Tol : Real := 0.0;
      Has_Rel : Boolean := False;
      Rel_Tol : Real := 0.0;
   end record;
   --  A rule that sets the tolerance of a part of a file. A missing part keeps the value of the options.

   type Column_Rule is record
      Column : Positive := 1;
      Tol    : Tolerance;
   end record;

   type After_Rule is record
      Pattern : Unbounded_String;
      Tol     : Tolerance;
   end record;

   type Range_Rule is record
      From_Pattern : Unbounded_String;
      To_Pattern   : Unbounded_String;
   end record;

   package Text_Vectors is new Ada.Containers.Vectors (Positive, Unbounded_String);
   package Column_Vectors is new Ada.Containers.Vectors (Positive, Column_Rule);
   package After_Vectors is new Ada.Containers.Vectors (Positive, After_Rule);
   package Range_Vectors is new Ada.Containers.Vectors (Positive, Range_Rule);
   package Index_Vectors is new Ada.Containers.Vectors (Positive, Positive);

   type Rules is record
      Ignore_Lines  : Text_Vectors.Vector;
      Ignore_Ranges : Range_Vectors.Vector;
      Columns       : Column_Vectors.Vector;
      After         : After_Vectors.Vector;
   end record;

   function Parse_Rules (Text : String) return Rules;
   --  Reads the rules from text. Blank lines and lines that start with '#' are skipped.
   --  Raises Fortranio_Error (Mismatch or BadNumber) with the byte position of the bad line.

   type Options is record
      Abs_Tol        : Real := 0.0;
      Rel_Tol        : Real := 0.0;
      Printed_Digits : Boolean := False;
      Nan_Equal      : Boolean := False;
      Exact_Blanks   : Boolean := False;
      Rule_Set       : Rules;
      Work_Limit     : Natural := 4_000_000;
   end record;
   --  The default asks for exact numbers.

   type Diff_Kind is (Number_Diff, Text_Diff, Only_A, Only_B);

   type Place is record
      Line_A      : Natural := 0;
      Line_B      : Natural := 0;
      Column_A    : Natural := 0;
      Column_B    : Natural := 0;
      Index       : Natural := 0;
      Subscripts  : Index_Vectors.Vector;
   end record;
   --  A value of 0 means that the field does not apply.

   type Difference is record
      Kind     : Diff_Kind := Number_Diff;
      Where    : Place;
      A        : Unbounded_String;
      B        : Unbounded_String;
      Has_Ulps : Boolean := False;
      Ulps     : Interfaces.Unsigned_64 := 0;
   end record;

   type Largest is record
      Present : Boolean := False;
      Value   : Real := 0.0;
      Where   : Place;
      A       : Real := 0.0;
      B       : Real := 0.0;
   end record;

   package Difference_Vectors is new Ada.Containers.Vectors (Positive, Difference);

   type Report is record
      Equal             : Boolean := False;
      Compared          : Natural := 0;
      Equal_Bits        : Natural := 0;
      Within_Tolerance  : Natural := 0;
      Outside           : Natural := 0;
      Text_Differences  : Natural := 0;
      Only_A_Count      : Natural := 0;
      Only_B_Count      : Natural := 0;
      Max_Abs           : Largest;
      Max_Rel           : Largest;
      Max_Ulps          : Interfaces.Unsigned_64 := 0;
      Differences       : Difference_Vectors.Vector;
      Has_Note          : Boolean := False;
      Note              : Unbounded_String;
   end record;

   type Real_Array is array (Positive range <>) of Real;
   type Shape_Array is array (Positive range <>) of Natural;

   function Compare_Text (A, B : String; Opts : Options := (others => <>)) return Report;
   --  Compares two texts by their numbers. Any input gives a report.

   function Compare_Arrays (A, B : Real_Array; Shape : Shape_Array; Opts : Options := (others => <>)) return Report;
   --  Two arrays with the same shape, column-major, subscripts from 1. Raises Fortranio_Error (Mismatch when a length
   --  differs from the product of the shape, Limit when that product overflows).

   function Compare_Arrays_F32 (A, B : Real_Array; Shape : Shape_Array; Opts : Options := (others => <>)) return Report;
   --  As Compare_Arrays; every element is a 4-byte value, and units in the last place are those of 4-byte reals.

   function Difference_Count (R : Report) return Natural;

   function To_Text (R : Report) return String;
   function To_Json (R : Report) return String;
   --  The report for people, and as JSON written by hand (a number that is not finite is written as null).

end Ricemath_Fortranio.Compare;
