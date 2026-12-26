--  This file must fail to build: the unused variable is a warning, and warnings are errors.
procedure Unused_Variable is
   Unused : Integer := 0;
begin
   null;
end Unused_Variable;
