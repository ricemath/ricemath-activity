with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Wilson
--  Wilson arithmetic follows Rust f64 operation order, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   --  Lambda_ij = exp(E_ij(t)); xn_i = x_i / sum(x); no unit; t is in K.
   --  S_i = sum_j xn_j*Lambda_ij.
   --  ln gamma_i = (1 - ln S_i) - sum_k (xn_k*Lambda_ki) / S_k.
   --  Sums start at 0 and add in index order, in f64.
   --  Invalid_Input: t not finite and > 0; x of the wrong length, negative,
   --  not finite, or with a sum not finite and > 0; short work (needs n);
   --  out not of length n. Checked in this order.
   --  No_Value: a nonfinite result, exp overflow, or a result outside Real.
   function Wilson_Ln_Gamma
     (Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   --  Dimensionless gE/(R*t) = -(sum_i xn_i*ln S_i). T is in K.
   --  Same errors as above, except that no work or out slice is checked.
   function Wilson_Gibbs_Excess
     (Tau : Values.Interaction; T : Real; X : Real_Array) return Scalar_Result;
   --  Dimensionless out(i*n+k) = s*d(ln gamma_i)/dN_k at fixed T (K).
   --  Work holds S_i (Wilson_Work * n entries); out has exactly n*n.
   --  out(i,k) = -(L_ik - S_i)/S_i - L_ki/S_k
   --             + sum_j ((xn_j*L_ji)/S_j) * (L_jk/S_j), L = Lambda.
   --  Same errors and check order as Wilson_Ln_Gamma.
   function Wilson_Ln_Gamma_Dn
     (Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
end Ricemath_Activity.Wilson;
