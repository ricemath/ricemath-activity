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
   --  All values are dimensionless; x=x1, y=1-x. All functions check
   --  finite a12, finite a21, then finite x1 in [0,1]: Invalid_Input.
   --  Van Laar checks a21 before x1: both zero or the same nonzero sign.
   --  No_Value means overflow, including conversion and stability derivatives.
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
   function Margules_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result;
   --  D=1+x*d(ln gamma_1)/dx; D<0 marks the spinodal.
   function Margules_Stability (A12, A21, X1 : Real) return Scalar_Result;
   --  With d,u,w above: dd=a12-a21, du=(-a21-u*dd)/d,
   --  dw=(a12-w*dd)/d; derivatives=[(2*a12)*(u*du),(2*a21)*(w*dw)].
   --  Both zero gives zero; errors as above.
   function Van_Laar_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result;
   --  D=1+x*d(ln gamma_1)/dx; D<0 marks the spinodal.
   function Van_Laar_Stability (A12, A21, X1 : Real) return Scalar_Result;
end Ricemath_Activity.Binary;
