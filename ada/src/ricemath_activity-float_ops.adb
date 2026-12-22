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

   function Sqrt (V : Real) return Real
   is (if V < 0.0
       then Real (NaN_64)
       else From_F64 (Math.Sqrt (Long_Float (V))));

   --  Sum exp(x)-1 directly near zero to avoid subtracting close values.
   function Expm1 (V : Real) return Real is
      X    : constant Long_Float := Long_Float (V);
      Term : Long_Float := X;
      Sum  : Long_Float := X;
   begin
      if abs X >= 0.5 or else X /= X then
         return From_F64 (Math.Exp (X) - 1.0);
      end if;
      for K in 2 .. 32 loop
         Term := Term * X / Long_Float (K);
         Sum := Sum + Term;
      end loop;
      return From_F64 (Sum);
   end Expm1;

   --  Compensate the rounding of 1+x before taking its logarithm.
   function Log1p (V : Real) return Real is
      X : constant Long_Float := Long_Float (V);
      U : constant Long_Float := 1.0 + X;
   begin
      if U = 1.0 then
         return V;
      elsif abs X < 0.5 then
         return From_F64 (Math.Log (U) * (X / (U - 1.0)));
      end if;
      return Log (From_F64 (U));
   end Log1p;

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
