package body Ricemath_Fortranio.Errors is

   procedure Fail
     (Kind     : Tables.Error_Kind;
      Argument : String;
      Reason   : String;
      Position : Natural := 0)
   is
      Pos : constant String := Natural'Image (Position);
   begin
      raise Fortranio_Error with
        Tables.Error_Kind'Image (Kind) & ": argument " & Argument & ": " & Reason
        & " (position" & Pos & ")";
   end Fail;

end Ricemath_Fortranio.Errors;
