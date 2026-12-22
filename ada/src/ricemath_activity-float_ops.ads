generic
   type Real is digits <>;
package Ricemath_Activity.Float_Ops
--  Float operations use Rust rounding, outside SPARK proof.
  with SPARK_Mode => Off
is
   --  The distance from 1 to the next larger value (Rust EPSILON).
   Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
   Mantissa_Digits : constant Natural := Real'Machine_Mantissa;

   function Infinity_64 return Long_Float;
   function NaN_64 return Long_Float;

   function Is_Finite (V : Real) return Boolean;

   --  Round to nearest, ties to even; too large gives infinity.
   function From_F64 (V : Long_Float) return Real;

   function Fabs (V : Real) return Real;
   function Trunc (V : Real) return Real;

   --  Math functions come from Ada.Numerics.Generic_Elementary_Functions,
   --  computed in Long_Float; a domain error gives NaN.
   function Sqrt (V : Real) return Real;
   function Expm1 (V : Real) return Real;
   function Log1p (V : Real) return Real;
   function Exp (V : Real) return Real;
   function Log (V : Real) return Real;
   function Pow (X, Y : Real) return Real;
end Ricemath_Activity.Float_Ops;
