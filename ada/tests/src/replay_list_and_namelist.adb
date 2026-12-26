with Replay_Engine;
with Replay_List;
with Replay_Namelist;

--  Replays the list-directed and namelist fixtures of tests/data/ and compares each result with the Rust result.
procedure Replay_List_And_Namelist is
begin
   Replay_Engine.Run ("list output", "listout.out", Replay_List.Replay_Output'Access, 100);
   Replay_Engine.Run ("list input", "listin.out", Replay_List.Replay_Input'Access, 400);
   Replay_Engine.Run ("namelist read", "namelist.out", Replay_Namelist.Replay_Read'Access, 30);
   Replay_Engine.Run ("namelist write", "namelist_write.out", Replay_Namelist.Replay_Write'Access, 6);
end Replay_List_And_Namelist;
