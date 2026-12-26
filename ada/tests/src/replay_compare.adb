with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ricemath_Fortranio.Compare;

package body Replay_Compare is

   package C renames Ricemath_Fortranio.Compare;
   use Ada.Strings.Unbounded;
   use type C.Diff_Kind;

   function Img (N : Natural) return String is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Replace (Text, Old_Text, New_Text : String) return String is
      At_Pos : constant Natural := Ada.Strings.Fixed.Index (Text, Old_Text);
   begin
      if At_Pos = 0 then
         return Text;
      end if;
      return Text (Text'First .. At_Pos - 1) & New_Text & Text (At_Pos + Old_Text'Length .. Text'Last);
   end Replace;

   procedure Replay_Forms (Lines : Replay_Engine.Line_Vector) is
      Tight : constant C.Options := (Rel_Tol => 1.0e-14, Nan_Equal => True, others => <>);
      Print : constant C.Options := (Printed_Digits => True, Nan_Equal => True, others => <>);
   begin
      for Line of Lines loop
         declare
            F : constant Replay_Engine.Line_Vector := Replay_Engine.Split (Line);
         begin
            Replay_Engine.Check (Natural (F.Length) = 5, "compare form fields: " & Line);
            if Natural (F.Length) = 5 then
               for K in 1 .. 3 loop
                  declare
                     R : constant C.Report := C.Compare_Text (F (0) & ASCII.LF, F (K) & ASCII.LF, Tight);
                  begin
                     Replay_Engine.Check (R.Equal and then R.Compared = 1, F (0) & " vs " & F (K) & ": " & C.To_Text (R));
                  end;
               end loop;
               declare
                  R : constant C.Report := C.Compare_Text (F (0) & ASCII.LF, F (4) & ASCII.LF, Print);
               begin
                  Replay_Engine.Check (R.Equal, F (0) & " vs " & F (4) & ": " & C.To_Text (R));
               end;
            end if;
         end;
      end loop;
   end Replay_Forms;

   procedure Replay_Tables (Lines : Replay_Engine.Line_Vector) is
      pragma Unreferenced (Lines);
      Table_A : constant String := Replay_Engine.Read_Data_File ("compare/table_a.txt");
      Table_B : constant String := Replay_Engine.Read_Data_File ("compare/table_b.txt");
      Rule_Text : constant String := Replay_Engine.Read_Data_File ("compare/rules.txt");
      Date_Rule : constant C.Rules := C.Parse_Rules ("ignore line Date:*");
      R  : constant C.Report := C.Compare_Text (Table_A, Table_B, (Abs_Tol => 1.0e-9, Rule_Set => Date_Rule, others => <>));
      Want : constant String :=
        "DIFFERENT" & ASCII.LF
        & "numbers compared: 6; equal bits: 5; within tolerance: 0; outside tolerance: 1" & ASCII.LF
        & "text differences: 0; lines only in A: 0; lines only in B: 0" & ASCII.LF;
      Text : constant String := C.To_Text (R);
   begin
      Replay_Engine.Check (not R.Equal, "tables differ");
      Replay_Engine.Check (not R.Differences.Is_Empty, "tables have a difference");
      if not R.Differences.Is_Empty then
         declare
            D : constant C.Difference := R.Differences (1);
         begin
            Replay_Engine.Check
              (D.Kind = C.Number_Diff and then D.Where.Line_A = 5 and then D.Where.Column_A = 18
               and then D.Where.Index = 3 and then To_String (D.A) = "3.75000" and then To_String (D.B) = "3.76000",
               "changed digit is named: " & Text);
         end;
      end if;
      Replay_Engine.Check (Text'Length >= Want'Length and then Text (Text'First .. Text'First + Want'Length - 1) = Want,
                           "report text: " & Text);
      Replay_Engine.Check (Ada.Strings.Fixed.Index (C.To_Json (R), """outside"":1") > 0, "report json");
      declare
         Opts : constant C.Options := (Abs_Tol => 1.0e-4, Rule_Set => C.Parse_Rules (Rule_Text), others => <>);
         R2   : constant C.Report := C.Compare_Text (Table_A, Table_B, Opts);
         Ok   : constant C.Report := C.Compare_Text (Table_A, Replace (Table_B, "3.76", "3.75"), Opts);
         No_Rule : constant C.Report :=
           C.Compare_Text (Table_A, Replace (Table_B, "3.76", "3.75"), (Abs_Tol => 1.0e-4, others => <>));
      begin
         Replay_Engine.Check (R2.Text_Differences = 0 and then R2.Outside = 1, "rule ignores the date: " & C.To_Text (R2));
         Replay_Engine.Check (Ok.Equal, "equal after the digit is fixed: " & C.To_Text (Ok));
         Replay_Engine.Check (not No_Rule.Equal, "without the rule the date line differs");
      end;
      declare
         Rl : constant C.Rules := C.Parse_Rules ("# comment" & ASCII.LF & "ignore from BEGIN* to END" & ASCII.LF
                                                 & "after Part B abs 0.5" & ASCII.LF & "column 2 abs 0.1" & ASCII.LF);
         A  : constant String := "BEGIN time 1" & ASCII.LF & "x 99" & ASCII.LF & "END" & ASCII.LF & "Part A" & ASCII.LF
              & "1 1.0 2.0" & ASCII.LF & "Part B" & ASCII.LF & "1 1.0 2.0" & ASCII.LF;
         B  : constant String := "BEGIN time 2" & ASCII.LF & "y 98" & ASCII.LF & "END" & ASCII.LF & "Part A" & ASCII.LF
              & "1 1.0 2.0" & ASCII.LF & "Part B" & ASCII.LF & "1 1.4 2.4" & ASCII.LF;
         Rp : constant C.Report := C.Compare_Text (A, B, (Rule_Set => Rl, others => <>));
      begin
         Replay_Engine.Check
           (Rp.Outside = 1 and then Rp.Within_Tolerance = 1 and then not Rp.Differences.Is_Empty
            and then Rp.Differences (1).Where.Line_A = 7 and then Rp.Differences (1).Where.Index = 2,
            "ranges, columns and headings: outside" & Img (Rp.Outside));
      end;
   end Replay_Tables;

end Replay_Compare;
