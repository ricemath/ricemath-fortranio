with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Ordered_Sets;
with Ada.Strings.Fixed;

package body Coverage_Checks is

   package Name_Sets is new Ada.Containers.Indefinite_Ordered_Sets (String);

   function Is_Word (C : Character) return Boolean is
     (C in 'a' .. 'z' or else C in 'A' .. 'Z' or else C in '0' .. '9' or else C = '_');

   function Names_After (Text, Keyword : String; Lower : Boolean) return Name_Sets.Set is
      Result : Name_Sets.Set;
      Start  : Positive := Text'First;
   begin
      while Start <= Text'Last loop
         declare
            Stop : Natural := Start;
         begin
            while Stop <= Text'Last and then Text (Stop) /= ASCII.LF loop
               Stop := Stop + 1;
            end loop;
            declare
               First : Positive := Start;
            begin
               while First < Stop and then Text (First) in ' ' | ASCII.HT loop
                  First := First + 1;
               end loop;
               if Stop - First > Keyword'Length
                 and then Text (First .. First + Keyword'Length - 1) = Keyword
               then
                  declare
                     Name_First : constant Positive := First + Keyword'Length;
                     Name_Last  : Natural := Name_First - 1;
                  begin
                     while Name_Last + 1 < Stop and then Is_Word (Text (Name_Last + 1)) loop
                        Name_Last := Name_Last + 1;
                     end loop;
                     if Name_Last >= Name_First then
                        declare
                           Name : constant String := Text (Name_First .. Name_Last);
                        begin
                           Result.Include (if Lower then Ada.Characters.Handling.To_Lower (Name) else Name);
                        end;
                     end if;
                  end;
               end if;
            end;
            Start := Stop + 1;
         end;
      end loop;
      return Result;
   end Names_After;

   function Join (Names : Name_Sets.Set) return String is
      Result : String (1 .. 100_000);
      Last   : Natural := 0;
   begin
      for Name of Names loop
         Result (Last + 1 .. Last + Name'Length + 1) := Name & ASCII.LF;
         Last := Last + Name'Length + 1;
      end loop;
      return Result (1 .. Last);
   end Join;

   function Rust_Public_Functions (Rust_Text : String) return String is
     (Join (Names_After (Rust_Text, "pub fn ", False)));

   function Ada_Subprograms (Ada_Text : String) return String is
      Functions  : constant Name_Sets.Set := Names_After (Ada_Text, "function ", True);
      Procedures : constant Name_Sets.Set := Names_After (Ada_Text, "procedure ", True);
      Both       : Name_Sets.Set := Functions;
   begin
      Both.Union (Procedures);
      return Join (Both);
   end Ada_Subprograms;

   function Has_Line (Lines, Name : String) return Boolean is
     (Ada.Strings.Fixed.Index (ASCII.LF & Lines, ASCII.LF & Name & ASCII.LF) > 0);

   function Missing (Rust_Text, Ada_Text, Page : String) return String is
      Rust_Names : constant Name_Sets.Set := Names_After (Rust_Text, "pub fn ", False);
      Ada_Names  : constant String := Ada_Subprograms (Ada_Text);
      Result     : Name_Sets.Set;
   begin
      for Name of Rust_Names loop
         if not Has_Line (Ada_Names, Ada.Characters.Handling.To_Lower (Name))
           and then Ada.Strings.Fixed.Index (Page, "`" & Name & "`") = 0
         then
            Result.Include (Name);
         end if;
      end loop;
      return Join (Result);
   end Missing;

   function Unnamed_Fixtures (Files, Replay_Text, Page : String) return String is
      Result : Name_Sets.Set;
      Start  : Positive := Files'First;
   begin
      while Start <= Files'Last loop
         declare
            Stop : Natural := Start;
         begin
            while Stop <= Files'Last and then Files (Stop) /= ASCII.LF loop
               Stop := Stop + 1;
            end loop;
            declare
               Name : constant String := Files (Start .. Stop - 1);
            begin
               if Name'Length > 0
                 and then Ada.Strings.Fixed.Index (Replay_Text, """" & Name & """") = 0
                 and then Ada.Strings.Fixed.Index (Page, "`" & Name & "`") = 0
               then
                  Result.Include (Name);
               end if;
            end;
            Start := Stop + 1;
         end;
      end loop;
      return Join (Result);
   end Unnamed_Fixtures;

end Coverage_Checks;
