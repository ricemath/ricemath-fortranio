--  Read and write the text of Fortran numbers and FORMAT records. Native Ada, no C code.
package Ricemath_Fortranio is

   subtype Real is Long_Float;

   Fortranio_Error : exception;
   --  The one exception of this library. Its message is
   --  "<kind>: argument <name>: <reason> (position <n>)".

end Ricemath_Fortranio;
