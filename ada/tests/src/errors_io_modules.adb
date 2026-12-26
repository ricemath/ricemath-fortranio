with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Command_Line;
with Ricemath_Fortranio.List;
with Ricemath_Fortranio.Namelist;
with Ricemath_Fortranio;

--  Each input that the list-directed module rejects raises Fortranio_Error, and the message has the kind and the
--  name of the argument. Empty and truncated input is included.
procedure Errors_Io_Modules is
   use Ricemath_Fortranio;
   package L renames Ricemath_Fortranio.List;

   Failures : Natural := 0;
   Touched  : Boolean := False;   --  set by a call that returned a value (it should have raised)

   --  A namelist text or call that must raise one Fortranio_Error with this kind and argument name.
   procedure Expect_Nml (Name : String; Call : access procedure; Error_Kind, Argument : String) is
   begin
      Call.all;
      Failures := Failures + 1;
      Ada.Text_IO.Put_Line ("FAIL " & Name & ": no exception");
   exception
      when E : Fortranio_Error =>
         if Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (E), Error_Kind & ": argument " & Argument & ":")
           /= 1
         then
            Failures := Failures + 1;
            Ada.Text_IO.Put_Line ("FAIL " & Name & ": message " & Ada.Exceptions.Exception_Message (E));
         end if;
   end Expect_Nml;

   package NL renames Ricemath_Fortranio.Namelist;

   procedure Parse_Text (Text : String; Name, Error_Kind : String) is
      procedure Run is
         List : constant NL.Namelist := NL.Parse (Text);
      begin
         if List.Groups.Is_Empty then
            Touched := True;
         end if;
      end Run;
   begin
      Expect_Nml (Name, Run'Access, Error_Kind, "text");
   end Parse_Text;

   procedure Expect (Name, Text : String; Kind : L.Kind; Error_Kind, Argument : String; Count : Positive := 2) is
      Kinds  : constant L.Kind_Array (1 .. Count) := [others => (Kind, 4)];
      Values : L.Value_Array (1 .. Count);
      Set    : L.Flag_Array (1 .. Count);
   begin
      L.Read_List (Text, Kinds, Values, Set);
      Failures := Failures + 1;
      Ada.Text_IO.Put_Line ("FAIL " & Name & ": no exception");
   exception
      when E : Fortranio_Error =>
         declare
            Message : constant String := Ada.Exceptions.Exception_Message (E);
         begin
            if Ada.Strings.Fixed.Index (Message, Error_Kind & ": argument " & Argument & ":") /= 1 then
               Failures := Failures + 1;
               Ada.Text_IO.Put_Line ("FAIL " & Name & ": message " & Message);
            end if;
         end;
   end Expect;

begin
   Expect ("empty", "", L.Real8, "ENDOFINPUT", "text");
   Expect ("truncated", "1.5", L.Real8, "ENDOFINPUT", "text");
   Expect ("open quote", "'abc", L.Text, "ENDOFINPUT", "text");
   Expect ("open complex", "(1.0,2.0", L.Complex8, "ENDOFINPUT", "text", 1);
   Expect ("bad real", "x y", L.Real8, "BADNUMBER", "text");
   Expect ("bad integer", "1.5 2", L.Int4, "BADNUMBER", "text");
   Expect ("overflow", "3000000000 1", L.Int4, "OVERFLOW", "text");
   Expect ("bad logical", "7 T", L.Logical, "BADLOGICAL", "text");
   Expect ("zero repeat", "0*1 2", L.Real8, "MISMATCH", "text");
   Expect ("missing value", "2*", L.Real8, "ENDOFINPUT", "text", 3);
   Expect ("complex one part", "(1.0) (2.0)", L.Complex8, "BADNUMBER", "text");
   declare
      Values : L.Value_Array (1 .. 2);
      Set    : L.Flag_Array (1 .. 1);
   begin
      L.Read_List ("1 2", [(L.Real8, 0), (L.Real8, 0)], Values, Set);
      Failures := Failures + 1;
      Ada.Text_IO.Put_Line ("FAIL lengths: no exception");
   exception
      when E : Fortranio_Error =>
         if Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (E), "MISMATCH: argument kinds:") /= 1 then
            Failures := Failures + 1;
            Ada.Text_IO.Put_Line ("FAIL lengths: message " & Ada.Exceptions.Exception_Message (E));
         end if;
   end;
   Parse_Text ("&g a=1", "nml truncated", "ENDOFINPUT");
   Parse_Text ("&g a /", "nml no equals", "BADFORMAT");
   Parse_Text ("&g a(1 =1 /", "nml open subscript", "BADFORMAT");
   Parse_Text ("&g c='x /", "nml open quote", "ENDOFINPUT");
   Parse_Text ("&g a=0*1 /", "nml zero repeat", "LIMIT");
   Parse_Text ("&g a=(1 /", "nml open complex", "BADFORMAT");
   Parse_Text ("&g a(99999999999999999999)=1 /", "nml big subscript", "OVERFLOW");
   declare
      List : constant NL.Namelist := NL.Parse ("&g a=x i=1.5 l=7 z=1 a2=1,2,3,4,5,6 /");
      procedure Real_Call is
         X : constant Real := NL.Get_Real (List, "a", 0.0);
      begin
         if X = 0.0 then Touched := True; end if;
      end Real_Call;
      procedure Int_Call is
         X : constant Long_Long_Integer := NL.Get_Int (List, "i", 0);
      begin
         if X = 0 then Touched := True; end if;
      end Int_Call;
      procedure Logical_Call is
         X : constant Boolean := NL.Get_Logical (List, "l", False);
      begin
         if X then Touched := True; end if;
      end Logical_Call;
      procedure Complex_Call is
         X : constant NL.Complex_Pair := NL.Get_Complex (List, "z", (0.0, 0.0));
      begin
         if X.Re = 0.0 then Touched := True; end if;
      end Complex_Call;
      procedure Array_Call is
         X : constant NL.Real_Array := NL.Get_Real_Array (List, "a2", [5], 0.0);
      begin
         if X'Length = 0 then Touched := True; end if;
      end Array_Call;
      procedure Name_Call is
         X : constant Real := NL.Get_Real (List, "a(", 0.0);
      begin
         if X = 0.0 then Touched := True; end if;
      end Name_Call;
   begin
      Expect_Nml ("get real", Real_Call'Access, "BADNUMBER", "text");
      Expect_Nml ("get int", Int_Call'Access, "BADNUMBER", "value");
      Expect_Nml ("get logical", Logical_Call'Access, "BADLOGICAL", "value");
      Expect_Nml ("get complex", Complex_Call'Access, "BADNUMBER", "value");
      Expect_Nml ("too many values", Array_Call'Access, "LIMIT", "value");
      Expect_Nml ("bad name", Name_Call'Access, "BADFORMAT", "text");
   end;
   if Failures > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("errors: all raised" & (if Touched then " (some returned a value)" else ""));
   end if;
end Errors_Io_Modules;
