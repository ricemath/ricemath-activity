with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Activity.Float_Ops
--  Float operations use Rust rounding, outside SPARK proof.
  with SPARK_Mode => Off
is
   --  The distance from 1 to the next larger value (Rust EPSILON).
   Epsilon         : constant Real := 2.0 ** (1 - Real'Machine_Mantissa);
   Mantissa_Digits : constant Natural := Real'Machine_Mantissa;

   --  The IEEE bit patterns of the special values, built from bits.
   Infinity_Bits : constant Interfaces.Unsigned_64 := 16#7FF0_0000_0000_0000#;
   NaN_Bits      : constant Interfaces.Unsigned_64 := 16#7FF8_0000_0000_0000#;
   function Infinity_64 return Long_Float;
   function NaN_64 return Long_Float;

   function Is_Finite_64 (V : Long_Float) return Boolean;
   function Is_Finite (V : Real) return Boolean;

   --  Round to nearest, ties to even; too large gives infinity.
   function From_F64 (V : Long_Float) return Real;
   function To_F64 (V : Real) return Long_Float;

   function Fabs (V : Real) return Real;
   function Trunc (V : Real) return Real;

   --  Math functions come from Ada.Numerics.Generic_Elementary_Functions,
   --  computed in Long_Float; a domain error gives NaN.
   function Exp (V : Real) return Real;
   function Log (V : Real) return Real;
   function Pow (X, Y : Real) return Real;
end Ricemath_Activity.Float_Ops;
