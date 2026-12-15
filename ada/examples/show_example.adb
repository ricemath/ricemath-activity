with Ada.Text_IO;
with Activity_Example;

--  Prints the text of the example in docs/ada.md.
procedure Show_Example is
begin
   Ada.Text_IO.Put_Line (Activity_Example.Report);
end Show_Example;
