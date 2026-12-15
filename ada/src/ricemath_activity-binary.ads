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
   --  All values are dimensionless; a=a12, b=a21, x=x1, y=1-x.
   --  All functions check finite a12, finite a21, then finite x1 in [0,1].
   --  Invalid_Input names the first error. Van Laar checks signs before x1:
   --  both zero or the same nonzero sign, else a21. Both zero gives zero.
   --  No_Value means overflow, including rounding and stability derivatives.
   --  ln gamma = [y*y*(a+2*(b-a)*x), x*x*(b+2*(a-b)*y)].
   function Margules_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result;
   --  gE/(R*t) = (x*y)*(b*x+a*y).
   function Margules_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result;
   --  d=a*x+b*y, u=b*y/d, w=a*x/d; ln gamma=[a*u*u,b*w*w].
   function Van_Laar_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result;
   --  gE/(R*t)=((a*b)*(x*y))/(a*x+b*y).
   function Van_Laar_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result;
   --  p=2*(b-a), q=2*(a-b); dx=[(-2*y)*(a+p*x)+y*y*p,
   --  (2*x)*(b+q*y)-x*x*q], along y=1-x.
   function Margules_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result;
   --  D=1+x*d(ln gamma_1)/dx; D<0 marks the spinodal.
   function Margules_Stability (A12, A21, X1 : Real) return Scalar_Result;
   --  dd=a-b, du=(-b-u*dd)/d, dw=(a-w*dd)/d;
   --  dx=[(2*a)*(u*du),(2*b)*(w*dw)], with d,u,w above.
   function Van_Laar_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result;
   --  D=1+x*d(ln gamma_1)/dx; D<0 marks the spinodal.
   function Van_Laar_Stability (A12, A21, X1 : Real) return Scalar_Result;
end Ricemath_Activity.Binary;
