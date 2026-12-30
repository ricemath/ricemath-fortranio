with Ada.Command_Line;
with Ada.Directories;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Coverage_Checks;

--  Public function coverage and fixture coverage. Argument 1 is the repository root (default "..").
--  Every public function of the Rust crate has an Ada subprogram or is named with its reason in ada/README.md;
--  every fixture file of tests/data/ is used by a replay program or is named on the page.
procedure Coverage_And_Readme is
   use Ada.Strings.Unbounded;
   use type Ada.Directories.File_Kind;

   Root : constant String := (if Ada.Command_Line.Argument_Count > 0 then Ada.Command_Line.Argument (1) else "..");
   Failed : Boolean := False;

   function Read (Path : String) return String is
      Input  : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (Input) loop
         Append (Result, Ada.Text_IO.Get_Line (Input) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (Input);
      return To_String (Result);
   end Read;

   --  The text of the files of Dir (and below, when Deep) whose names end with Suffix.
   --  With Names, the result has the relative file names instead of the text.
   pragma Annotate (GNATcheck, Exempt_On, "Recursive_Subprograms", "the grammar is recursive by nature");
   procedure Collect (Dir, Prefix, Suffix : String; Names : Boolean; Into : in out Unbounded_String) is
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, Dir, "");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            Name : constant String := Ada.Directories.Simple_Name (Item);
            Full : constant String := Ada.Directories.Full_Name (Item);
         begin
            if Name (Name'First) = '.' then
               null;
            elsif Ada.Directories.Kind (Item) = Ada.Directories.Directory then
               Collect (Full, Prefix & Name & "/", Suffix, Names, Into);
            elsif Name'Length >= Suffix'Length
              and then Name (Name'Last - Suffix'Length + 1 .. Name'Last) = Suffix
            then
               Append (Into, (if Names then Prefix & Name & ASCII.LF else Read (Full)));
            end if;
         end;
      end loop;
      Ada.Directories.End_Search (Search);
   end Collect;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

   procedure Check (Ok : Boolean; Message : String) is
   begin
      if not Ok then
         Failed := True;
         Ada.Text_IO.Put_Line ("FAIL: " & Message);
      end if;
   end Check;

   Rust, Ada_Specs, Replays, Fixtures : Unbounded_String;
begin
   Collect (Root & "/src", "", ".rs", False, Rust);
   Collect (Root & "/ada/src", "", ".ads", False, Ada_Specs);
   Collect (Root & "/ada/tests/src", "", ".adb", False, Replays);
   Collect (Root & "/tests/data", "", "", True, Fixtures);
   --  VERSION records the compiler version; it holds no result.
   declare
      Page    : constant String := Read (Root & "/ada/README.md");
      Gone    : constant String := Coverage_Checks.Missing (To_String (Rust), To_String (Ada_Specs), Page);
      Total   : constant String := Coverage_Checks.Rust_Public_Functions (To_String (Rust));
      Unused  : constant String := Coverage_Checks.Unnamed_Fixtures (To_String (Fixtures), To_String (Replays), Page & "`VERSION`");
      Fake    : constant String :=
        Coverage_Checks.Missing ("pub fn no_such_function(x: u8) {}" & ASCII.LF, To_String (Ada_Specs), Page);
   begin
      Check (Total'Length > 200, "the Rust source gave too few public functions");
      Check (Gone = "", "public functions with no Ada function and no reason on the page:" & ASCII.LF & Gone);
      Check (Unused = "", "fixtures that no replay uses and the page does not name:" & ASCII.LF & Unused);
      Check (Fake = "no_such_function" & ASCII.LF, "the check must name a missing function, got: " & Fake);
      Check (Coverage_Checks.Unnamed_Fixtures ("no_such" & ".out" & ASCII.LF, To_String (Replays), Page)
             = "no_such" & ".out" & ASCII.LF, "the check must name an unused fixture");
   end;
   if Failed then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("coverage: ok");
   end if;
end Coverage_And_Readme;
