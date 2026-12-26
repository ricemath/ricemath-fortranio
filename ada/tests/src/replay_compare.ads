with Replay_Engine;

--  Replays the compare fixtures of tests/data/: the forms that gfortran writes (compare.out) and the hand-made pair
--  of tables with its rules (compare/).
package Replay_Compare is

   procedure Replay_Forms (Lines : Replay_Engine.Line_Vector);
   --  Each line of compare.out has a number in five forms; the first agrees with the next three at 1e-14, and with
   --  the fifth at its printed digits.

   procedure Replay_Tables (Lines : Replay_Engine.Line_Vector);
   --  Lines are table_a.txt; table_b.txt and rules.txt are read from the same folder.

end Replay_Compare;
