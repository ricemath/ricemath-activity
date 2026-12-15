with Ricemath_Activity.Model_Support;

generic
   type Real is digits <>;
   with package Support is new Model_Support (Real);
package Ricemath_Activity.Unifac_Support
--  Group arithmetic uses f64 operation order, outside SPARK proof.
  with SPARK_Mode => Off
is
   use Support;
   type Groups_Result
     (Ok                         : Boolean;
      Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case Ok is
         when True =>
            Value : Values.Groups;

         when False =>
            Fault : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  Dimensionless positive R, Q; main indices below M; row-major whole Nu.
   --  Each component has a group. Invalid_Input: N, M, R, Q, Main, Nu order.
   --  Views borrow caller storage, as in New_Interaction.
   function New_Groups
     (N, M : Natural;
      R, Q : not null Values.Real_Array_View;
      Main : not null Values.Index_Array_View;
      Nu   : not null Values.Real_Array_View) return Groups_Result;
   --  Caller scratch size in f64 entries: 3 * G + N.
   function Unifac_Work_Len (N, G : Natural) return Natural
   is (3 * G + N);
   --  Shared original/Dortmund residual, no unit; T is in K.
   --  Theta_k = Q_k N_k / sum(Q N); D_k = sum_m Theta_m psi_mk.
   --  ln Gamma_k = Q_k ((1 - ln D_k) - sum_m Theta_m psi_km / D_m).
   --  ln gamma_i^R = sum_k nu_ik (ln Gamma_k - ln Gamma_k^(i)).
   --  S = sum(X); mixture N_k = sum_j (X_j/S) nu_jk; pure N_k = nu_ik.
   --  Writes Work(First+3*G .. First+3*G+N-1); the first 3*G are scratch.
   --  No checks: callers check Groups, Psi, T, X and scratch length first,
   --  then map nonfinite model results to No_Value with Support.Value.
   procedure Residual
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      X      : Real_Array;
      S      : Long_Float;
      Work   : in out Work_Array);
end Ricemath_Activity.Unifac_Support;
