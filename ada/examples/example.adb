with Ada.Text_IO;
with Docs_Example;

procedure Example with SPARK_Mode => Off is
begin
   Ada.Text_IO.Put_Line (Docs_Example.Output);
end Example;
