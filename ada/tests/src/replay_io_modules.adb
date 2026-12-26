with Replay_Engine;
with Replay_List;

--  Replays the list-directed fixtures of tests/data/ and compares each result with the Rust result.
procedure Replay_Io_Modules is
begin
   Replay_Engine.Run ("list output", "listout.out", Replay_List.Replay_Output'Access, 100);
   Replay_Engine.Run ("list input", "listin.out", Replay_List.Replay_Input'Access, 400);
end Replay_Io_Modules;
