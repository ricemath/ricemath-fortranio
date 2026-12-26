with Replay_Engine;
with Replay_Format;
with Replay_Numbers;

--  Replays the numbers and FORMAT fixtures of tests/data/ and compares each result with the Rust result.
procedure Replay_Numbers_And_Format is
begin
   Replay_Engine.Run ("numbers", "numread.out", Replay_Numbers.Replay'Access, 1_000);
   Replay_Engine.Run ("format", "fmtwrite.out", Replay_Format.Replay'Access, 3_000);
end Replay_Numbers_And_Format;
