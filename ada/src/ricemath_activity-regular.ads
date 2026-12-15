with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Regular
--  Regular solution arithmetic follows Rust f64 order, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   --  V: liquid molar volumes in m^3/mol; Solub: solubility parameters in
   --  Pa^(1/2); T: temperature in K; X: mole amounts; xn_j = x_j / sum(x).
   --  vbar = sum_j xn_j v_j; dbar = (sum_j (xn_j v_j) delta_j) / vbar;
   --  rt = R * t with R in J/(mol K); dd_i = delta_i - dbar.
   --  Invalid_Input checks in order: v (at least 1 entry, each finite and
   --  > 0), delta (n entries, each finite and >= 0), t (finite and > 0),
   --  x (n entries, each finite and >= 0, sum finite and > 0), then out.
   --  No_Value: a result that is not finite, also when rounding to the type.

   --  ln gamma_i = (v_i (dd_i dd_i)) / rt, no unit. Out has n entries.
   function Regular_Ln_Gamma
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array) return Status;

   --  gE/(R t) = (sum_i (xn_i v_i)(dd_i dd_i)) / rt, no unit.
   function Regular_Gibbs_Excess
     (V, Solub : Real_Array; T : Real; X : Real_Array) return Scalar_Result;

   --  Adds ((ln(v_i/vbar) + 1) - v_i/vbar) to the regular ln gamma_i.
   function Regular_Flory_Huggins_Ln_Gamma
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array) return Status;

   --  Adds sum_i xn_i ln(v_i/vbar) to the regular gE/(R t).
   function Regular_Flory_Huggins_Gibbs_Excess
     (V, Solub : Real_Array; T : Real; X : Real_Array) return Scalar_Result;

   --  Out(i*n + j) = s d(ln gamma_i)/dN_j at N = x, row-major, no unit:
   --  (((-2 v_i) v_j) (dd_i dd_j)) / (rt vbar). Out has n*n entries.
   --  No_Value also when rt * vbar is not finite.
   function Regular_Ln_Gamma_Dn
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array) return Status;

   --  As Regular_Ln_Gamma_Dn, plus ((v_i - vbar)(v_j - vbar)) / (vbar vbar).
   function Regular_Flory_Huggins_Ln_Gamma_Dn
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array) return Status;
end Ricemath_Activity.Regular;
