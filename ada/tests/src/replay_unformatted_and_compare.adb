with Replay_Compare;
with Replay_Engine;
with Replay_Unformatted;
with Ricemath_Fortranio.Unformatted;

--  Replays the unformatted and compare fixtures of tests/data/ and compares each result with the Rust result.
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
   Replay_Engine.Run ("compare forms", "compare.out", Replay_Compare.Replay_Forms'Access, 16 * 4);
   Replay_Engine.Run ("compare tables", "compare/table_a.txt", Replay_Compare.Replay_Tables'Access, 8);
   Replay_Engine.Run ("compare cases", "compare.out", Replay_Compare.Replay_Cases'Access, 20);
end Replay_Unformatted_And_Compare;
