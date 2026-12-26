with Interfaces;
with Ricemath_Fortranio.Tables;

package Ricemath_Fortranio.Errors is

   procedure Fail
     (Kind     : Tables.Error_Kind;
      Argument : String;
      Reason   : String;
      Position : Natural := 0)
   with No_Return;
   --  Raises Fortranio_Error; the message has the kind and the argument name.

   procedure Fail_Unformatted
     (Kind      : Tables.Unformatted_Error_Kind;
      Argument  : String;
      Reason    : String;
      Position  : Interfaces.Unsigned_64;
      Record_No : Natural)
   with No_Return;
   --  As Fail, for the unformatted module: the message has the byte position and the record number.

end Ricemath_Fortranio.Errors;
