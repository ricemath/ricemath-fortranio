with Replay_Engine;
with Ricemath_Fortranio.Unformatted;

--  Replays the unformatted fixtures unfmt_*.out of tests/data/ (gfortran files written with 4 layouts).
package Replay_Unformatted is

   pragma Annotate (GNATcheck, Exempt_On, "Global_Variables", "the test driver sets the layout before each replay run");
   Current : Ricemath_Fortranio.Unformatted.Layout;
   pragma Annotate (GNATcheck, Exempt_Off, "Global_Variables");
   --  The layout of the fixture file that Replay reads; the caller sets it before Replay_Engine.Run.

   procedure Replay (Lines : Replay_Engine.Line_Vector);

end Replay_Unformatted;
