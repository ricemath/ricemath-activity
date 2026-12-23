package body Ricemath_Activity.Temperature
  with SPARK_Mode => Off
is
   Gas_Constant : constant Long_Float := 8.314_462_618_153_24;

   type Terms is record
      T, Ln_T, S : Long_Float := 0.0;
   end record;

   function Amount (A : Real_Array; I : Natural) return Long_Float
   is (if I < A'Length then Long_Float (A (A'First + I)) else 0.0);

   function Stored (W : Work_Array; I : Natural) return Long_Float
   is (if I < W'Length then W (W'First + I) else 0.0);

   function Fail (F : Status) return Scalar_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   --  Checks t, then x.
   function Checked_Tx
     (T : Real; X : Real_Array; N : Natural; U : out Terms) return Status;
   function Checked_Tx
     (T : Real; X : Real_Array; N : Natural; U : out Terms) return Status
   is
      Tr : constant Wide_Result := Support.Positive ("t", T);
      Sr : constant Wide_Result :=
        (if Tr.Ok then Composition ("x", X, N) else Tr);
   begin
      U := (others => 0.0);
      if not Sr.Ok then
         return Sr.Fault;
      end if;
      U.T := Tr.Value;
      U.Ln_T := Wide.Log (U.T);
      U.S := Sr.Value;
      return Good;
   end Checked_Tx;

   --  Work (at least Need) then, when Out_Len >= 0, out (exactly N).
   function Checked_Slices
     (Work_Len, Need, N : Natural; Out_Len : Integer) return Status;
   function Checked_Slices
     (Work_Len, Need, N : Natural; Out_Len : Integer) return Status
   is
      Wf : constant Status := Length ("work", Work_Len, Need, False);
   begin
      if Wf.Kind /= Success or else Out_Len < 0 then
         return Wf;
      end if;
      return Length ("out", Out_Len, N, True);
   end Checked_Slices;

   --  Molar enthalpy from the weighted sum of d ln gamma / dt.
   function Enthalpy_Value (T, Acc : Long_Float) return Scalar_Result
   is (Value (((-Gas_Constant * T) * T) * Acc));

   --  Wilson. Work (0 .. n-1) = S_i; Work (n .. 2n-1) = S_dot_i.
   procedure Wilson_Sums
     (Tau  : Values.Interaction;
      U    : Terms;
      X    : Real_Array;
      Work : in out Work_Array);
   procedure Wilson_Sums
     (Tau  : Values.Interaction;
      U    : Terms;
      X    : Real_Array;
      Work : in out Work_Array)
   is
      N : constant Natural := Tau.N;
   begin
      for I in 0 .. N - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for J in 0 .. N - 1 loop
               Acc :=
                 Acc
                 + (Amount (X, J) / U.S)
                   * Wide.Exp (Eval (Tau, I, J, U.T, U.Ln_T));
            end loop;
            Work (Work'First + I) := Acc;
         end;
      end loop;
      for I in 0 .. N - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for J in 0 .. N - 1 loop
               Acc :=
                 Acc
                 + ((Amount (X, J) / U.S)
                    * Wide.Exp (Eval (Tau, I, J, U.T, U.Ln_T)))
                   * Eval_Dt (Tau, I, J, U.T);
            end loop;
            Work (Work'First + N + I) := Acc;
         end;
      end loop;
   end Wilson_Sums;

   function Wilson_Dot
     (Tau  : Values.Interaction;
      U    : Terms;
      X    : Real_Array;
      Work : Work_Array;
      I    : Natural) return Long_Float;
   function Wilson_Dot
     (Tau  : Values.Interaction;
      U    : Terms;
      X    : Real_Array;
      Work : Work_Array;
      I    : Natural) return Long_Float
   is
      N   : constant Natural := Tau.N;
      Acc : Long_Float := -Stored (Work, N + I) / Stored (Work, I);
   begin
      for J in 0 .. N - 1 loop
         declare
            Weight : constant Long_Float :=
              (Amount (X, J) / U.S)
              * Wide.Exp (Eval (Tau, J, I, U.T, U.Ln_T))
              / Stored (Work, J);
         begin
            Acc :=
              Acc
              - Weight
                * (Eval_Dt (Tau, J, I, U.T)
                   - Stored (Work, N + J) / Stored (Work, J));
         end;
      end loop;
      return Acc;
   end Wilson_Dot;

   function Wilson_Prepare
     (Tau     : Values.Interaction;
      T       : Real;
      X       : Real_Array;
      Work    : in out Work_Array;
      Out_Len : Integer;
      U       : out Terms) return Status;
   function Wilson_Prepare
     (Tau     : Values.Interaction;
      T       : Real;
      X       : Real_Array;
      Work    : in out Work_Array;
      Out_Len : Integer;
      U       : out Terms) return Status
   is
      F  : constant Status := Checked_Tx (T, X, Tau.N, U);
      Sf : constant Status :=
        (if F.Kind = Success
         then
           Checked_Slices
             (Work'Length, Wilson_Temperature_Work * Tau.N, Tau.N, Out_Len)
         else F);
   begin
      if Sf.Kind /= Success then
         return Sf;
      end if;
      Wilson_Sums (Tau, U, X, Work);
      return Good;
   end Wilson_Prepare;

   function Wilson_Ln_Gamma_Dt
     (Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is
      U : Terms;
      F : constant Status :=
        Wilson_Prepare (Tau, T, X, Work, Out_Values'Length, U);
   begin
      if F.Kind /= Success then
         return F;
      end if;
      for I in 0 .. Tau.N - 1 loop
         declare
            V : constant Scalar_Result :=
              Value (Wilson_Dot (Tau, U, X, Work, I));
         begin
            if not V.Ok then
               return V.Fault;
            end if;
            Out_Values (Out_Values'First + I) := V.Value;
         end;
      end loop;
      return Good;
   end Wilson_Ln_Gamma_Dt;

   function Wilson_Excess_Enthalpy
     (Tau  : Values.Interaction;
      T    : Real;
      X    : Real_Array;
      Work : in out Work_Array) return Scalar_Result
   is
      U   : Terms;
      F   : constant Status := Wilson_Prepare (Tau, T, X, Work, -1, U);
      Acc : Long_Float := 0.0;
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      for I in 0 .. Tau.N - 1 loop
         declare
            D : constant Wide_Result :=
              Finite_Value (Wilson_Dot (Tau, U, X, Work, I));
         begin
            if not D.Ok then
               return Fail (D.Fault);
            end if;
            Acc := Acc + (Amount (X, I) / U.S) * D.Value;
         end;
      end loop;
      return Enthalpy_Value (U.T, Acc);
   end Wilson_Excess_Enthalpy;

   --  NRTL.
   type Pair is record
      E, De, G, Dg : Long_Float;
   end record;

   function Nrtl_Pair
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      U               : Terms;
      I, J            : Natural) return Pair;
   function Nrtl_Pair
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      U               : Terms;
      I, J            : Natural) return Pair
   is
      E : constant Long_Float := Eval (Tau, I, J, U.T, U.Ln_T);
      D : constant Long_Float := Eval_Dt (Tau, I, J, U.T);
      K : constant Natural := I * Tau.N + J;
      A : constant Long_Float := Amount (Alpha, K);
      B : constant Long_Float := Amount (Alpha_Dt, K);
      G : constant Long_Float := Wide.Exp (-A * E);
   begin
      return (E, D, G, -G * (B * E + A * D));
   end Nrtl_Pair;

   procedure Nrtl_Sums
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      U               : Terms;
      X               : Real_Array;
      Work            : in out Work_Array);
   procedure Nrtl_Sums
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      U               : Terms;
      X               : Real_Array;
      Work            : in out Work_Array) is
   begin
      for J in 0 .. Tau.N - 1 loop
         declare
            Den, Num, Dd, Dc : Long_Float := 0.0;
         begin
            for K in 0 .. Tau.N - 1 loop
               declare
                  P  : constant Pair :=
                    Nrtl_Pair (Tau, Alpha, Alpha_Dt, U, K, J);
                  Xn : constant Long_Float := Amount (X, K) / U.S;
               begin
                  Den := Den + Xn * P.G;
                  Num := Num + (Xn * P.E) * P.G;
                  Dd := Dd + Xn * P.Dg;
                  Dc := Dc + Xn * (P.De * P.G + P.E * P.Dg);
               end;
            end loop;
            Work (Work'First + 4 * J) := Den;
            Work (Work'First + 4 * J + 1) := Num;
            Work (Work'First + 4 * J + 2) := Dd;
            Work (Work'First + 4 * J + 3) := Dc;
         end;
      end loop;
   end Nrtl_Sums;

   --  E is r_j and De its derivative; G and Dg are not used (0).
   function Ratio (Work : Work_Array; J : Natural) return Pair;
   function Ratio (Work : Work_Array; J : Natural) return Pair is
      Den : constant Long_Float := Stored (Work, 4 * J);
      R   : constant Long_Float := Stored (Work, 4 * J + 1) / Den;
   begin
      return
        (R,
         (Stored (Work, 4 * J + 3) - R * Stored (Work, 4 * J + 2)) / Den,
         0.0,
         0.0);
   end Ratio;

   function Nrtl_Dot
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      U               : Terms;
      X               : Real_Array;
      Work            : Work_Array;
      I               : Natural) return Long_Float;
   function Nrtl_Dot
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      U               : Terms;
      X               : Real_Array;
      Work            : Work_Array;
      I               : Natural) return Long_Float
   is
      Acc : Long_Float := Ratio (Work, I).De;
   begin
      for J in 0 .. Tau.N - 1 loop
         declare
            P   : constant Pair := Nrtl_Pair (Tau, Alpha, Alpha_Dt, U, I, J);
            Den : constant Long_Float := Stored (Work, 4 * J);
            Xj  : constant Long_Float := Amount (X, J) / U.S;
            W   : constant Long_Float := Xj * P.G / Den;
            Dw  : constant Long_Float :=
              (Xj * P.Dg - W * Stored (Work, 4 * J + 2)) / Den;
            Rj  : constant Pair := Ratio (Work, J);
         begin
            Acc := Acc + (Dw * (P.E - Rj.E) + W * (P.De - Rj.De));
         end;
      end loop;
      return Acc;
   end Nrtl_Dot;

   function Nrtl_Prepare
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      T               : Real;
      X               : Real_Array;
      Work            : in out Work_Array;
      Out_Len         : Integer;
      U               : out Terms) return Status;
   function Nrtl_Prepare
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      T               : Real;
      X               : Real_Array;
      Work            : in out Work_Array;
      Out_Len         : Integer;
      U               : out Terms) return Status
   is
      N  : constant Natural := Tau.N;
      Fa : constant Status := Length ("alpha", Alpha'Length, N * N, True);
      Fd : constant Status :=
        Length ("alpha_dt", Alpha_Dt'Length, N * N, True);
   begin
      U := (others => 0.0);
      if Fa.Kind /= Success then
         return Fa;
      end if;
      for V of Alpha loop
         declare
            C : constant Wide_Result := Non_Negative ("alpha", V);
         begin
            if not C.Ok then
               return C.Fault;
            end if;
         end;
      end loop;
      if Fd.Kind /= Success then
         return Fd;
      end if;
      for V of Alpha_Dt loop
         if not Wide.Is_Finite (Long_Float (V)) then
            return Invalid ("alpha_dt", "must be finite");
         end if;
      end loop;
      declare
         F  : constant Status := Checked_Tx (T, X, N, U);
         Sf : constant Status :=
           (if F.Kind = Success
            then
              Checked_Slices
                (Work'Length, Nrtl_Temperature_Work * N, N, Out_Len)
            else F);
      begin
         if Sf.Kind /= Success then
            return Sf;
         end if;
      end;
      Nrtl_Sums (Tau, Alpha, Alpha_Dt, U, X, Work);
      return Good;
   end Nrtl_Prepare;

   function Nrtl_Ln_Gamma_Dt
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      T               : Real;
      X               : Real_Array;
      Work            : in out Work_Array;
      Out_Values      : in out Real_Array) return Status
   is
      U : Terms;
      F : constant Status :=
        Nrtl_Prepare (Tau, Alpha, Alpha_Dt, T, X, Work, Out_Values'Length, U);
   begin
      if F.Kind /= Success then
         return F;
      end if;
      for I in 0 .. Tau.N - 1 loop
         declare
            V : constant Scalar_Result :=
              Value (Nrtl_Dot (Tau, Alpha, Alpha_Dt, U, X, Work, I));
         begin
            if not V.Ok then
               return V.Fault;
            end if;
            Out_Values (Out_Values'First + I) := V.Value;
         end;
      end loop;
      return Good;
   end Nrtl_Ln_Gamma_Dt;

   function Nrtl_Excess_Enthalpy
     (Tau             : Values.Interaction;
      Alpha, Alpha_Dt : Real_Array;
      T               : Real;
      X               : Real_Array;
      Work            : in out Work_Array) return Scalar_Result
   is
      U   : Terms;
      F   : constant Status :=
        Nrtl_Prepare (Tau, Alpha, Alpha_Dt, T, X, Work, -1, U);
      Acc : Long_Float := 0.0;
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      for I in 0 .. Tau.N - 1 loop
         declare
            D : constant Wide_Result :=
              Finite_Value (Nrtl_Dot (Tau, Alpha, Alpha_Dt, U, X, Work, I));
         begin
            if not D.Ok then
               return Fail (D.Fault);
            end if;
            Acc := Acc + (Amount (X, I) / U.S) * D.Value;
         end;
      end loop;
      return Enthalpy_Value (U.T, Acc);
   end Nrtl_Excess_Enthalpy;

   --  UNIQUAC. Work (2i) = S_i; Work (2i+1) = S_dot_i.
   type Uniquac_Terms is record
      Base : Terms;
      Qbar : Long_Float := 0.0;
   end record;

   function Theta
     (Q, X : Real_Array; U : Uniquac_Terms; J : Natural) return Long_Float
   is ((Amount (X, J) / U.Base.S) * Amount (Q, J) / U.Qbar);

   procedure Uniquac_Sums
     (Q, X : Real_Array;
      Tau  : Values.Interaction;
      U    : Uniquac_Terms;
      Work : in out Work_Array);
   procedure Uniquac_Sums
     (Q, X : Real_Array;
      Tau  : Values.Interaction;
      U    : Uniquac_Terms;
      Work : in out Work_Array) is
   begin
      for I in 0 .. Tau.N - 1 loop
         declare
            Den, Dd : Long_Float := 0.0;
         begin
            for J in 0 .. Tau.N - 1 loop
               declare
                  W : constant Long_Float :=
                    Theta (Q, X, U, J)
                    * Wide.Exp (Eval (Tau, J, I, U.Base.T, U.Base.Ln_T));
               begin
                  Den := Den + W;
                  Dd := Dd + W * Eval_Dt (Tau, J, I, U.Base.T);
               end;
            end loop;
            Work (Work'First + 2 * I) := Den;
            Work (Work'First + 2 * I + 1) := Dd;
         end;
      end loop;
   end Uniquac_Sums;

   function Uniquac_Dot
     (Q, X : Real_Array;
      Tau  : Values.Interaction;
      U    : Uniquac_Terms;
      Work : Work_Array;
      I    : Natural) return Long_Float;
   function Uniquac_Dot
     (Q, X : Real_Array;
      Tau  : Values.Interaction;
      U    : Uniquac_Terms;
      Work : Work_Array;
      I    : Natural) return Long_Float
   is
      Acc : Long_Float := Stored (Work, 2 * I + 1) / Stored (Work, 2 * I);
   begin
      for J in 0 .. Tau.N - 1 loop
         declare
            W : constant Long_Float :=
              Theta (Q, X, U, J)
              * Wide.Exp (Eval (Tau, I, J, U.Base.T, U.Base.Ln_T))
              / Stored (Work, 2 * J);
         begin
            Acc :=
              Acc
              + W
                * (Eval_Dt (Tau, I, J, U.Base.T)
                   - Stored (Work, 2 * J + 1) / Stored (Work, 2 * J));
         end;
      end loop;
      return -Amount (Q, I) * Acc;
   end Uniquac_Dot;

   function Uniquac_Prepare
     (R, Q    : Real_Array;
      Tau     : Values.Interaction;
      T       : Real;
      X       : Real_Array;
      Work    : in out Work_Array;
      Out_Len : Integer;
      U       : out Uniquac_Terms) return Status;
   function Uniquac_Prepare
     (R, Q    : Real_Array;
      Tau     : Values.Interaction;
      T       : Real;
      X       : Real_Array;
      Work    : in out Work_Array;
      Out_Len : Integer;
      U       : out Uniquac_Terms) return Status
   is
      N : constant Natural := Tau.N;
   begin
      U := (others => <>);
      for P in 1 .. 2 loop
         declare
            Name : constant String := (if P = 1 then "r" else "q");
            A    : constant Real_Array := (if P = 1 then R else Q);
            F    : constant Status := Length (Name, A'Length, N, True);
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
         end;
      end loop;
      declare
         F  : constant Status := Checked_Tx (T, X, N, U.Base);
         Sf : constant Status :=
           (if F.Kind = Success
            then
              Checked_Slices
                (Work'Length, Uniquac_Temperature_Work * N, N, Out_Len)
            else F);
      begin
         if Sf.Kind /= Success then
            return Sf;
         end if;
      end;
      for I in 0 .. N - 1 loop
         U.Qbar := U.Qbar + (Amount (X, I) / U.Base.S) * Amount (Q, I);
      end loop;
      Uniquac_Sums (Q, X, Tau, U, Work);
      return Good;
   end Uniquac_Prepare;

   function Uniquac_Ln_Gamma_Dt
     (R, Q       : Real_Array;
      Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is
      U : Uniquac_Terms;
      F : constant Status :=
        Uniquac_Prepare (R, Q, Tau, T, X, Work, Out_Values'Length, U);
   begin
      if F.Kind /= Success then
         return F;
      end if;
      for I in 0 .. Tau.N - 1 loop
         declare
            V : constant Scalar_Result :=
              Value (Uniquac_Dot (Q, X, Tau, U, Work, I));
         begin
            if not V.Ok then
               return V.Fault;
            end if;
            Out_Values (Out_Values'First + I) := V.Value;
         end;
      end loop;
      return Good;
   end Uniquac_Ln_Gamma_Dt;

   function Uniquac_Excess_Enthalpy
     (R, Q : Real_Array;
      Tau  : Values.Interaction;
      T    : Real;
      X    : Real_Array;
      Work : in out Work_Array) return Scalar_Result
   is
      U   : Uniquac_Terms;
      F   : constant Status := Uniquac_Prepare (R, Q, Tau, T, X, Work, -1, U);
      Acc : Long_Float := 0.0;
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      for I in 0 .. Tau.N - 1 loop
         declare
            D : constant Wide_Result :=
              Finite_Value (Uniquac_Dot (Q, X, Tau, U, Work, I));
         begin
            if not D.Ok then
               return Fail (D.Fault);
            end if;
            Acc := Acc + (Amount (X, I) / U.Base.S) * D.Value;
         end;
      end loop;
      return Enthalpy_Value (U.Base.T, Acc);
   end Uniquac_Excess_Enthalpy;
end Ricemath_Activity.Temperature;
