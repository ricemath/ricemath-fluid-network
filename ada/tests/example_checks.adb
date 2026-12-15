with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Docs_Example;

package body Example_Checks
  with SPARK_Mode => Off
is
   package IO renames Ada.Text_IO;
   package U renames Ada.Strings.Unbounded;
   use type U.Unbounded_String;
   Page     : constant String := "docs/ada.md";
   Code     : constant String := "ada/examples/docs_example.adb";
   Fence    : constant String := "```";
   Code_Tag : constant String := "<!-- code of " & Code & " -->";
   Out_Tag  : constant String := "<!-- expected output of " & Code & " -->";
   LF       : constant Character := Character'Val (10);

   --  One line of a block and its line number in its file.
   type Block_Line is record
      Text : U.Unbounded_String;
      Line : Positive;
   end record;
   type Block_Array is array (Positive range <>) of Block_Line;
   Max_Lines : constant := 200;

   --  Read the lines of a file (Tag empty), or the fenced block that
   --  follows Tag in the page.
   procedure Read_Block
     (Name  : String;
      Tag   : String;
      Lines : out Block_Array;
      Count : out Natural);
   procedure Read_Block
     (Name  : String;
      Tag   : String;
      Lines : out Block_Array;
      Count : out Natural)
   is
      File   : IO.File_Type;
      Number : Natural := 0;
      Armed  : Boolean := Tag = "";
      Inside : Boolean := Tag = "";
      Done   : Boolean := False;
   begin
      Count := 0;
      IO.Open (File, IO.In_File, Name);
      while not Done and then not IO.End_Of_File (File) loop
         declare
            Text : constant String := IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Inside then
               if Tag /= "" and then Text = Fence then
                  Done := True;
               else
                  Count := Count + 1;
                  Lines (Count) := (U.To_Unbounded_String (Text), Number);
               end if;
            elsif Armed
              and then Text'Length >= 3
              and then Text (Text'First .. Text'First + 2) = Fence
            then
               Inside := True;
            elsif Text = Tag then
               Armed := True;
            end if;
         end;
      end loop;
      IO.Close (File);
   end Read_Block;

   --  Fail with the page line of the first line that differs.
   procedure Compare
     (Doc, Want : Block_Array; Doc_Count, Want_Count : Natural; What : String);
   procedure Compare
     (Doc, Want : Block_Array; Doc_Count, Want_Count : Natural; What : String)
   is
   begin
      for I in 1 .. Natural'Max (Doc_Count, Want_Count) loop
         if I > Doc_Count
           or else I > Want_Count
           or else Doc (I).Text /= Want (I).Text
         then
            AUnit.Assertions.Assert
              (False,
               What
               & " differs at block line"
               & Natural'Image (I)
               & (if I <= Doc_Count
                  then ", page line" & Natural'Image (Doc (I).Line)
                  else ", missing in the page"));
         end if;
      end loop;
   end Compare;

   procedure Run is
      Doc        : Block_Array (1 .. Max_Lines);
      Want       : Block_Array (1 .. Max_Lines);
      Doc_Count  : Natural;
      Want_Count : Natural;
      Text       : constant String := Docs_Example.Output;
      First      : Positive := Text'First;
   begin
      Read_Block (Page, Code_Tag, Doc, Doc_Count);
      Read_Block (Code, "", Want, Want_Count);
      Compare (Doc, Want, Doc_Count, Want_Count, "example code in " & Page);
      Want_Count := 0;
      for I in Text'Range loop
         if Text (I) = LF or else I = Text'Last then
            Want_Count := Want_Count + 1;
            Want (Want_Count) :=
              (U.To_Unbounded_String
                 (Text (First .. (if Text (I) = LF then I - 1 else I))),
               1);
            First := I + 1;
         end if;
      end loop;
      Read_Block (Page, Out_Tag, Doc, Doc_Count);
      Compare (Doc, Want, Doc_Count, Want_Count, "example output in " & Page);
   end Run;
end Example_Checks;
