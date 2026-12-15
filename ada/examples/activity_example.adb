with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Activity;
with Ricemath_Activity.Binary;
with Ricemath_Activity.Model_Support;
with Ricemath_Activity.Wilson;

package body Activity_Example is
   use Ricemath_Activity;
   package Model is new Ricemath_Activity.Model_Support (Long_Float);
   package Binary is new Ricemath_Activity.Binary (Long_Float);
   package Wilson is new Ricemath_Activity.Wilson (Long_Float, Model);
   use Model;

   function Image (V : Long_Float) return String;
   function Image (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, V, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Left);
   end Image;

   function View (A : Real_Array) return Values.Real_Array_View
   is (new Real_Array'(A));

   --  Margules ln gamma of a binary mixture with x1 = 0.3.
   function Binary_Line return String;
   function Binary_Line return String is
      Result : constant Binary.Pair_Result :=
        Binary.Margules_Ln_Gamma (A12 => 1.2, A21 => 0.8, X1 => 0.3);
   begin
      if not Result.Ok then
         return "error: " & Message (Result.Fault);
      end if;
      return
        "margules ln_gamma: "
        & Image (Result.Value (0))
        & " "
        & Image (Result.Value (1));
   end Binary_Line;

   --  Wilson with ln Lambda = 800: exp overflows, so the call has no value.
   function Error_Lines return String;
   function Error_Lines return String is
      Empty  : constant Values.Real_Array_View := View ([1 .. 0 => 0.0]);
      Table  : constant Interaction_Result :=
        New_Interaction
          (2, View ([0.0, 800.0, 0.0, 0.0]), Empty, Empty, Empty);
      X      : constant Real_Array := [0.5, 0.5];
      Work   : Work_Array (0 .. 1) := [others => 0.0];
      Result : Real_Array (0 .. 1) := [others => 0.0];
   begin
      if not Table.Ok then
         return "error: " & Message (Table.Fault);
      end if;
      declare
         Fault : constant Status :=
           Wilson.Wilson_Ln_Gamma (Table.Value, 300.0, X, Work, Result);
      begin
         return
           "no value: "
           & Boolean'Image (Fault.Kind = No_Value)
           & Ada.Characters.Latin_1.LF
           & Message (Fault);
      end;
   end Error_Lines;

   function Report return String
   is (Binary_Line & Ada.Characters.Latin_1.LF & Error_Lines);
end Activity_Example;
