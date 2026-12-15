package body Ricemath_Activity.Nrtl
  with SPARK_Mode => Off
is
   type Pair is array (0 .. 1) of Long_Float;

   --  The shared inputs after the checks: t (f64) and the sum s of x.
   type Inputs
     (Ok           : Boolean;
      Kind         : Status_Kind;
      Name, Reason : Natural)
   is record
      case Ok is
         when True =>
            T, S : Long_Float;

         when False =>
            Fault : Status (Kind, Name, Reason);
      end case;
   end record;

   function Failed (F : Status) return Inputs
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   --  Checks alpha, then t, then x, in the order of the Rust function.
   function Checked
     (Tau : Values.Interaction; Alpha : Real_Array; T : Real; X : Real_Array)
      return Inputs;
   function Checked
     (Tau : Values.Interaction; Alpha : Real_Array; T : Real; X : Real_Array)
      return Inputs
   is
      N     : constant Natural := Tau.N;
      Fault : constant Status := Length ("alpha", Alpha'Length, N * N, True);
   begin
      if Fault.Kind /= Success then
         return Failed (Fault);
      end if;
      for V of Alpha loop
         declare
            R : constant Wide_Result := Support.Non_Negative ("alpha", V);
         begin
            if not R.Ok then
               return Failed (R.Fault);
            end if;
         end;
      end loop;
      declare
         Tr : constant Wide_Result := Support.Positive ("t", T);
         Sr : constant Wide_Result :=
           (if Tr.Ok then Composition ("x", X, N) else Tr);
      begin
         if not Tr.Ok then
            return Failed (Tr.Fault);
         elsif not Sr.Ok then
            return Failed (Sr.Fault);
         end if;
         return (True, Success, 0, 0, Tr.Value, Sr.Value);
      end;
   end Checked;

   --  tau_ij and G_ij = exp(-(alpha_ij * tau_ij)), computed at each use.
   function Tau_G
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      I, J  : Natural;
      T     : Long_Float;
      Ln_T  : Long_Float) return Pair;
   function Tau_G
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      I, J  : Natural;
      T     : Long_Float;
      Ln_T  : Long_Float) return Pair
   is
      Index : constant Natural := I * Tau.N + J;
      E     : constant Long_Float := Eval (Tau, I, J, T, Ln_T);
      A     : constant Long_Float :=
        (if Index < Alpha'Length
         then Long_Float (Alpha (Alpha'First + Index))
         else 0.0);
   begin
      return [E, Wide.Exp (-(A * E))];
   end Tau_G;

   function Amount (X : Real_Array; K : Natural) return Long_Float
   is (Long_Float (X (X'First + K)));

   --  One column (S_j, C_j): both sums start at 0 and add k = 0, 1, ...
   function Column
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      T     : Long_Float;
      Ln_T  : Long_Float;
      X     : Real_Array;
      S     : Long_Float;
      J     : Natural) return Pair;
   function Column
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      T     : Long_Float;
      Ln_T  : Long_Float;
      X     : Real_Array;
      S     : Long_Float;
      J     : Natural) return Pair
   is
      Weight_Sum : Long_Float := 0.0;
      Tau_Sum    : Long_Float := 0.0;
   begin
      for K in 0 .. X'Length - 1 loop
         declare
            Xn : constant Long_Float := Amount (X, K) / S;
            Eg : constant Pair := Tau_G (Tau, Alpha, K, J, T, Ln_T);
         begin
            Weight_Sum := Weight_Sum + Xn * Eg (1);
            Tau_Sum := Tau_Sum + (Xn * Eg (0)) * Eg (1);
         end;
      end loop;
      return [Weight_Sum, Tau_Sum];
   end Column;

   --  Writes S_j into work[j] and C_j into work[n + j].
   procedure Store_Sums
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      T     : Long_Float;
      Ln_T  : Long_Float;
      X     : Real_Array;
      S     : Long_Float;
      Work  : in out Work_Array);
   procedure Store_Sums
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      T     : Long_Float;
      Ln_T  : Long_Float;
      X     : Real_Array;
      S     : Long_Float;
      Work  : in out Work_Array)
   is
      N : constant Natural := X'Length;
   begin
      for J in 0 .. N - 1 loop
         declare
            Sums : constant Pair := Column (Tau, Alpha, T, Ln_T, X, S, J);
         begin
            Work (Work'First + J) := Sums (0);
            Work (Work'First + N + J) := Sums (1);
         end;
      end loop;
   end Store_Sums;

   function Stored (Work : Work_Array; Index : Natural) return Long_Float
   is (if Index < Work'Length then Work (Work'First + Index) else 0.0);

   function Fail_Of (R : Scalar_Result) return Status
   is (R.Fault);

   function Nrtl_Ln_Gamma
     (Tau        : Values.Interaction;
      Alpha      : Real_Array;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is
      N     : constant Natural := Tau.N;
      In_Ok : constant Inputs := Checked (Tau, Alpha, T, X);
   begin
      if not In_Ok.Ok then
         return In_Ok.Fault;
      end if;
      declare
         Wf        : constant Status :=
           Length ("work", Work'Length, Nrtl_Work * N, False);
         Of_Status : constant Status :=
           Length ("out", Out_Values'Length, N, True);
         Ln_T      : constant Long_Float := Wide.Log (In_Ok.T);
      begin
         if Wf.Kind /= Success then
            return Wf;
         elsif Of_Status.Kind /= Success then
            return Of_Status;
         end if;
         Store_Sums (Tau, Alpha, In_Ok.T, Ln_T, X, In_Ok.S, Work);
         for I in 0 .. N - 1 loop
            declare
               Acc : Long_Float := Stored (Work, N + I) / Stored (Work, I);
            begin
               for J in 0 .. N - 1 loop
                  declare
                     Xn  : constant Long_Float := Amount (X, J) / In_Ok.S;
                     Eg  : constant Pair :=
                       Tau_G (Tau, Alpha, I, J, In_Ok.T, Ln_T);
                     Den : constant Long_Float := Stored (Work, J);
                  begin
                     Acc :=
                       Acc
                       + ((Xn * Eg (1)) / Den)
                         * (Eg (0) - Stored (Work, N + J) / Den);
                  end;
               end loop;
               declare
                  R : constant Scalar_Result := Value (Acc);
               begin
                  if not R.Ok then
                     return Fail_Of (R);
                  end if;
                  Out_Values (Out_Values'First + I) := R.Value;
               end;
            end;
         end loop;
      end;
      return Good;
   end Nrtl_Ln_Gamma;

   function Nrtl_Gibbs_Excess
     (Tau : Values.Interaction; Alpha : Real_Array; T : Real; X : Real_Array)
      return Scalar_Result
   is
      In_Ok : constant Inputs := Checked (Tau, Alpha, T, X);
      Acc   : Long_Float := 0.0;
   begin
      if not In_Ok.Ok then
         return (False, In_Ok.Kind, In_Ok.Name, In_Ok.Reason, In_Ok.Fault);
      end if;
      declare
         Ln_T : constant Long_Float := Wide.Log (In_Ok.T);
      begin
         for I in 0 .. X'Length - 1 loop
            declare
               Sums : constant Pair :=
                 Column (Tau, Alpha, In_Ok.T, Ln_T, X, In_Ok.S, I);
               Xn   : constant Long_Float := Amount (X, I) / In_Ok.S;
            begin
               Acc := Acc + (Xn * Sums (1)) / Sums (0);
            end;
         end loop;
      end;
      return Value (Acc);
   end Nrtl_Gibbs_Excess;

   --  (ds, dr) of the Rust closure `derivative` for the fixed column k.
   function Derivative
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      K, J  : Natural;
      T     : Long_Float;
      Ln_T  : Long_Float;
      Work  : Work_Array) return Pair;
   function Derivative
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      K, J  : Natural;
      T     : Long_Float;
      Ln_T  : Long_Float;
      Work  : Work_Array) return Pair
   is
      Eg  : constant Pair := Tau_G (Tau, Alpha, K, J, T, Ln_T);
      Den : constant Long_Float := Stored (Work, J);
      Num : constant Long_Float := Stored (Work, Tau.N + J);
      Ds  : constant Long_Float := Eg (1) - Den;
   begin
      return [Ds, (((Eg (0) * Eg (1)) - Num) - (Num / Den) * Ds) / Den];
   end Derivative;

   --  One entry (i, k) of the derivative matrix, before rounding.
   function Entry_Dn
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      I, K  : Natural;
      Ctx   : Inputs;
      Ln_T  : Long_Float;
      X     : Real_Array;
      Work  : Work_Array) return Long_Float;
   function Entry_Dn
     (Tau   : Values.Interaction;
      Alpha : Real_Array;
      I, K  : Natural;
      Ctx   : Inputs;
      Ln_T  : Long_Float;
      X     : Real_Array;
      Work  : Work_Array) return Long_Float
   is
      N   : constant Natural := Tau.N;
      Acc : Long_Float := Derivative (Tau, Alpha, K, I, Ctx.T, Ln_T, Work) (1);
   begin
      for J in 0 .. X'Length - 1 loop
         declare
            Xn     : constant Long_Float := Amount (X, J) / Ctx.S;
            Eg     : constant Pair := Tau_G (Tau, Alpha, I, J, Ctx.T, Ln_T);
            Den    : constant Long_Float := Stored (Work, J);
            Weight : constant Long_Float := (Xn * Eg (1)) / Den;
            D      : constant Pair :=
              Derivative (Tau, Alpha, K, J, Ctx.T, Ln_T, Work);
            Kron   : constant Long_Float := (if J = K then 1.0 else 0.0);
            Dw     : constant Long_Float :=
              ((Kron - Xn) * Eg (1) - Weight * D (0)) / Den;
         begin
            Acc :=
              Acc
              + (Dw * (Eg (0) - Stored (Work, N + J) / Den) - Weight * D (1));
         end;
      end loop;
      return Acc;
   end Entry_Dn;

   function Nrtl_Ln_Gamma_Dn
     (Tau        : Values.Interaction;
      Alpha      : Real_Array;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is
      N     : constant Natural := Tau.N;
      In_Ok : constant Inputs := Checked (Tau, Alpha, T, X);
   begin
      if not In_Ok.Ok then
         return In_Ok.Fault;
      end if;
      declare
         Wf   : constant Status :=
           Length ("work", Work'Length, Nrtl_Dn_Work * N, False);
         Os   : constant Status :=
           Length ("out", Out_Values'Length, N * N, True);
         Ln_T : constant Long_Float := Wide.Log (In_Ok.T);
      begin
         if Wf.Kind /= Success then
            return Wf;
         elsif Os.Kind /= Success then
            return Os;
         end if;
         Store_Sums (Tau, Alpha, In_Ok.T, Ln_T, X, In_Ok.S, Work);
         for Index in 0 .. N * N - 1 loop
            declare
               R : constant Scalar_Result :=
                 Value
                   (Entry_Dn
                      (Tau,
                       Alpha,
                       Index / N,
                       Index mod N,
                       In_Ok,
                       Ln_T,
                       X,
                       Work));
            begin
               if not R.Ok then
                  return Fail_Of (R);
               end if;
               Out_Values (Out_Values'First + Index) := R.Value;
            end;
         end loop;
      end;
      return Good;
   end Nrtl_Ln_Gamma_Dn;
end Ricemath_Activity.Nrtl;
