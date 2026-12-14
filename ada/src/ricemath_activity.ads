with Interfaces;

package Ricemath_Activity
  with SPARK_Mode => On
is
   Version         : constant String := "0.1.1";
   Wilson_Work     : constant := 1;
   Nrtl_Work       : constant := 2;
   Nrtl_Dn_Work    : constant := 2;
   Uniquac_Work    : constant := 1;
   Uniquac_Dn_Work : constant := 1;
   Dew_Steps       : constant := 200;

   subtype Step_Count is Interfaces.Unsigned_32;
   type Status_Kind is (Success, Invalid_Input, No_Value, Not_Converged);

   --  The caller owns all text. No error state or heap storage is used.
   type Status
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Invalid_Input =>
            Name         : String (1 .. Name_Length);
            Input_Reason : String (1 .. Reason_Length);

         when No_Value =>
            Reason : String (1 .. Reason_Length);

         when Not_Converged =>
            Steps : Step_Count;

         when Success =>
            null;
      end case;
   end record;

   --  Reserve space for the fixed parts of the Rust Display text.
   function Message (Fault : Status) return String
   with
     Pre =>
       Fault.Name_Length <= Natural'Last - 64
       and then Fault.Reason_Length <= Natural'Last - 64 - Fault.Name_Length;

   type Batch_Error (Name_Length : Natural) is record
      Name     : String (1 .. Name_Length);
      Expected : Natural;
      Actual   : Natural;
   end record;
   function Message (Fault : Batch_Error) return String
   with Pre => Fault.Name_Length <= Natural'Last - 64;

   generic
      type Real is digits <>;
   package Numeric
   --  Floating-point operations follow Rust rounding, outside SPARK proof.
     with SPARK_Mode => Off
   is
      Gas_Constant_64 : constant Long_Float := 8.314_462_618_153_24;
      Gas_Constant    : constant Real := Real (Gas_Constant_64);
      type Real_Array is array (Natural range <>) of Real;
      type Index_Array is array (Natural range <>) of Natural;
      type Real_Array_View is access constant Real_Array;
      type Index_Array_View is access constant Index_Array;

      --  Views borrow caller storage. Later constructors check it in Rust order.
      type Interaction is record
         N          : Natural;
         A, B, E, F : not null Real_Array_View;
      end record;
      type Groups is record
         N, M     : Natural;
         R, Q, Nu : not null Real_Array_View;
         Main     : not null Index_Array_View;
      end record;

      --  Each result contains either a value or a complete error value.
      type Scalar_Result
        (Ok            : Boolean;
         Kind          : Status_Kind;
         Name_Length   : Natural;
         Reason_Length : Natural)
      is record
         case Ok is
            when True =>
               Value : Real;

            when False =>
               Fault : Status (Kind, Name_Length, Reason_Length);
         end case;
      end record;
   end Numeric;

   package Float_32 is new Numeric (Float);
   package Float_64 is new Numeric (Long_Float);
end Ricemath_Activity;
