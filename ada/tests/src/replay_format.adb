with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Interfaces;
with Ricemath_Fortranio.Format;
with Ricemath_Fortranio.Number;
with Ricemath_Fortranio;

package body Replay_Format is

   use Ada.Strings.Unbounded;
   use Replay_Engine;
   use Ricemath_Fortranio;

   package F renames Ricemath_Fortranio.Format;

   function To_Value (Text : String) return F.Value is
      Colon : constant Natural := Ada.Strings.Fixed.Index (Text, ":");
      Tag   : constant String := Text (Text'First .. Colon - 1);
      V     : constant String := Text (Colon + 1 .. Text'Last);
      function Bits (Radix_Text : String) return Interfaces.Unsigned_64 is
        (Interfaces.Unsigned_64'Value ("16#" & Radix_Text & "#"));
   begin
      if Tag = "I4" then
         return F.Int4_Value (Interfaces.Integer_32'Value (V));
      elsif Tag = "I8" then
         return F.Int8_Value (Long_Long_Integer'Value (V));
      elsif Tag = "R4" then
         return F.Real4_Value (Interfaces.Unsigned_32 (Bits (V)));
      elsif Tag = "R8" then
         return F.Real8_Value (Number.From_Bits (Bits (V)));
      elsif Tag = "L" then
         return F.Logical_Value (V = "T");
      end if;
      return F.Text_Value (V);
   end To_Value;

   function Values_Of (Spec : String) return F.Value_Array is
      Count : Natural := (if Spec = "NONE" then 0 else 1);
   begin
      for C of Spec loop
         if C = ';' and then Spec /= "NONE" then
            Count := Count + 1;
         end if;
      end loop;
      declare
         Result : F.Value_Array (1 .. Count);
         Start  : Positive := Spec'First;
         N      : Natural := 0;
      begin
         if Count > 0 then
            for I in Spec'First .. Spec'Last + 1 loop
               if I > Spec'Last or else Spec (I) = ';' then
                  N := N + 1;
                  Result (N) := To_Value (Spec (Start .. I - 1));
                  Start := I + 1;
               end if;
            end loop;
         end if;
         return Result;
      end;
   end Values_Of;

   procedure Replay (Lines : Line_Vector) is
      I : Natural := Lines.First_Index;
   begin
      while I <= Lines.Last_Index loop
         declare
            P      : constant Line_Vector := Split (Lines (I), 4);
            Failed : constant Boolean := P (2) = "ERR";
            Want   : Line_Vector;
         begin
            Want.Append (if Failed then "" else P (3));
            I := I + 1;
            while not Failed and then I <= Lines.Last_Index and then Split (Lines (I), 4) (2) not in "1" | "ERR" loop
               Want.Append (Split (Lines (I), 4) (3));
               I := I + 1;
            end loop;
            declare
               Case_Text : constant String := P (0) & " | " & P (1);
               Parsed    : F.Format;
               Got       : F.Record_Vectors.Vector;
               Ok        : Boolean := True;
            begin
               begin
                  Parsed := F.Parse ("(" & P (0) & ")");
                  Got := F.Write_Formatted (Parsed, Values_Of (P (1)));
               exception
                  when Fortranio_Error =>
                     Ok := False;
               end;
               if not Ok then
                  Check (Failed, Case_Text & " raised an error but gfortran wrote records");
               elsif Failed then
                  Check (False, Case_Text & " wrote records but gfortran gave an error");
               else
                  declare
                     Same : Boolean := Natural (Got.Length) = Natural (Want.Length);
                  begin
                     for K in 0 .. Natural'Min (Natural (Got.Length), Natural (Want.Length)) - 1 loop
                        Same := Same and then To_String (Got (K)) = Want (K);
                     end loop;
                     Check (Same, Case_Text & " differs");
                  end;
               end if;
            end;
         end;
      end loop;
   end Replay;

end Replay_Format;
