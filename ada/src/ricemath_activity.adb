package body Ricemath_Activity
  with SPARK_Mode => On
is
   function Decimal (Value : Interfaces.Unsigned_64) return String
   with Post => Decimal'Result'Length <= 20;
   function Decimal (Value : Interfaces.Unsigned_64) return String is
      use type Interfaces.Unsigned_64;
      Text      : String (1 .. 20);
      Remaining : Interfaces.Unsigned_64 := Value;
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
            return
              "not converged after "
              & Decimal (Interfaces.Unsigned_64 (Fault.Steps))
              & " steps";
      end case;
   end Message;

   function Message (Fault : Batch_Error) return String is
   begin
      return
        Fault.Name
        & " length: expected "
        & Decimal (Interfaces.Unsigned_64 (Fault.Expected))
        & ", got "
        & Decimal (Interfaces.Unsigned_64 (Fault.Actual));
   end Message;
end Ricemath_Activity;
