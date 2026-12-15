generic
   type Real is digits <>;
package Ricemath_Activity.Binary
--  Binary arithmetic follows Rust f64 operation order, outside SPARK proof.
  with SPARK_Mode => Off
is
   package Values is new Numeric (Real);
   subtype Scalar_Result is Values.Scalar_Result;
   subtype Pair is Values.Real_Array (0 .. 1);
   type Pair_Result
     (Ok                         : Boolean;
      Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case Ok is
         when True =>
            Value : Pair;

         when False =>
            Fault : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  All inputs and outputs are dimensionless; x=x1, y=1-x.
   --  Each function checks a12, a21, then x1. Invalid_Input names the first
   --  nonfinite parameter or x1 outside [0,1]. No_Value marks a nonfinite
   --  result, including after conversion to Real.
   --  Van Laar also checks the signs before x1: both parameters must be
   --  zero or nonzero with the same sign; otherwise Invalid_Input names a21.

   --  ln gamma = [y*y*(a12+2*(a21-a12)*x),
   --              x*x*(a21+2*(a12-a21)*y)]; errors as above.
   function Margules_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result;

   --  gE/(R*t) = (x*y)*(a21*x+a12*y); errors as above.
   function Margules_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result;

   --  d=a12*x+a21*y, u=a21*y/d, w=a12*x/d;
   --  ln gamma=[a12*u*u,a21*w*w]. Both zero gives zero; errors as above.
   function Van_Laar_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result;

   --  gE/(R*t)=((a12*a21)*(x*y))/(a12*x+a21*y).
   --  Both zero gives zero; errors as above.
   function Van_Laar_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result;

   --  p=2*(a21-a12), q=2*(a12-a21); derivatives along y=1-x:
   --  [(-2*y)*(a12+p*x)+(y*y)*p, (2*x)*(a21+q*y)-(x*x)*q].
   --  Units are dimensionless; errors as above.
   function Margules_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result;

   --  D=1+x*d(ln gamma_1)/dx; D<0 marks the spinodal.
   --  Units are dimensionless; errors as above, including both derivatives.
   function Margules_Stability (A12, A21, X1 : Real) return Scalar_Result;

   --  With d,u,w above: dd=a12-a21, du=(-a21-u*dd)/d,
   --  dw=(a12-w*dd)/d; derivatives=[(2*a12)*(u*du),(2*a21)*(w*dw)].
   --  Both zero gives zero. Units are dimensionless; errors as above.
   function Van_Laar_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result;

   --  D=1+x*d(ln gamma_1)/dx; D<0 marks the spinodal.
   --  Units are dimensionless; errors as above, including both derivatives.
   function Van_Laar_Stability (A12, A21, X1 : Real) return Scalar_Result;
end Ricemath_Activity.Binary;
