with Ada.Command_Line;
with Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Replay_Engine is

   use Interfaces;

   Checked : Natural := 0;
   Failed  : Natural := 0;

   function Split (Line : String; Limit : Positive := 1_000) return Line_Vector is
      Result : Line_Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = '|' and then Natural (Result.Length) + 1 < Limit then
            Result.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Line (Start .. Line'Last));
      return Result;
   end Split;

   function Hex (Value : Unsigned_64; Width : Positive) return String is
      Digits_Text : constant String := "0123456789ABCDEF";
      Result      : String (1 .. Width) := [others => '0'];
      V           : Unsigned_64 := Value;
   begin
      for I in reverse Result'Range loop
         Result (I) := Digits_Text (Digits_Text'First + Natural (V mod 16));
         V := V / 16;
      end loop;
      return Result;
   end Hex;

   procedure Check (Ok : Boolean; Message : String) is
   begin
      Checked := Checked + 1;
      if not Ok then
         Failed := Failed + 1;
         if Failed <= 20 then
            Ada.Text_IO.Put_Line ("FAIL " & Message);
         end if;
      end if;
   end Check;

   function Read_Data_File (File : String) return String is
      Data   : constant String :=
        (if Ada.Command_Line.Argument_Count > 0 then Ada.Command_Line.Argument (1) else "../tests/data");
      Input  : Ada.Text_IO.File_Type;
      Result : Ada.Strings.Unbounded.Unbounded_String;
   begin
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, Data & "/" & File);
      while not Ada.Text_IO.End_Of_File (Input) loop
         Ada.Strings.Unbounded.Append (Result, Ada.Text_IO.Get_Line (Input) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (Input);
      return Ada.Strings.Unbounded.To_String (Result);
   end Read_Data_File;

   procedure Run (Name, File : String; Replay : Replay_Proc; Minimum : Natural) is
      Data   : constant String :=
        (if Ada.Command_Line.Argument_Count > 0 then Ada.Command_Line.Argument (1) else "../tests/data");
      Input  : Ada.Text_IO.File_Type;
      Lines  : Line_Vector;
   begin
      Checked := 0;
      Failed := 0;
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, Data & "/" & File);
      while not Ada.Text_IO.End_Of_File (Input) loop
         Lines.Append (Ada.Text_IO.Get_Line (Input));
      end loop;
      Ada.Text_IO.Close (Input);
      Replay (Lines);
      Ada.Text_IO.Put_Line (Name & ":" & Natural'Image (Checked) & " checked," & Natural'Image (Failed) & " failed");
      if Failed > 0 or else Checked < Minimum then
         Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
      end if;
   end Run;

end Replay_Engine;
