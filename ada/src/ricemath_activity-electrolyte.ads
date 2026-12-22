with Interfaces;
with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Electrolyte
--  Electrolyte arithmetic follows Rust f64 order, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   subtype Charge is Interfaces.Unsigned_32;
   --  One salt; all parameters are caller inputs, with no parameter tables.
   --  A_Phi and Alpha: (kg/mol)^(1/2); Beta0, Beta1: kg/mol;
   --  C_Phi: (kg/mol)^2; charges and ion counts: dimensionless.
   --  A_Phi and Alpha > 0; other real fields finite; integer fields >= 1;
   --  Nu_M * Z_M = Nu_X * Z_X. No beta2 term; b is fixed at 1.2.
   type Pitzer_Salt is record
      A_Phi, Beta0, Beta1, C_Phi, Alpha : Real;
      Z_M, Z_X, Nu_M, Nu_X              : Charge;
   end record;

   --  Natural ln gamma, dimensionless; I in mol/kg of solvent.
   --  A > 0 in (kg/mol)^(1/2); charge magnitudes >= 1; I >= 0.
   --  Very dilute solutions (about I < 0.001).
   --  Invalid_Input checks: a, z_plus, z_minus, ionic_strength, in order.
   --  No_Value when the result is nonfinite or outside Real.
   function Dhll_Ln_Gamma
     (A : Real; Z_Plus, Z_Minus : Charge; I : Real) return Scalar_Result;
   --  Extended law; Ba >= 0 in (kg/mol)^(1/2), checked after I.
   --  Dilute solutions (about I < 0.1); other units and errors as above.
   function Edh_Ln_Gamma
     (A, Ba : Real; Z_Plus, Z_Minus : Charge; I : Real) return Scalar_Result;
   --  Davies law with coefficient 0.3; up to about I = 0.5 mol/kg.
   --  Inputs, result units and errors as for Dhll_Ln_Gamma.
   function Davies_Ln_Gamma
     (A : Real; Z_Plus, Z_Minus : Charge; I : Real) return Scalar_Result;
   --  Natural ln mean molal gamma; dimensionless, zero at zero molality.
   --  Molality >= 0 in mol/kg; use within the fitted parameter range.
   --  Invalid_Input checks salt fields in record order, neutrality (nu_x),
   --  then molality. No_Value when the result is nonfinite or outside Real.
   function Pitzer_Ln_Gamma
     (Salt : Pitzer_Salt; Molality : Real) return Scalar_Result;
   --  Osmotic coefficient; dimensionless, one at zero molality.
   --  Inputs, range and errors as for Pitzer_Ln_Gamma.
   function Pitzer_Osmotic_Coefficient
     (Salt : Pitzer_Salt; Molality : Real) return Scalar_Result;
end Ricemath_Activity.Electrolyte;
