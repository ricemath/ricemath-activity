with Interfaces;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Activity.Float_Ops
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   --  The IEEE bit patterns of the special values, built from bits.
   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Infinity_64 return Long_Float
   is (To_Float (16#7FF0_0000_0000_0000#));

   function NaN_64 return Long_Float
   is (To_Float (16#7FF8_0000_0000_0000#));

   function Is_Finite (V : Real) return Boolean
   is (V = V and then V >= -Real'Last and then V <= Real'Last);

   function From_F64 (V : Long_Float) return Real is
   begin
      if V /= V then
         return Real (NaN_64);
      elsif V > Long_Float (Real'Last) then
         return Real (Infinity_64);
      elsif V < -Long_Float (Real'Last) then
         return -Real (Infinity_64);
      else
         return Real (V);
      end if;
   end From_F64;

   function Fabs (V : Real) return Real
   is (abs V);

   function Trunc (V : Real) return Real
   is (if Is_Finite (V) then Real'Truncation (V) else V);

   function Exp (V : Real) return Real
   is (From_F64 (Math.Exp (Long_Float (V))));

   function Log (V : Real) return Real is
   begin
      if V = 0.0 then
         return -Real (Infinity_64);
      elsif V < 0.0 or else V /= V then
         return Real (NaN_64);
      end if;
      return From_F64 (Math.Log (Long_Float (V)));
   end Log;

   function Pow (X, Y : Real) return Real is
   begin
      if Y = 0.0 then
         return 1.0;
      elsif X <= 0.0 or else X /= X or else Y /= Y then
         return Real (NaN_64);
      end if;
      return From_F64 (Math."**" (Long_Float (X), Long_Float (Y)));
   end Pow;
end Ricemath_Activity.Float_Ops;
