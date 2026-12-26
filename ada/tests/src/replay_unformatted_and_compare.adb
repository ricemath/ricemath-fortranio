with Replay_Engine;
with Replay_Unformatted;
with Ricemath_Fortranio.Unformatted;

--  Replays the unformatted fixtures of tests/data/ and compares each result with the Rust result. The compare module
--  is not ported yet (see ada/README.md); its fixtures plug in here with one more call of Run.
procedure Replay_Unformatted_And_Compare is
   package U renames Ricemath_Fortranio.Unformatted;
begin
   Replay_Unformatted.Current := (U.Four, U.Little);
   Replay_Engine.Run ("unformatted m4le", "unfmt_m4le.out", Replay_Unformatted.Replay'Access, 10);
   Replay_Unformatted.Current := (U.Four, U.Big);
   Replay_Engine.Run ("unformatted m4be", "unfmt_m4be.out", Replay_Unformatted.Replay'Access, 10);
   Replay_Unformatted.Current := (U.Eight, U.Little);
   Replay_Engine.Run ("unformatted m8le", "unfmt_m8le.out", Replay_Unformatted.Replay'Access, 10);
   Replay_Unformatted.Current := (U.Eight, U.Big);
   Replay_Engine.Run ("unformatted m8be", "unfmt_m8be.out", Replay_Unformatted.Replay'Access, 10);
end Replay_Unformatted_And_Compare;
