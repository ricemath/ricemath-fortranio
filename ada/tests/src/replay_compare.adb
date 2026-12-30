with Ada.Containers;
with Interfaces;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ricemath_Fortranio.Compare;

package body Replay_Compare is

   package C renames Ricemath_Fortranio.Compare;
   use Ada.Strings.Unbounded;
   use type C.Diff_Kind;
   use type Interfaces.Unsigned_64;
   use type Ada.Containers.Count_Type;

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

   pragma Annotate (GNATcheck, Exempt_On, "Metrics_Cyclomatic_Complexity", "a table-driven decoder with many branches; a split would hide the format rules");
   procedure Replay_Cases (Lines : Replay_Engine.Line_Vector) is
      pragma Unreferenced (Lines);
      LF : constant Character := ASCII.LF;
      O  : constant C.Options := (others => <>);

      function Eq (A, B : String; Opts : C.Options := (others => <>)) return Boolean is
        (C.Compare_Text (A & LF, B & LF, Opts).Equal);
   begin
      declare
         R : constant C.Report := C.Compare_Text ("3*1.5 ***" & LF, "1.5 1.5 1.5 ****" & LF, O);
      begin
         Replay_Engine.Check (R.Equal and then R.Compared = 4, "repeat counts and asterisks");
      end;
      Replay_Engine.Check (not Eq ("***", "1.0"), "asterisks are no value");
      Replay_Engine.Check (Eq ("Inf -Infinity", "inf -inf"), "inf forms");
      Replay_Engine.Check (not Eq ("Inf", "-Inf"), "inf signs");
      Replay_Engine.Check (not Eq ("NaN", "NaN"), "nan differs by default");
      Replay_Engine.Check (Eq ("NaN", "nan", (Nan_Equal => True, others => <>)), "nan equal option");
      Replay_Engine.Check (C.Compare_Text ("-0.0" & LF, "0.0" & LF, O).Within_Tolerance = 1, "minus zero");
      Replay_Engine.Check (not Eq ("x1", "x2"), "words with digits are text");
      Replay_Engine.Check (Eq ("T 1.0", "T   1.0"), "blanks join");
      Replay_Engine.Check (not Eq ("a  b 1", "a b 1", (Exact_Blanks => True, others => <>)), "exact blanks");
      Replay_Engine.Check (not Eq ("ab 1", "a b 1"), "text parts differ");
      Replay_Engine.Check (not C.Compare_Text ("99999999999*1.0" & LF, "1.0" & LF, O).Equal, "huge repeat is text");
      Replay_Engine.Check
        (Eq ("x = 0.1000E+01 y=2.5D0 z=1.5-3", "x = 1.00000 y=2.5 z=1.5E-3", (Rel_Tol => 1.0e-12, others => <>)),
         "number forms only");
      Replay_Engine.Check (Eq ("1.00", "1.05", (Abs_Tol => 0.1, others => <>)), "abs inside");
      Replay_Engine.Check (not Eq ("1.00", "1.20", (Abs_Tol => 0.1, others => <>)), "abs outside");
      Replay_Engine.Check (Eq ("1000.0", "1000.9", (Rel_Tol => 1.0e-3, others => <>)), "rel inside");
      Replay_Engine.Check (not Eq ("1000.0", "1002.0", (Rel_Tol => 1.0e-3, others => <>)), "rel outside");
      declare
         Pd : constant C.Options := (Printed_Digits => True, others => <>);
      begin
         Replay_Engine.Check
           (Eq ("0.33", "0.3333", Pd) and then Eq ("0.33", "0.34", Pd) and then not Eq ("0.33", "0.35", Pd),
            "printed digits");
         Replay_Engine.Check
           (Eq ("1.5E+03", "1.4E+03", Pd) and then not Eq ("1.5E+03", "1.3E+03", Pd), "printed digits exp");
      end;
      declare
         R : constant C.Report :=
           C.Compare_Text ("h 1" & LF & "x 1 2" & LF & "extra 5" & LF & "y 3" & LF & "z 4" & LF,
                           "h 1" & LF & "x 1 2" & LF & "y 3" & LF & "z 4" & LF, O);
      begin
         Replay_Engine.Check
           (R.Only_A_Count = 1 and then R.Only_B_Count = 0 and then R.Outside = 0
            and then R.Differences (1).Kind = C.Only_A and then R.Differences (1).Where.Line_A = 3,
            "extra line is found: " & C.To_Text (R));
      end;
      declare
         R : constant C.Report := C.Compare_Text ("a 1" & LF & "b 2" & LF & "c 3" & LF, "b 2" & LF & "c 4" & LF, O);
      begin
         Replay_Engine.Check (R.Only_A_Count = 1 and then R.Outside = 1, "line alignment: " & C.To_Text (R));
      end;
      declare
         R : constant C.Report :=
           C.Compare_Text
             ("a 1" & LF & "q 1" & LF & "z" & LF & "c 3" & LF, "r" & LF & "c 3" & LF, (Work_Limit => 1, others => <>));
      begin
         Replay_Engine.Check (R.Has_Note and then not R.Equal, "work limit note");
      end;
      Replay_Engine.Check (C.Compare_Text ("", "", O).Equal, "empty inputs");
      Replay_Engine.Check (C.Compare_Text ("", "1" & LF, O).Only_B_Count = 1, "only in B");
      declare
         A : constant C.Real_Array := [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
         B : C.Real_Array := A;
      begin
         B (5) := 5.0 + 3.0 * 8.881784197001252e-16;
         declare
            R : constant C.Report := C.Compare_Arrays (A, B, [2, 3], O);
         begin
            Replay_Engine.Check
              (not R.Equal and then R.Differences (1).Where.Subscripts (1) = 1
               and then R.Differences (1).Where.Subscripts (2) = 3
               and then R.Differences (1).Has_Ulps and then R.Differences (1).Ulps = 3 and then R.Max_Ulps = 3,
               "array ulps and subscripts: " & C.To_Text (R));
         end;
         declare
            R : constant C.Report := C.Compare_Arrays (A, B, [2, 3], (Rel_Tol => 1.0e-12, others => <>));
         begin
            Replay_Engine.Check (R.Equal and then R.Within_Tolerance = 1 and then R.Equal_Bits = 5, "array tolerance");
         end;
      end;
      declare
         R : constant C.Report := C.Compare_Arrays_F32 ([1.0, 0.0], [1.0000001192092896, 0.0], [2], O);
      begin
         Replay_Engine.Check (R.Differences.Length = 1 and then R.Differences (1).Ulps = 1, "f32 ulps: " & C.To_Text (R));
      end;
      declare
         J : constant String := C.To_Json (C.Compare_Text ("a""b 1" & LF, "a""b 2" & LF & "x" & LF, O));
      begin
         Replay_Engine.Check
           (J (J'First) = '{' and then J (J'Last) = '}' and then Ada.Strings.Fixed.Index (J, """kind"":""number""") > 0,
            "json shape: " & J);
      end;
      declare
         R : constant C.Report :=
           C.Compare_Text ("1.0 100.0" & LF & "2.0 3.0" & LF, "1.5 100.5" & LF & "2.0 3.0" & LF,
                           (Abs_Tol => 1.0, others => <>));
      begin
         Replay_Engine.Check
           (R.Equal and then R.Max_Abs.Present and then abs (R.Max_Abs.Value - 0.5) < 1.0e-12
            and then R.Max_Rel.Where.Line_A = 1 and then R.Max_Rel.Where.Index = 1
            and then R.Within_Tolerance = 2 and then R.Equal_Bits = 2, "largest differences");
      end;
   end Replay_Cases;
   pragma Annotate (GNATcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

end Replay_Compare;
