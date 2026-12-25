with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Unifac_Derivatives
--  Derivatives use f64 arithmetic and elementary functions, outside SPARK.
  with SPARK_Mode => Off
is
   use Support;
   --  Temperature derivative d ln gamma_i/dT in 1/K at fixed amounts, and the
   --  molar excess enthalpy hE = -R*t*t * sum_i xn_i * d ln gamma_i/dT in
   --  J/mol. The combinatorial part has no temperature dependence. Both
   --  models have the same derivative. Work holds f64 scratch.
   --  Invalid_Input checks, in order: psi (main count), t, x, work (at least
   --  7*G), out (exactly n; not for the enthalpy). No_Value: a nonfinite
   --  result or a result outside Real.
   function Unifac_Dt_Work_Len (G : Natural) return Natural
   is (7 * G);
   --  Dimensionless sum(x) * d ln gamma_i/dN_j, row-major, t fixed; work at
   --  least 6*G, out exactly n*n. Same checks and errors as above.
   function Unifac_Dn_Work_Len (G : Natural) return Natural
   is (6 * G);

   function Unifac_Ln_Gamma_Dt
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   function Unifac_Excess_Enthalpy
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result;
   function Unifac_Ln_Gamma_Dn
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   function Dortmund_Ln_Gamma_Dt
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   function Dortmund_Excess_Enthalpy
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result;
   function Dortmund_Ln_Gamma_Dn
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
end Ricemath_Activity.Unifac_Derivatives;
