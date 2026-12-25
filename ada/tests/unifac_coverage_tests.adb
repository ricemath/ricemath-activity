with AUnit.Assertions;
with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;

--  Coverage: the C header names each UNIFAC function, and the Ada UNIFAC
--  package must hold a function for it. A missing function fails the test
--  and the message names it. Paths are relative to the repository root.

package body Unifac_Coverage_Tests is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   Header : constant String := "capi/include/ricemath_activity.h";
   Source : constant String := "ada/src/ricemath_activity-unifac.ads";

   function Slurp (Path : String) return String;
   function Slurp (Path : String) return String is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Text);
   end Slurp;

   --  Case-insensitive search: Ada names are not case sensitive.
   function Has (Text, Word : String) return Boolean;
   function Has (Text, Word : String) return Boolean
   is (Ada.Strings.Fixed.Index
         (Ada.Characters.Handling.To_Lower (Text),
          Ada.Characters.Handling.To_Lower (Word))
       > 0);

   --  Given a C name and its Ada name, when the header and the Ada package
   --  are read, then both hold the function.
   procedure Check (C_Name, Ada_Name : String);
   procedure Check (C_Name, Ada_Name : String) is
   begin
      Assert
        (Has (Slurp (Header), "rm_activity_" & C_Name & "("),
         "C header lacks " & C_Name);
      Assert
        (Has (Slurp (Source), Ada_Name),
         "Ada UNIFAC package lacks " & C_Name & " as " & Ada_Name);
   end Check;

   procedure Run is
   begin
      Check ("unifac_ln_gamma", "Unifac_Ln_Gamma");
      Check ("unifac_gibbs_excess", "Unifac_Gibbs_Excess");
      Check ("unifac_dortmund_ln_gamma", "Dortmund_Ln_Gamma");
      Check ("unifac_dortmund_gibbs_excess", "Dortmund_Gibbs_Excess");
      --  The detector itself: a name that no function has is not found.
      Assert
        (not Has (Slurp (Source), "Unifac_Fake_Ln_Gamma"),
         "detector finds a missing name");
   end Run;
end Unifac_Coverage_Tests;
