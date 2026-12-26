with Replay_Engine;
with Ricemath_Fortranio.Unformatted;

--  Replays the unformatted fixtures unfmt_*.out of tests/data/ (gfortran files written with 4 layouts).
package Replay_Unformatted is

   Current : Ricemath_Fortranio.Unformatted.Layout;
   --  The layout of the fixture file that Replay reads; the caller sets it before Replay_Engine.Run.

   procedure Replay (Lines : Replay_Engine.Line_Vector);

end Replay_Unformatted;
