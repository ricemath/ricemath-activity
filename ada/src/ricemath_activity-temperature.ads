with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Temperature
--  Temperature derivatives follow Rust f64 operation order, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   --  d/dT at fixed amounts, in 1/K, and the molar excess enthalpy in J/mol.
   --  With E_dot = -b/t^2 + e/t + f (Eval_Dt) and xn = x/sum(x):
   --  hE = -R*t*t * sum_i xn_i * (d ln gamma_i / dt). Sums run in index order.
   --  Work holds f64 scratch; its minimum length is the constant below times n.
   --  Invalid_Input checks, in order: model parameters, t, x, work (at least
   --  that length), out (exactly n; not for the enthalpy).
   --  No_Value: a nonfinite result or a result outside Real.
   Wilson_Temperature_Work  : constant := 2;
   Nrtl_Temperature_Work    : constant := 4;
   Uniquac_Temperature_Work : constant := 2;

   function Wilson_Ln_Gamma_Dt
     (Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   function Wilson_Excess_Enthalpy
     (Tau  : Values.Interaction;
      T    : Real;
      X    : Real_Array;
      Work : in out Work_Array) return Scalar_Result;

   --  Alpha has n*n finite entries >= 0; Alpha_Dt has n*n finite entries
   --  in 1/K. G_dot_ij = -G_ij*(alpha_dot_ij*tau_ij + alpha_ij*tau_dot_ij).
   function Nrtl_Ln_Gamma_Dt
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      T               : Real;
      X               : Real_Array;
      Work            : in out Work_Array;
      Out_Values      : in out Real_Array) return Status;
   function Nrtl_Excess_Enthalpy
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      T               : Real;
      X               : Real_Array;
      Work            : in out Work_Array) return Scalar_Result;

   --  R and Q are finite and > 0; theta is fixed (r and q do not depend on t).
   function Uniquac_Ln_Gamma_Dt
     (R, Q       : Real_Array;
      Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   function Uniquac_Excess_Enthalpy
     (R, Q : Real_Array;
      Tau  : Values.Interaction;
      T    : Real;
      X    : Real_Array;
      Work : in out Work_Array) return Scalar_Result;
end Ricemath_Activity.Temperature;
