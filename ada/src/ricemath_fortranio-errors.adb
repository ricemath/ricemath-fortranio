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

   procedure Fail_Unformatted
     (Kind      : Tables.Unformatted_Error_Kind;
      Argument  : String;
      Reason    : String;
      Position  : Interfaces.Unsigned_64;
      Record_No : Natural)
   is
   begin
      raise Fortranio_Error with
        Tables.Unformatted_Error_Kind'Image (Kind) & ": argument " & Argument & ": " & Reason
        & " (position" & Interfaces.Unsigned_64'Image (Position) & ", record" & Natural'Image (Record_No) & ")";
   end Fail_Unformatted;

end Ricemath_Fortranio.Errors;
