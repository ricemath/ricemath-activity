with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Nrtl
--  NRTL arithmetic follows Rust f64 operation order, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   --  tau_ij = E_ij(t) of the interaction table; G_ij = exp(-(alpha_ij*tau_ij));
   --  xn_i = x_i / sum(x). All values have no unit; t is in K.
   --  S_j = sum_k xn_k G_kj; C_j = sum_k (xn_k tau_kj) G_kj (k = 0, 1, ...).
   --  Work holds S_j at index j and C_j at index n + j (f64 entries).

   --  ln gamma_i = C_i/S_i + sum_j ((xn_j G_ij)/S_j) (tau_ij - C_j/S_j).
   --  Alpha has n*n finite entries >= 0, row-major. T is finite and > 0.
   --  X has n finite entries >= 0 with a finite sum > 0. Out has n entries.
   --  Invalid_Input checks in order: alpha, t, x, work (at least
   --  Nrtl_Work * n entries), out. No_Value: a result that is not finite,
   --  also an exp overflow or an overflow when rounding to the type.
   function Nrtl_Ln_Gamma
     (Tau        : Values.Interaction;
      Alpha      : Real_Array;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;

   --  gE/(R t) = sum_i (xn_i C_i) / S_i, no unit. No work array is needed.
   --  Invalid_Input checks in order: alpha, t, x. No_Value as above.
   function Nrtl_Gibbs_Excess
     (Tau : Values.Interaction; Alpha : Real_Array; T : Real; X : Real_Array)
      return Scalar_Result;

   --  Out(i*n + k) = s d(ln gamma_i)/dN_k at N = x, row-major, fixed t.
   --  Inputs are as in Nrtl_Ln_Gamma; work needs Nrtl_Dn_Work * n entries
   --  and out needs n*n entries. The checks have the same order.
   --  Chain rule: ds_j = G_kj - S_j, dc_j = tau_kj G_kj - C_j,
   --  dr_j = (dc_j - (C_j/S_j) ds_j)/S_j; each entry starts at dr_i and adds
   --  dw_j (tau_ij - C_j/S_j) - w_j dr_j in index order, where
   --  w_j = (xn_j G_ij)/S_j and dw_j = ((delta_jk - xn_j) G_ij - w_j ds_j)/S_j.
   --  Invalid_Input: as above. No_Value: a nonfinite result.
   function Nrtl_Ln_Gamma_Dn
     (Tau        : Values.Interaction;
      Alpha      : Real_Array;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
end Ricemath_Activity.Nrtl;
