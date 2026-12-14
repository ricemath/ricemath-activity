package body Ricemath_Activity
  with SPARK_Mode => On
is
   function Decimal (Value : Step_Count) return String
   with Post => Decimal'Result'Length <= 10;
   function Count_Text (Value : Natural) return String
   with Post => Count_Text'Result'Length <= Natural'Width - 1;

   function Decimal (Value : Step_Count) return String is
      use type Step_Count;
      Text      : String (1 .. 10);
      Remaining : Step_Count := Value;
      First     : Positive := Text'First;
   begin
      for Index in reverse Text'Range loop
         Text (Index) :=
           Character'Val (Character'Pos ('0') + Natural (Remaining mod 10));
         Remaining := Remaining / 10;
      end loop;
      while First < Text'Last and then Text (First) = '0' loop
         pragma Loop_Invariant (First in Text'Range);
         pragma Loop_Variant (Decreases => Text'Last - First);
         First := First + 1;
      end loop;
      return Text (First .. Text'Last);
   end Decimal;

   function Count_Text (Value : Natural) return String is
      Text      : String (1 .. Natural'Width - 1);
      Remaining : Natural := Value;
      First     : Positive := Text'First;
   begin
      for Index in reverse Text'Range loop
         Text (Index) :=
           Character'Val (Character'Pos ('0') + Remaining mod 10);
         Remaining := Remaining / 10;
      end loop;
      while First < Text'Last and then Text (First) = '0' loop
         pragma Loop_Invariant (First in Text'Range);
         pragma Loop_Variant (Decreases => Text'Last - First);
         First := First + 1;
      end loop;
      return Text (First .. Text'Last);
   end Count_Text;

   function Message (Fault : Status) return String is
   begin
      case Fault.Kind is
         when Success       =>
            return "";

         when Invalid_Input =>
            return "invalid input " & Fault.Name & ": " & Fault.Input_Reason;

         when No_Value      =>
            return "no value: " & Fault.Reason;

         when Not_Converged =>
            return "not converged after " & Decimal (Fault.Steps) & " steps";
      end case;
   end Message;

   function Message (Fault : Batch_Error) return String is
   begin
      return
        Fault.Name
        & " length: expected "
        & Count_Text (Fault.Expected)
        & ", got "
        & Count_Text (Fault.Actual);
   end Message;
end Ricemath_Activity;
