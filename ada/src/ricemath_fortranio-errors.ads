with Ricemath_Fortranio.Tables;

package Ricemath_Fortranio.Errors is

   procedure Fail
     (Kind     : Tables.Error_Kind;
      Argument : String;
      Reason   : String;
      Position : Natural := 0)
   with No_Return;
   --  Raises Fortranio_Error; the message has the kind and the argument name.

end Ricemath_Fortranio.Errors;
