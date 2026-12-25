with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Unifac
--  UNIFAC uses f64 arithmetic and elementary functions, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   --  Original UNIFAC: ln gamma_i = combinatorial_i + residual_i, dimensionless.
   --  Combinatorial uses r_i/sum(x r), q_i/sum(x q). T is in K.
   --  Invalid_Input checks psi (main count), t, x, work (at least 3G+N), out (exactly n).
   --  No_Value: nonfinite result or output type overflow.
   function Unifac_Ln_Gamma
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   --  Dimensionless gE/(R*t) = sum_i (x_i/sum(x)) ln gamma_i (original UNIFAC).
   --  Same checks as Unifac_Ln_Gamma, with no out array.
   function Unifac_Gibbs_Excess
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result;
   --  Dortmund UNIFAC: the combinatorial term uses w_i = r_i^0.75/sum(x r^0.75).
   --  Same checks and errors as Unifac_Ln_Gamma.
   function Dortmund_Ln_Gamma
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   --  Dortmund gE/(R*t) = sum_i (x_i/sum(x)) ln gamma_i. Same checks.
   function Dortmund_Gibbs_Excess
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result;
end Ricemath_Activity.Unifac;
