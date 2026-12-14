package body Ricemath_Activity
  with SPARK_Mode => On
is
   function Decimal (Value : Step_Count) return String
   with Post => Decimal'Result'Length <= 10;
   function Count_Text (Value : Natural) return String
   with Post => Count_Text'Result'Length <= Natural'Width - 1;

   function Decimal (Value : Step_Count) return String is
      Text : constant String := Value'Image;
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Decimal;

   function Count_Text (Value : Natural) return String is
      Text : constant String := Value'Image;
   begin
      return Text (Text'First + 1 .. Text'Last);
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
