with Replay_Engine;

package Replay_Namelist is

   procedure Replay_Read (Lines : Replay_Engine.Line_Vector);
   --  tests/data/namelist.out: an input text (`~` is a line end), the status of gfortran, and the values it read.

   procedure Replay_Write (Lines : Replay_Engine.Line_Vector);
   --  tests/data/namelist_write.out: input groups and the output that gfortran wrote for them.

end Replay_Namelist;
