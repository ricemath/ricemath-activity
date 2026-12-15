package body Ricemath_Activity.Uniquac
  with SPARK_Mode => Off
is
   type Terms is record
      T, Ln_T, S, Rb, Qb, L : Long_Float := 0.0;
   end record;
   function Amount (A : Real_Array; I : Natural) return Long_Float
   is (Long_Float (A (A'First + I)));
   function Ell (R, Q : Long_Float) return Long_Float
   is (5.0 * (R - Q) - (R - 1.0));
   function Size (Phi, Th, Q : Long_Float) return Long_Float
   is (Wide.Log (Phi) + (5.0 * Q) * Wide.Log (Th / Phi));

   function Check_Positive
     (Name : String; A : Real_Array; N : Natural) return Status;
   function Check_Positive
     (Name : String; A : Real_Array; N : Natural) return Status
   is
      F : constant Status := Length (Name, A'Length, N, True);
   begin
      if F.Kind /= Success then
         return F;
      end if;
      for V of A loop
         declare
            C : constant Wide_Result := Support.Positive (Name, V);
         begin
            if not C.Ok then
               return C.Fault;
            end if;
         end;
      end loop;
      return Good;
   end Check_Positive;

   function Checked
     (R, Q : Real_Array; T : Real; X : Real_Array; N : Natural; U : out Terms)
      return Status;
   function Checked
     (R, Q : Real_Array; T : Real; X : Real_Array; N : Natural; U : out Terms)
      return Status
   is
      Rf : constant Status := Check_Positive ("r", R, N);
   begin
      U := (others => 0.0);
      if Rf.Kind /= Success then
         return Rf;
      end if;
      declare
         Qf : constant Status := Check_Positive ("q", Q, N);
         Tr : constant Wide_Result := Support.Positive ("t", T);
      begin
         if Qf.Kind /= Success then
            return Qf;
         elsif not Tr.Ok then
            return Tr.Fault;
         end if;
         declare
            Sr : constant Wide_Result := Composition ("x", X, N);
         begin
            if not Sr.Ok then
               return Sr.Fault;
            end if;
            U.T := Tr.Value;
            U.Ln_T := Wide.Log (U.T);
            U.S := Sr.Value;
         end;
      end;
      for J in 0 .. N - 1 loop
         declare
            Xn : constant Long_Float := Amount (X, J) / U.S;
         begin
            U.Rb := U.Rb + Xn * Amount (R, J);
            U.Qb := U.Qb + Xn * Amount (Q, J);
            U.L := U.L + Xn * Ell (Amount (R, J), Amount (Q, J));
         end;
      end loop;
      return Good;
   end Checked;

   function Theta (Q, X : Real_Array; U : Terms; J : Natural) return Long_Float
   is (((Amount (X, J) / U.S) * Amount (Q, J)) / U.Qb);
   function Tau_Of
     (Tau : Values.Interaction; U : Terms; I, J : Natural) return Long_Float
   is (Wide.Exp (Eval (Tau, I, J, U.T, U.Ln_T)));
   function Dtheta
     (Q, X : Real_Array; U : Terms; J, K : Natural) return Long_Float
   is (((if J = K then Amount (Q, J) else 0.0)
        - Theta (Q, X, U, J) * Amount (Q, K))
       / U.Qb);

   function Segment
     (Q, X : Real_Array;
      Tau  : Values.Interaction;
      U    : Terms;
      I    : Natural;
      K    : Integer := -1) return Long_Float;
   function Segment
     (Q, X : Real_Array;
      Tau  : Values.Interaction;
      U    : Terms;
      I    : Natural;
      K    : Integer := -1) return Long_Float
   is
      Acc : Long_Float := 0.0;
   begin
      for J in 0 .. X'Length - 1 loop
         Acc :=
           Acc
           + (if K < 0 then Theta (Q, X, U, J) else Dtheta (Q, X, U, J, K))
             * Tau_Of (Tau => Tau, U => U, I => J, J => I);
      end loop;
      return Acc;
   end Segment;

   function Entry_Value
     (R, Q, X : Real_Array;
      Tau     : Values.Interaction;
      U       : Terms;
      W       : Work_Array;
      I       : Natural;
      K       : Integer := -1) return Long_Float;
   function Entry_Value
     (R, Q, X : Real_Array;
      Tau     : Values.Interaction;
      U       : Terms;
      W       : Work_Array;
      I       : Natural;
      K       : Integer := -1) return Long_Float
   is
      Phi  : constant Long_Float := Amount (R, I) / U.Rb;
      Th   : constant Long_Float := Amount (Q, I) / U.Qb;
      Area : constant Long_Float := Amount (Q, I);
      function Stored (J : Natural) return Long_Float
      is (W (W'First + J));
      Comb : Long_Float :=
        (Size (Phi, Th, Area) + Ell (Amount (R, I), Area)) - Phi * U.L;
      Acc  : Long_Float := 0.0;
   begin
      if K >= 0 then
         declare
            Dphi : constant Long_Float :=
              -Phi * ((Amount (R, K) - U.Rb) / U.Rb);
            Dth  : constant Long_Float :=
              -Th * ((Amount (Q, K) - U.Qb) / U.Qb);
            Dl   : constant Long_Float :=
              Ell (Amount (R, K), Amount (Q, K)) - U.L;
         begin
            Comb :=
              ((Dphi / Phi + (5.0 * Area) * (Dth / Th - Dphi / Phi))
               - Dphi * U.L)
              - Phi * Dl;
            Acc := Segment (Q, X, Tau, U, I, K) / Stored (I);
         end;
      end if;
      for J in 0 .. X'Length - 1 loop
         declare
            Tij   : constant Long_Float := Tau_Of (Tau, U, I, J);
            Big_T : constant Long_Float := Stored (J);
         begin
            if K < 0 then
               Acc := Acc + (Theta (Q, X, U, J) * Tij) / Big_T;
            else
               Acc :=
                 Acc
                 + ((Dtheta (Q, X, U, J, K) * Tij)
                    / Big_T
                    - ((Theta (Q, X, U, J) * Tij)
                       * Segment (Q, X, Tau, U, J, K))
                      / (Big_T * Big_T));
            end if;
         end;
      end loop;
      return
        (if K < 0
         then Comb + Area * ((1.0 - Wide.Log (Stored (I))) - Acc)
         else Comb - Area * Acc);
   end Entry_Value;

   function Gamma
     (R, Q       : Real_Array;
      Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array;
      Dn         : Boolean) return Status;
   function Gamma
     (R, Q       : Real_Array;
      Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array;
      Dn         : Boolean) return Status
   is
      U : Terms;
      F : constant Status := Checked (R, Q, T, X, Tau.N, U);
      N : constant Natural := Tau.N;
   begin
      if F.Kind /= Success then
         return F;
      end if;
      declare
         Wf     : constant Status := Length ("work", Work'Length, N, False);
         Ofault : constant Status :=
           Length ("out", Out_Values'Length, (if Dn then N * N else N), True);
      begin
         if Wf.Kind /= Success then
            return Wf;
         elsif Ofault.Kind /= Success then
            return Ofault;
         end if;
      end;
      for I in 0 .. N - 1 loop
         Work (Work'First + I) := Segment (Q, X, Tau, U, I);
      end loop;
      for P in 0 .. Out_Values'Length - 1 loop
         declare
            V : constant Scalar_Result :=
              Value
                (Entry_Value
                   (R,
                    Q,
                    X,
                    Tau,
                    U,
                    Work,
                    (if Dn then P / N else P),
                    (if Dn then P mod N else -1)));
         begin
            if not V.Ok then
               return V.Fault;
            end if;
            Out_Values (Out_Values'First + P) := V.Value;
         end;
      end loop;
      return Good;
   end Gamma;

   function Uniquac_Ln_Gamma
     (R, Q       : Real_Array;
      Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is (Gamma (R, Q, Tau, T, X, Work, Out_Values, False));
   function Uniquac_Ln_Gamma_Dn
     (R, Q       : Real_Array;
      Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is (Gamma (R, Q, Tau, T, X, Work, Out_Values, True));

   function Uniquac_Gibbs_Excess
     (R, Q : Real_Array; Tau : Values.Interaction; T : Real; X : Real_Array)
      return Scalar_Result
   is
      U                      : Terms;
      F                      : constant Status :=
        Checked (R, Q, T, X, Tau.N, U);
      Size_Sum, Residual_Sum : Long_Float := 0.0;
   begin
      if F.Kind /= Success then
         return (False, F.Kind, F.Name_Length, F.Reason_Length, F);
      end if;
      for I in 0 .. X'Length - 1 loop
         declare
            Xn   : constant Long_Float := Amount (X, I) / U.S;
            Area : constant Long_Float := Amount (Q, I);
         begin
            Size_Sum :=
              Size_Sum + Xn * Size (Amount (R, I) / U.Rb, Area / U.Qb, Area);
            Residual_Sum :=
              Residual_Sum
              + (Area * Xn) * Wide.Log (Segment (Q, X, Tau, U, I));
         end;
      end loop;
      return Value (Size_Sum - Residual_Sum);
   end Uniquac_Gibbs_Excess;
end Ricemath_Activity.Uniquac;
