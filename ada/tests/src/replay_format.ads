with Replay_Engine;

package Replay_Format is
   procedure Replay (Lines : Replay_Engine.Line_Vector);
   --  tests/data/fmtwrite.out: each case is a FORMAT, its values and the records that gfortran wrote (or ERR).
end Replay_Format;
