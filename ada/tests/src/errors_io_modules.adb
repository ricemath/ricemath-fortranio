with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Command_Line;
with Ricemath_Fortranio.Compare;
with Ricemath_Fortranio.List;
with Ricemath_Fortranio.Namelist;
with Ricemath_Fortranio.Unformatted;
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
   declare
      package U renames Ricemath_Fortranio.Unformatted;

      Item : constant U.Layout := (U.Four, U.Little);

      function Bytes (Values : String) return U.Byte_Vector is
         Result : U.Byte_Vector;
      begin
         for C of Values loop
            Result.Append (Character'Pos (C));
         end loop;
         return Result;
      end Bytes;

      --  one record of 3 bytes: marker 3, "abc", marker 3
      Good : constant U.Byte_Vector := Bytes (Character'Val (3) & ASCII.NUL & ASCII.NUL & ASCII.NUL & "abc"
                                              & Character'Val (3) & ASCII.NUL & ASCII.NUL & ASCII.NUL);

      procedure All_Records (Data : U.Byte_Vector) is
         Source : U.Records := U.New_Records (Data, Item);
         Rec    : U.Byte_Vector;
         Found  : Boolean := True;
      begin
         while Found loop
            U.Next (Source, Rec, Found);
         end loop;
      end All_Records;

      procedure Truncated_Call is
      begin
         All_Records (Bytes (Character'Val (3) & ASCII.NUL & ASCII.NUL & ASCII.NUL & "ab"));
      end Truncated_Call;
      procedure Inside_Marker_Call is
      begin
         All_Records (Bytes ("ab"));
      end Inside_Marker_Call;
      procedure Too_Large_Call is
      begin
         All_Records (Bytes (ASCII.NUL & ASCII.NUL & ASCII.NUL & Character'Val (16#7F#) & "abc"));
      end Too_Large_Call;
      procedure Mismatch_Call is
      begin
         All_Records (Bytes (Character'Val (3) & ASCII.NUL & ASCII.NUL & ASCII.NUL & "abc"
                             & Character'Val (4) & ASCII.NUL & ASCII.NUL & ASCII.NUL));
      end Mismatch_Call;
      procedure Open_Call is
         Source : constant U.Records := U.Open_File_Records ("no/such/file.bin", Item);
      begin
         if U.Position (Source) = 0 then Touched := True; end if;
      end Open_Call;
      procedure Record_Zero_Call is
         Data : constant U.Byte_Vector := U.Record_At (U.New_Direct_File (4), Good, 0);
      begin
         if Data.Is_Empty then Touched := True; end if;
      end Record_Zero_Call;
      procedure Record_Short_Call is
         Data : constant U.Byte_Vector := U.Record_At (U.New_Direct_File (40), Good, 1);
      begin
         if Data.Is_Empty then Touched := True; end if;
      end Record_Short_Call;
      procedure Record_Long_Call is
         Target : U.Byte_Vector;
      begin
         U.Write_Record (U.New_Direct_File (2), Target, 1, Good);
      end Record_Long_Call;
      procedure Empty_Read_Call is
         Reader : U.Record_Reader := U.New_Reader (U.Byte_Vectors.Empty_Vector, U.Little);
         X      : constant Long_Long_Integer := U.Get_Int (Reader, 4);
      begin
         if X = 0 then Touched := True; end if;
      end Empty_Read_Call;
      procedure Left_Call is
         Reader : constant U.Record_Reader := U.New_Reader (Good, U.Little);
      begin
         U.Finish (Reader);
      end Left_Call;
      procedure Logical_Call_U is
         Reader : U.Record_Reader := U.New_Reader (Good, U.Little);
         X      : constant Boolean := U.Get_Logical (Reader, 3);
      begin
         if X then Touched := True; end if;
      end Logical_Call_U;
      procedure Text_Call is
         Reader : U.Record_Reader := U.New_Reader (Bytes (Character'Val (16#C3#) & "("), U.Little);
         X      : constant String := U.Get_Text (Reader, 2);
      begin
         if X = "" then Touched := True; end if;
      end Text_Call;
      procedure Seek_Call is
         Reader : U.Record_Reader := U.New_Reader (Good, U.Little);
      begin
         U.Seek (Reader, 99);
      end Seek_Call;
      procedure Layout_Call (Text : String) is
         Specs : constant U.Spec_Vectors.Vector := U.Parse_Layout (Text);
      begin
         if Specs.Is_Empty then Touched := True; end if;
      end Layout_Call;
      procedure Bad_Letter is begin Layout_Call ("i4,q4"); end Bad_Letter;
      procedure Bad_Size is begin Layout_Call ("i3"); end Bad_Size;
      procedure Empty_Layout is begin Layout_Call (""); end Empty_Layout;
      procedure Zero_Repeat is begin Layout_Call ("0*i4"); end Zero_Repeat;
      procedure Big_Repeat is begin Layout_Call ("2000000*i4"); end Big_Repeat;
      procedure Not_Number is begin Layout_Call ("x*i4"); end Not_Number;
   begin
      Expect_Nml ("unformatted truncated", Truncated_Call'Access, "TRUNCATED", "data");
      Expect_Nml ("unformatted inside marker", Inside_Marker_Call'Access, "TRUNCATED", "data");
      Expect_Nml ("unformatted marker too large", Too_Large_Call'Access, "MARKERTOOLARGE", "data");
      Expect_Nml ("unformatted marker mismatch", Mismatch_Call'Access, "MARKERMISMATCH", "data");
      Expect_Nml ("unformatted missing file", Open_Call'Access, "IO", "file");
      Expect_Nml ("direct record 0", Record_Zero_Call'Access, "BADRECORDNUMBER", "n");
      Expect_Nml ("direct short file", Record_Short_Call'Access, "TRUNCATED", "data");
      Expect_Nml ("direct data too long", Record_Long_Call'Access, "LIMIT", "data");
      Expect_Nml ("empty record read", Empty_Read_Call'Access, "ENDOFRECORD", "data");
      Expect_Nml ("bytes left", Left_Call'Access, "BYTESLEFT", "data");
      Expect_Nml ("bad logical kind", Logical_Call_U'Access, "BADVALUE", "kind");
      Expect_Nml ("text not UTF-8", Text_Call'Access, "BADVALUE", "text");
      Expect_Nml ("seek past end", Seek_Call'Access, "ENDOFRECORD", "data");
      Expect_Nml ("layout letter", Bad_Letter'Access, "BADLAYOUT", "text");
      Expect_Nml ("layout size", Bad_Size'Access, "BADLAYOUT", "text");
      Expect_Nml ("layout empty", Empty_Layout'Access, "BADLAYOUT", "text");
      Expect_Nml ("layout zero repeat", Zero_Repeat'Access, "BADLAYOUT", "text");
      Expect_Nml ("layout big repeat", Big_Repeat'Access, "LIMIT", "text");
      Expect_Nml ("layout repeat not a number", Not_Number'Access, "BADLAYOUT", "text");
   end;
   declare
      package CM renames Ricemath_Fortranio.Compare;

      procedure Rules_Text (Text, Name, Error_Kind : String) is
         procedure Run is
            R : constant CM.Rules := CM.Parse_Rules (Text);
         begin
            if R.Columns.Is_Empty then
               Touched := True;
            end if;
         end Run;
      begin
         Expect_Nml (Name, Run'Access, Error_Kind, "text");
      end Rules_Text;

      procedure Shape_Call (Name, Error_Kind : String; Left, Right : CM.Real_Array; Shape : CM.Shape_Array;
                            Single : Boolean := False) is
         procedure Run is
            R : constant CM.Report :=
              (if Single then CM.Compare_Arrays_F32 (Left, Right, Shape) else CM.Compare_Arrays (Left, Right, Shape));
         begin
            if R.Equal then
               Touched := True;
            end if;
         end Run;
      begin
         Expect_Nml (Name, Run'Access, Error_Kind, "shape");
      end Shape_Call;

      None : constant CM.Real_Array (1 .. 0) := [];
   begin
      Rules_Text ("nothing", "rules unknown", "MISMATCH");
      Rules_Text ("ignore", "rules ignore alone", "MISMATCH");
      Rules_Text ("ignore line", "rules ignore line without pattern", "MISMATCH");
      Rules_Text ("ignore from x", "rules ignore from without to", "MISMATCH");
      Rules_Text ("column x", "rules column not a number", "MISMATCH");
      Rules_Text ("column 0", "rules column zero", "MISMATCH");
      Rules_Text ("column 1 abs", "rules truncated tolerance", "BADNUMBER");
      Rules_Text ("column 1 abs -1", "rules negative tolerance", "BADNUMBER");
      Rules_Text ("after abs 1", "rules after without pattern", "MISMATCH");
      Rules_Text ("column 1 foo 2", "rules unknown word", "MISMATCH");
      Shape_Call ("array length", "MISMATCH", [1.0, 2.0], [1.0, 2.0], [3]);
      Shape_Call ("array empty", "MISMATCH", None, None, [1 .. 0 => 0]);
      Shape_Call ("array one side short", "MISMATCH", [1.0, 2.0], [1.0], [2]);
      Shape_Call ("array shape overflow", "LIMIT", [1.0], [1.0], [Natural'Last, 2]);
      Shape_Call ("array f32 length", "MISMATCH", [1.0], [1.0, 2.0], [1], True);
      if not CM.Parse_Rules ("").Columns.Is_Empty then
         Failures := Failures + 1;
      end if;
   end;
   if Failures > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("errors: all raised" & (if Touched then " (some returned a value)" else ""));
   end if;
end Errors_Io_Modules;
