with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Activity.Float_Ops
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Infinity_64 return Long_Float
   is (To_Float (Infinity_Bits));

   function NaN_64 return Long_Float
   is (To_Float (NaN_Bits));

   function Is_Finite_64 (V : Long_Float) return Boolean
   is (V = V and then V >= -Long_Float'Last and then V <= Long_Float'Last);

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

   function To_F64 (V : Real) return Long_Float
   is (Long_Float (V));

   function Fabs (V : Real) return Real
   is (abs V);

   function Trunc (V : Real) return Real
   is (if Is_Finite (V) then Real'Truncation (V) else V);

   function Exp (V : Real) return Real
   is (From_F64 (Math.Exp (To_F64 (V))));

   function Log (V : Real) return Real is
   begin
      if V = 0.0 then
         return -Real (Infinity_64);
      elsif V < 0.0 or else V /= V then
         return Real (NaN_64);
      end if;
      return From_F64 (Math.Log (To_F64 (V)));
   end Log;

   function Pow (X, Y : Real) return Real is
   begin
      if Y = 0.0 then
         return 1.0;
      elsif X <= 0.0 or else X /= X or else Y /= Y then
         return Real (NaN_64);
      end if;
      return From_F64 (Math ."**" (To_F64 (X), To_F64 (Y)));
   end Pow;
end Ricemath_Activity.Float_Ops;
