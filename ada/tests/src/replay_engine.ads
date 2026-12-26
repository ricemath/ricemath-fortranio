with Ada.Containers.Indefinite_Vectors;
with Interfaces;

--  Runs the fixture files of tests/data/. A module adds a procedure that reads the lines of its file and calls
--  Check for each result; later modules plug in with one more call of Run.
package Replay_Engine is

   package Line_Vectors is new Ada.Containers.Indefinite_Vectors (Natural, String);
   subtype Line_Vector is Line_Vectors.Vector;

   type Replay_Proc is access procedure (Lines : Line_Vector);

   function Split (Line : String; Limit : Positive := 1_000) return Line_Vector;
   --  The fields of a line that are separated by '|'; the last field has the rest when Limit is reached.

   function Hex (Value : Interfaces.Unsigned_64; Width : Positive) return String;

   function Read_Data_File (File : String) return String;
   --  The whole text of a file below the data folder.

   procedure Check (Ok : Boolean; Message : String);
   --  Counts one result. A failure is printed (the first 20 only).

   procedure Run (Name, File : String; Replay : Replay_Proc; Minimum : Natural);
   --  Reads File (below the data folder), calls Replay, and sets the exit status to 1 on a failure, or when
   --  fewer than Minimum results were checked.

end Replay_Engine;
