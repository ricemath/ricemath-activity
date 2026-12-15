with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Uniquac
--  UNIQUAC uses f64 arithmetic and elementary functions, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   --  xn=x/sum(x), rb=sum(xn*r), qb=sum(xn*q), theta=xn*q/qb.
   --  tau_ij=exp(E_ij(t)), S_i=sum_j theta_j*tau_ji, l=5*(r-q)-(r-1),
   --  L=sum(xn*l), phi=r/rb, th=q/qb. All sums follow index order in f64.
   --  ln gamma=ln(phi)+5*q*ln(th/phi)+l-phi*L
   --           +q*(1-ln(S_i)-sum_j theta_j*tau_ij/S_j), dimensionless.
   --  T is in K. R and Q have n finite positive entries; X has n finite
   --  nonnegative amounts with a finite positive sum. Zero amounts are valid.
   --  Invalid_Input checks r, q, t, x, work (at least n), out (exactly n).
   --  No_Value: nonfinite result, exp overflow, or output type overflow.
   function Uniquac_Ln_Gamma
     (R, Q       : Real_Array;
      Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;

   --  Dimensionless gE/(R*t)=sum_i xn_i*(ln(phi_i)+5*q_i*ln(th_i/phi_i))
   --                         -sum_i (q_i*xn_i)*ln(S_i). T is in K.
   --  Invalid_Input checks r, q, t, x as above. No_Value as above.
   function Uniquac_Gibbs_Excess
     (R, Q : Real_Array; Tau : Values.Interaction; T : Real; X : Real_Array)
      return Scalar_Result;

   --  Dimensionless out(i*n+k)=s*d(ln gamma_i)/dN_k at fixed T (K).
   --  Chain rule on the formula above: dtheta_j=(delta_jk*q_j-theta_j*q_k)/qb,
   --  dS_i=sum_j dtheta_j*tau_ji; dphi=-phi*(r_k-rb)/rb,
   --  dth=-th*(q_k-qb)/qb, dL=l_k-L. All derivatives are scaled by s.
   --  Same errors and check order; work needs n entries, out exactly n*n.
   function Uniquac_Ln_Gamma_Dn
     (R, Q       : Real_Array;
      Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
end Ricemath_Activity.Uniquac;
