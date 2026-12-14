generic
   type Real is digits <>;
package Ricemath_Activity.Numeric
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
     (Ok            : Boolean ;
      Kind          : Status_Kind ;
      Name_Length   : Natural ;
      Reason_Length : Natural )
   is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Fault : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;
end Ricemath_Activity.Numeric;
