with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Ricemath_Fortranio.Namelist is

   --  NAMELIST groups, as the Rust module `namelist` (rules in spec/namelist.md): parse, typed get, write, check.
   --  Offsets count from 0, lines and columns from 1; a column counts bytes.

   use Ada.Strings.Unbounded;

   type Dialect is (Standard, Datcom);

   type Sub is record
      Is_Range : Boolean := False;
      Index    : Long_Long_Integer := 0;   --  one index, when not Is_Range
      Has_Low, Has_High, Has_Step : Boolean := False;
      Low, High, Step : Long_Long_Integer := 0;   --  a section `low:high:step`
   end record;

   package Sub_Vectors is new Ada.Containers.Vectors (Natural, Sub);

   type Part is record
      Name : Unbounded_String;   --  in lower case
      Subs : Sub_Vectors.Vector;
   end record;

   package Part_Vectors is new Ada.Containers.Vectors (Natural, Part);

   type Raw_Kind is (Null_Value, Word, Text, Complex);

   type Raw is record
      Kind : Raw_Kind := Null_Value;
      A, B : Unbounded_String;   --  the word or text in A; the two parts of a complex value in A and B
   end record;

   type Raw_Value is record
      Repeat : Positive := 1;
      Value  : Raw;
      Offset : Natural := 0;
      Line   : Positive := 1;
      Column : Positive := 1;
   end record;

   package Value_Vectors is new Ada.Containers.Vectors (Natural, Raw_Value);

   type Assignment is record
      Parts  : Part_Vectors.Vector;
      Values : Value_Vectors.Vector;
      Offset : Natural := 0;
      Line   : Positive := 1;
      Column : Positive := 1;
   end record;

   package Assignment_Vectors is new Ada.Containers.Vectors (Natural, Assignment);

   type Group is record
      Name        : Unbounded_String;
      Assignments : Assignment_Vectors.Vector;
      Line        : Positive := 1;
   end record;

   package Group_Vectors is new Ada.Containers.Vectors (Natural, Group);

   type Namelist is record
      Groups : Group_Vectors.Vector;
   end record;

   type Complex_Pair is record
      Re, Im : Real := 0.0;
   end record;

   function Parse (Text : String; Style : Dialect := Standard) return Namelist;
   --  Groups of a text. Errors: BADFORMAT, OVERFLOW, LIMIT or ENDOFINPUT with the offset of the problem.

   function Select_Group (List : Namelist; Group_Name : String) return Namelist;
   --  A copy that has only the groups with this name (no case).

   function Get_Real (List : Namelist; Name : String; Default : Real) return Real;
   function Get_Int (List : Namelist; Name : String; Default : Long_Long_Integer) return Long_Long_Integer;
   function Get_Logical (List : Namelist; Name : String; Default : Boolean) return Boolean;
   function Get_Text (List : Namelist; Name : String; Default : String) return String;
   function Get_Complex (List : Namelist; Name : String; Default : Complex_Pair) return Complex_Pair;
   --  The last value assigned to Name, or Default.

   type Lower_Bounds is array (Positive range <>) of Long_Long_Integer;
   type Shape is array (Positive range <>) of Natural;
   type Real_Array is array (Positive range <>) of Real;
   type Int_Array is array (Positive range <>) of Long_Long_Integer;
   type Logical_Array is array (Positive range <>) of Boolean;
   type Complex_Array is array (Positive range <>) of Complex_Pair;
   type Text_Array is array (Positive range <>) of Unbounded_String;

   --  Arrays in column-major order, as get_array and get_array_from. An empty Lower means all lower bounds 1.
   function Get_Real_Array
     (List : Namelist; Name : String; Dims : Shape; Default : Real; Lower : Lower_Bounds := [1 .. 0 => 0])
      return Real_Array;
   function Get_Int_Array
     (List : Namelist; Name : String; Dims : Shape; Default : Long_Long_Integer;
      Lower : Lower_Bounds := [1 .. 0 => 0]) return Int_Array;
   function Get_Logical_Array
     (List : Namelist; Name : String; Dims : Shape; Default : Boolean; Lower : Lower_Bounds := [1 .. 0 => 0])
      return Logical_Array;
   function Get_Text_Array
     (List : Namelist; Name : String; Dims : Shape; Default : String; Lower : Lower_Bounds := [1 .. 0 => 0])
      return Text_Array;
   function Get_Complex_Array
     (List : Namelist; Name : String; Dims : Shape; Default : Complex_Pair;
      Lower : Lower_Bounds := [1 .. 0 => 0]) return Complex_Array;

   type Form is (Gfortran, Plain);

   function Write (List : Namelist; Style : Form := Plain; Group_Style : Dialect := Standard) return String;

   type Value_Type is (Real_Type, Int_Type, Logical_Type, Text_Type, Complex_Type);

   type Entry_Spec is record
      Name     : Unbounded_String;   --  in lower case; a component is `s%x`
      Kind     : Value_Type := Real_Type;
      Dims     : Shape (1 .. 7) := [others => 0];
      Rank     : Natural := 0;   --  the number of dimensions used in Dims; 0 for a scalar
      Has_Min  : Boolean := False;
      Has_Max  : Boolean := False;
      Min, Max : Real := 0.0;
      Unit     : Unbounded_String;
   end record;

   package Entry_Vectors is new Ada.Containers.Vectors (Natural, Entry_Spec);

   type Schema is record
      Entries : Entry_Vectors.Vector;
   end record;

   type Finding_Kind is (Unknown_Name, Wrong_Type, Too_Many_Values, Out_Of_Range);

   type Finding is record
      Kind    : Finding_Kind := Unknown_Name;
      Line    : Positive := 1;
      Column  : Positive := 1;
      Offset  : Natural := 0;
      Message : Unbounded_String;
      Nearest : Unbounded_String;   --  for an unknown name: the nearest known name
      Has_Nearest : Boolean := False;
   end record;

   package Finding_Vectors is new Ada.Containers.Vectors (Natural, Finding);

   function Check (List : Namelist; Spec : Schema) return Finding_Vectors.Vector;
   --  All problems in the order of the text.

end Ricemath_Fortranio.Namelist;
