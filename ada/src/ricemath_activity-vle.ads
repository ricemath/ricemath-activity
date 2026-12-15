with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Vle
--  VLE arithmetic follows Rust f64 operation order, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   --  The activity model: it reads x and writes ln gamma (no unit) into Lg.
   --  An error status of the model stops the VLE function and is returned.
   --  A parameter of this kind takes the Access of a nested function.
   --  Modified Raoult law. Psat uses one pressure unit; finite and > 0, n >= 1.
   --  p = sum_i ((xn_i*exp(lng_i))*psat_i), xn_i = x_i / sum(x).
   --  y_i = ((xn_i*exp(lng_i))*psat_i) / p. The value is p in the Psat unit.
   --  Invalid_Input in this order: psat (length, then entries), x (length n,
   --  entries, sum), y (length exactly n). The model runs after these checks.
   --  No_Value: p or a y_i not finite, or outside Real.
   --  A callback error is returned unchanged; exp(-infinity) contributes zero.
   function Bubble_Pressure
     (Psat     : Real_Array;
      X        : Real_Array;
      Ln_Gamma :
        not null access function
          (X : Real_Array; Lg : in out Real_Array) return Status;
      Y        : in out Real_Array) return Scalar_Result;
   --  Dew pressure by successive substitution from x_i = yn_i*p/psat_i.
   --  1/p = sum_i yn_i / (exp(lng_i)*psat_i); yn_i = y_i / sum(y).
   --  x_i = (yn_i*p) / (exp(lng_i)*psat_i).
   --  At most Dew_Steps steps; stops when
   --  |p' - p| <= 16*eps*p' and max |dx| <= 16*eps (eps of Real).
   --  Invalid_Input in this order: psat, y (length n, entries, sum), work
   --  (at least n), x (exactly n). The value is p in the Psat unit.
   --  No_Value: a nonfinite p or x_i, or a stored result outside Real.
   --  Not_Converged after Dew_Steps steps; callback errors pass through.
   --  exp(+infinity) removes a term from the reciprocal pressure sum.
   function Dew_Pressure
     (Psat     : Real_Array;
      Y        : Real_Array;
      Ln_Gamma :
        not null access function
          (X : Real_Array; Lg : in out Real_Array) return Status;
      Work     : in out Real_Array;
      X        : in out Real_Array) return Scalar_Result;
end Ricemath_Activity.Vle;
