with Ricemath_Activity.Float_Ops;

package body Ricemath_Activity.Binary
--  Compute in Long_Float and convert only the final results.
  with SPARK_Mode => Off
is
   package Ops is new Float_Ops (Real);
   package Wide is new Float_Ops (Long_Float);
   type Wide_Pair is array (0 .. 1) of Long_Float;
   type Mode is (Activity, Derivative, Energy, Stability);
   Missing : constant String := "the result is not a finite value of the type";
   function Failure (F : Status) return Pair_Result;
   function Failure (F : Status) return Pair_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);
   function Invalid (Name, Reason : String) return Pair_Result;
   function Invalid (Name, Reason : String) return Pair_Result
   is (Failure ((Invalid_Input, Name'Length, Reason'Length, Name, Reason)));
   function Gamma (A, B, X : Long_Float; Van, Dx : Boolean) return Wide_Pair;
   function Gamma (A, B, X : Long_Float; Van, Dx : Boolean) return Wide_Pair is
      Y                         : constant Long_Float := 1.0 - X;
      D, U, W, DD, DU, DW, P, Q : Long_Float;
      V                         : Wide_Pair;
   begin
      if Van then
         if A = 0.0 and B = 0.0 then
            return [0.0, 0.0];
         end if;
         D := A * X + B * Y;
         U := (B * Y) / D;
         W := (A * X) / D;
         if Dx then
            DD := A - B;
            DU := (-B - U * DD) / D;
            DW := (A - W * DD) / D;
            V := [(2.0 * A) * (U * DU), (2.0 * B) * (W * DW)];
         else
            V := [A * (U * U), B * (W * W)];
         end if;
      elsif Dx then
         P := 2.0 * (B - A);
         Q := 2.0 * (A - B);
         V :=
           [(-2.0 * Y) * (A + P * X) + (Y * Y) * P,
            (2.0 * X) * (B + Q * Y) - (X * X) * Q];
      else
         V :=
           [(Y * Y) * (A + (2.0 * (B - A)) * X),
            (X * X) * (B + (2.0 * (A - B)) * Y)];
      end if;
      return V;
   end Gamma;

   function Run
     (A12, A21, X1 : Real; Van : Boolean; M : Mode) return Pair_Result;
   function Run
     (A12, A21, X1 : Real; Van : Boolean; M : Mode) return Pair_Result
   is
      A       : constant Long_Float := Long_Float (A12);
      B       : constant Long_Float := Long_Float (A21);
      X       : constant Long_Float := Long_Float (X1);
      Y       : constant Long_Float := 1.0 - X;
      V       : Wide_Pair := [0.0, 0.0];
      Rounded : Pair;
   begin
      if not Ops.Is_Finite (A12) then
         return Invalid ("a12", "must be finite");
      elsif not Ops.Is_Finite (A21) then
         return Invalid ("a21", "must be finite");
      elsif Van
        and then not ((A = 0.0 and B = 0.0)
                      or (A > 0.0 and B > 0.0)
                      or (A < 0.0 and B < 0.0))
      then
         return
           Invalid
             ("a21",
              "parameters must both be zero or nonzero with the same sign");
      elsif not Ops.Is_Finite (X1) then
         return Invalid ("x1", "must be finite");
      elsif X < 0.0 or X > 1.0 then
         return Invalid ("x1", "must be between 0 and 1 inclusive");
      end if;
      if M = Energy then
         if not Van then
            V (0) := (X * Y) * (B * X + A * Y);
         elsif A /= 0.0 or B /= 0.0 then
            V (0) := ((A * B) * (X * Y)) / (A * X + B * Y);
         end if;
      else
         V := Gamma (A, B, X, Van, M /= Activity);
         if M = Stability then
            if not Wide.Is_Finite (V (0)) or not Wide.Is_Finite (V (1)) then
               return Failure ((No_Value, 0, Missing'Length, Missing));
            end if;
            V := [1.0 + X * V (0), 0.0];
         end if;
      end if;
      for I in Rounded'Range loop
         Rounded (I) := Ops.From_F64 (V (I));
         if not Ops.Is_Finite (Rounded (I)) then
            return Failure ((No_Value, 0, Missing'Length, Missing));
         end if;
      end loop;
      return (True, Success, 0, 0, Rounded);
   end Run;
   function First (P : Pair_Result) return Scalar_Result;
   function First (P : Pair_Result) return Scalar_Result
   is (if P.Ok
       then (True, Success, 0, 0, P.Value (0))
       else (False, P.Kind, P.Name_Length, P.Reason_Length, P.Fault));
   function Margules_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result
   is (Run (A12, A21, X1, False, Activity));
   function Margules_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result
   is (First (Run (A12, A21, X1, False, Energy)));
   function Van_Laar_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result
   is (Run (A12, A21, X1, True, Activity));
   function Van_Laar_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result
   is (First (Run (A12, A21, X1, True, Energy)));
   function Margules_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result
   is (Run (A12, A21, X1, False, Derivative));
   function Van_Laar_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result
   is (Run (A12, A21, X1, True, Derivative));
   function Margules_Stability (A12, A21, X1 : Real) return Scalar_Result
   is (First (Run (A12, A21, X1, False, Stability)));
   function Van_Laar_Stability (A12, A21, X1 : Real) return Scalar_Result
   is (First (Run (A12, A21, X1, True, Stability)));
end Ricemath_Activity.Binary;
