--  Checks of the page ada/README.md against the Rust crate and the fixtures. No stored list: the names come from
--  the Rust source, the Ada specifications and the fixture folder at run time.
package Coverage_Checks is

   function Rust_Public_Functions (Rust_Text : String) return String;
   --  The names after "pub fn" in Rust_Text, one per line, sorted, no repeat.

   function Ada_Subprograms (Ada_Text : String) return String;
   --  The names of the functions and procedures declared in Ada_Text, in lower case, one per line.

   function Missing (Rust_Text, Ada_Text, Page : String) return String;
   --  The public Rust functions that have no Ada subprogram and are not named between back quotes on Page.
   --  One name per line; empty when none is missing.

   function Unnamed_Fixtures (Files, Replay_Text, Page : String) return String;
   --  The fixture file names (one per line in Files) that no replay source uses and Page does not name.

end Coverage_Checks;
