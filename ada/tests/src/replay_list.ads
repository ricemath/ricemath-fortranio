with Replay_Engine;

package Replay_List is

   procedure Replay_Output (Lines : Replay_Engine.Line_Vector);
   --  tests/data/listout.out: values and the records that gfortran wrote for them.

   procedure Replay_Input (Lines : Replay_Engine.Line_Vector);
   --  tests/data/listin.out: an input text, a kind, and the values that gfortran read.

end Replay_List;
