--  This file must fail to build: the unused with clause is a warning, and warnings are errors.
with Ada.Text_IO;

procedure Unused_Variable is
   Unused : Integer;
begin
   null;
end Unused_Variable;
