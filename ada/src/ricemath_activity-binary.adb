with Ricemath_Activity.Float_Ops;

package body Ricemath_Activity.Binary
--  Compute in Long_Float and convert only the final results.
  with SPARK_Mode => Off
is
   package Ops is new Float_Ops (Real);
   package Wide is new Float_Ops (Long_Float);
   type Wide_Pair is array (0 .. 1) of Long_Float;
   type Raw_Result
     (Ok                         : Boolean;
      Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case Ok is
         when True =>
            Value : Wide_Pair;

         when False =>
            Fault : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   function Inputs (A, B, X : Real; Van : Boolean) return Status;
   function Inputs (A, B, X : Real; Van : Boolean) return Status is
      function Invalid (Name, Reason : String) return Status;
      function Invalid (Name, Reason : String) return Status
      is ((Invalid_Input, Name'Length, Reason'Length, Name, Reason));
   begin
      if not Ops.Is_Finite (A) then
         return Invalid ("a12", "must be finite");
      elsif not Ops.Is_Finite (B) then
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
      elsif not Ops.Is_Finite (X) then
         return Invalid ("x1", "must be finite");
      elsif X < 0.0 or X > 1.0 then
         return Invalid ("x1", "must be between 0 and 1 inclusive");
      end if;
      return (Success, 0, 0);
   end Inputs;

   function Value (V : Long_Float) return Scalar_Result;
   function Value (V : Long_Float) return Scalar_Result is
      Rounded : constant Real := Ops.From_F64 (V);
      Reason  : constant String :=
        "the result is not a finite value of the type";
   begin
      if not Ops.Is_Finite (Rounded) then
         return
           (False,
            No_Value,
            0,
            Reason'Length,
            (No_Value, 0, Reason'Length, Reason));
      end if;
      return (True, Success, 0, 0, Rounded);
   end Value;

   function Gamma (A, B, X : Long_Float; Van, Dx : Boolean) return Raw_Result;
   function Gamma (A, B, X : Long_Float; Van, Dx : Boolean) return Raw_Result
   is
      Y                         : constant Long_Float := 1.0 - X;
      D, U, W, DD, DU, DW, P, Q : Long_Float;
      V                         : Wide_Pair;
      Reason                    : constant String :=
        "the result is not a finite value of the type";
   begin
      if Van then
         if A = 0.0 and B = 0.0 then
            return (True, Success, 0, 0, [0.0, 0.0]);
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
      if not Wide.Is_Finite (V (0)) or else not Wide.Is_Finite (V (1)) then
         return
           (False,
            No_Value,
            0,
            Reason'Length,
            (No_Value, 0, Reason'Length, Reason));
      end if;
      return (True, Success, 0, 0, V);
   end Gamma;

   function Pair_Value (A, B, X : Real; Van, Dx : Boolean) return Pair_Result;
   function Pair_Value (A, B, X : Real; Van, Dx : Boolean) return Pair_Result
   is
      Fault : constant Status := Inputs (A, B, X, Van);
   begin
      if Fault.Kind /= Success then
         return
           (False, Fault.Kind, Fault.Name_Length, Fault.Reason_Length, Fault);
      end if;
      declare
         Raw : constant Raw_Result :=
           Gamma (Long_Float (A), Long_Float (B), Long_Float (X), Van, Dx);
      begin
         if not Raw.Ok then
            return
              (False, Raw.Kind, Raw.Name_Length, Raw.Reason_Length, Raw.Fault);
         end if;
         declare
            L : constant Scalar_Result := Value (Raw.Value (0));
            R : constant Scalar_Result := Value (Raw.Value (1));
         begin
            if not L.Ok then
               return (False, L.Kind, L.Name_Length, L.Reason_Length, L.Fault);
            elsif not R.Ok then
               return (False, R.Kind, R.Name_Length, R.Reason_Length, R.Fault);
            end if;
            return (True, Success, 0, 0, [L.Value, R.Value]);
         end;
      end;
   end Pair_Value;

   function Energy (A12, A21, X1 : Real; Van : Boolean) return Scalar_Result;
   function Energy (A12, A21, X1 : Real; Van : Boolean) return Scalar_Result is
      Fault : constant Status := Inputs (A12, A21, X1, Van);
      A     : constant Long_Float := Long_Float (A12);
      B     : constant Long_Float := Long_Float (A21);
      X     : constant Long_Float := Long_Float (X1);
      Y     : constant Long_Float := 1.0 - X;
   begin
      if Fault.Kind /= Success then
         return
           (False, Fault.Kind, Fault.Name_Length, Fault.Reason_Length, Fault);
      elsif not Van then
         return Value ((X * Y) * (B * X + A * Y));
      elsif A = 0.0 and B = 0.0 then
         return Value (0.0);
      end if;
      return Value (((A * B) * (X * Y)) / (A * X + B * Y));
   end Energy;

   function Stability (A, B, X : Real; Van : Boolean) return Scalar_Result;
   function Stability (A, B, X : Real; Van : Boolean) return Scalar_Result is
      Fault : constant Status := Inputs (A, B, X, Van);
   begin
      if Fault.Kind /= Success then
         return
           (False, Fault.Kind, Fault.Name_Length, Fault.Reason_Length, Fault);
      end if;
      declare
         D : constant Raw_Result :=
           Gamma (Long_Float (A), Long_Float (B), Long_Float (X), Van, True);
      begin
         if not D.Ok then
            return (False, D.Kind, D.Name_Length, D.Reason_Length, D.Fault);
         end if;
         return Value (1.0 + Long_Float (X) * D.Value (0));
      end;
   end Stability;

   function Margules_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result
   is (Pair_Value (A12, A21, X1, False, False));
   function Margules_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result
   is (Energy (A12, A21, X1, False));
   function Van_Laar_Ln_Gamma (A12, A21, X1 : Real) return Pair_Result
   is (Pair_Value (A12, A21, X1, True, False));
   function Van_Laar_Gibbs_Excess (A12, A21, X1 : Real) return Scalar_Result
   is (Energy (A12, A21, X1, True));
   function Margules_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result
   is (Pair_Value (A12, A21, X1, False, True));
   function Van_Laar_Ln_Gamma_Dx (A12, A21, X1 : Real) return Pair_Result
   is (Pair_Value (A12, A21, X1, True, True));
   function Margules_Stability (A12, A21, X1 : Real) return Scalar_Result
   is (Stability (A12, A21, X1, False));
   function Van_Laar_Stability (A12, A21, X1 : Real) return Scalar_Result
   is (Stability (A12, A21, X1, True));
end Ricemath_Activity.Binary;
