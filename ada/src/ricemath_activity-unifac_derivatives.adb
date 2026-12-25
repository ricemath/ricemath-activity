package body Ricemath_Activity.Unifac_Derivatives
  with SPARK_Mode => Off
is
   Gas_Constant : constant Long_Float := 8.314_462_618_153_24;

   function Fail (F : Status) return Scalar_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   --  Checks psi, t, x, work in Rust order; sets the f64 t and sum s.
   function Checked
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Need   : Natural;
      Work   : Work_Array;
      Tk, S  : out Long_Float) return Status;
   function Checked
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Need   : Natural;
      Work   : Work_Array;
      Tk, S  : out Long_Float) return Status
   is
      Pf : constant Status := Length ("psi", Psi.N, Groups.M, True);
      Tr : constant Wide_Result := Support.Positive ("t", T);
      Sr : constant Wide_Result :=
        (if Tr.Ok then Composition ("x", X, Groups.N) else Tr);
      Wf : constant Status := Length ("work", Work'Length, Need, False);
   begin
      Tk := 0.0;
      S := 0.0;
      if Pf.Kind /= Success then
         return Pf;
      elsif not Sr.Ok then
         return Sr.Fault;
      elsif Wf.Kind /= Success then
         return Wf;
      end if;
      Tk := Tr.Value;
      S := Sr.Value;
      return Good;
   end Checked;

   --  One scratch slot, counted from the first entry of Work.
   function Slot (G, Block, K : Natural) return Natural
   is (Block * G + K);

   --  Group state for the amounts of one mixture or component. Amount (K) is
   --  the amount of subgroup K. Writes theta, d and, when Dot, d-dot.
   generic
      with function Amount (K : Natural) return Long_Float;
   procedure Step
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      Work   : in out Work_Array;
      First  : Natural;
      Dot    : Boolean);
   procedure Step
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      Work   : in out Work_Array;
      First  : Natural;
      Dot    : Boolean)
   is
      G    : constant Natural := Groups.R'Length;
      Base : constant Natural := Work'First + First;
      Ln_T : constant Long_Float := Wide.Log (T);
      Den  : Long_Float := 0.0;
      function Q (K : Natural) return Long_Float
      is (Long_Float (Groups.Q (Groups.Q'First + K)));
      function Main (K : Natural) return Natural
      is (Groups.Main (Groups.Main'First + K));
   begin
      for K in 0 .. G - 1 loop
         Den := Den + Q (K) * Amount (K);
      end loop;
      for K in 0 .. G - 1 loop
         Work (Base + K) := (Q (K) * Amount (K)) / Den;
      end loop;
      for K in 0 .. G - 1 loop
         declare
            A, B : Long_Float := 0.0;
         begin
            for M in 0 .. G - 1 loop
               declare
                  P : constant Long_Float :=
                    Work (Base + M)
                    * Wide.Exp (Eval (Psi, Main (M), Main (K), T, Ln_T));
               begin
                  A := A + P;
                  B := B + P * Eval_Dt (Psi, Main (M), Main (K), T);
               end;
            end loop;
            Work (Base + G + K) := A;
            if Dot then
               Work (Base + 2 * G + K) := B;
            end if;
         end;
      end loop;
   end Step;

   --  ln Gamma-dot of subgroup K from the part stored at First.
   function Gamma_Dot
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      Work   : Work_Array;
      First  : Natural;
      K      : Natural) return Long_Float;
   function Gamma_Dot
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      Work   : Work_Array;
      First  : Natural;
      K      : Natural) return Long_Float
   is
      G    : constant Natural := Groups.R'Length;
      Base : constant Natural := Work'First + First;
      Ln_T : constant Long_Float := Wide.Log (T);
      function Main (J : Natural) return Natural
      is (Groups.Main (Groups.Main'First + J));
      Acc  : Long_Float := 0.0;
   begin
      for M in 0 .. G - 1 loop
         declare
            Dm : constant Long_Float := Work (Base + G + M);
            P  : constant Long_Float :=
              Work (Base + M)
              * Wide.Exp (Eval (Psi, Main (K), Main (M), T, Ln_T));
         begin
            Acc :=
              Acc
              + (P
                 * (Eval_Dt (Psi, Main (K), Main (M), T)
                    - Work (Base + 2 * G + M) / Dm))
                / Dm;
         end;
      end loop;
      return
        Long_Float (Groups.Q (Groups.Q'First + K))
        * ((-Work (Base + 2 * G + K) / Work (Base + G + K)) - Acc);
   end Gamma_Dot;

   --  d ln gamma_i/dT of every component, one at a time, in Work (6G ..).
   --  Component I = -1 is the mixture: stores ln Gamma-dot in 6G .. 7G-1.
   function Nu (Groups : Values.Groups; I, K : Natural) return Long_Float
   is (Long_Float (Groups.Nu (Groups.Nu'First + I * Groups.R'Length + K)));

   procedure Mixture_Dot
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      X      : Real_Array;
      S      : Long_Float;
      Work   : in out Work_Array);
   procedure Mixture_Dot
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      X      : Real_Array;
      S      : Long_Float;
      Work   : in out Work_Array)
   is
      G : constant Natural := Groups.R'Length;
      function Amount (K : Natural) return Long_Float;
      function Amount (K : Natural) return Long_Float is
         Acc : Long_Float := 0.0;
      begin
         for J in 0 .. Groups.N - 1 loop
            Acc :=
              Acc + (Long_Float (X (X'First + J)) / S) * Nu (Groups, J, K);
         end loop;
         return Acc;
      end Amount;
      procedure Mix is new Step (Amount);
   begin
      Mix (Groups, Psi, T, Work, 0, True);
      for K in 0 .. G - 1 loop
         Work (Work'First + Slot (G, 6, K)) :=
           Gamma_Dot (Groups, Psi, T, Work, 0, K);
      end loop;
   end Mixture_Dot;

   function Component_Dot
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      I      : Natural;
      Work   : in out Work_Array) return Long_Float;
   function Component_Dot
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      I      : Natural;
      Work   : in out Work_Array) return Long_Float
   is
      G   : constant Natural := Groups.R'Length;
      function Amount (K : Natural) return Long_Float
      is (Nu (Groups, I, K));
      procedure Pure is new Step (Amount);
      Acc : Long_Float := 0.0;
   begin
      Pure (Groups, Psi, T, Work, 3 * G, True);
      for K in 0 .. G - 1 loop
         Acc :=
           Acc
           + Nu (Groups, I, K)
             * (Work (Work'First + Slot (G, 6, K))
                - Gamma_Dot (Groups, Psi, T, Work, 3 * G, K));
      end loop;
      return Acc;
   end Component_Dot;

   function Dt_Value
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      X      : Real_Array;
      S      : Long_Float;
      Work   : in out Work_Array;
      I      : Natural) return Long_Float;
   function Dt_Value
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      X      : Real_Array;
      S      : Long_Float;
      Work   : in out Work_Array;
      I      : Natural) return Long_Float is
   begin
      if I = 0 then
         Mixture_Dot (Groups, Psi, T, X, S, Work);
      end if;
      return Component_Dot (Groups, Psi, T, I, Work);
   end Dt_Value;

   function Ln_Gamma_Dt
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   function Ln_Gamma_Dt
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is
      Tk, S : Long_Float;
      F0    : constant Status :=
        Checked
          (Groups,
           Psi,
           T,
           X,
           Unifac_Dt_Work_Len (Groups.R'Length),
           Work,
           Tk,
           S);
   begin
      if F0.Kind /= Success then
         return F0;
      end if;
      declare
         F : constant Status :=
           Length ("out", Out_Values'Length, Groups.N, True);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      for I in 0 .. Groups.N - 1 loop
         declare
            V : constant Scalar_Result :=
              Value (Dt_Value (Groups, Psi, Tk, X, S, Work, I));
         begin
            if not V.Ok then
               return V.Fault;
            end if;
            Out_Values (Out_Values'First + I) := V.Value;
         end;
      end loop;
      return Good;
   end Ln_Gamma_Dt;

   function Enthalpy
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result;
   function Enthalpy
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result
   is
      Tk, S : Long_Float;
      F     : constant Status :=
        Checked
          (Groups,
           Psi,
           T,
           X,
           Unifac_Dt_Work_Len (Groups.R'Length),
           Work,
           Tk,
           S);
      Acc   : Long_Float := 0.0;
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      for I in 0 .. Groups.N - 1 loop
         declare
            Dv : constant Long_Float :=
              Dt_Value (Groups, Psi, Tk, X, S, Work, I);
            V  : constant Wide_Result := Finite_Value (Dv);
         begin
            if not V.Ok then
               return Fail (V.Fault);
            end if;
            Acc := Acc + (Long_Float (X (X'First + I)) / S) * Dv;
         end;
      end loop;
      return Value (((-Gas_Constant * Tk) * Tk) * Acc);
   end Enthalpy;

   function Unifac_Ln_Gamma_Dt
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is (Ln_Gamma_Dt (Groups, Psi, T, X, Work, Out_Values));

   function Unifac_Excess_Enthalpy
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result
   is (Enthalpy (Groups, Psi, T, X, Work));

   function Dortmund_Ln_Gamma_Dt
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is (Ln_Gamma_Dt (Groups, Psi, T, X, Work, Out_Values));

   function Dortmund_Excess_Enthalpy
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result
   is (Enthalpy (Groups, Psi, T, X, Work));

   ----------------------------------------------------------------------
   --  Composition derivatives.

   type Sizes is record
      Rs, Qs, Ws : Long_Float := 0.0;
   end record;

   type Pair is record
      R, Q : Long_Float := 0.0;
   end record;

   function Size_Pair (Groups : Values.Groups; I : Natural) return Pair;
   function Size_Pair (Groups : Values.Groups; I : Natural) return Pair is
      Result : Pair;
   begin
      for K in 0 .. Groups.R'Length - 1 loop
         Result.R :=
           Result.R
           + Nu (Groups, I, K) * Long_Float (Groups.R (Groups.R'First + K));
         Result.Q :=
           Result.Q
           + Nu (Groups, I, K) * Long_Float (Groups.Q (Groups.Q'First + K));
      end loop;
      return Result;
   end Size_Pair;

   function Size_Sums
     (Groups : Values.Groups; X : Real_Array; S : Long_Float) return Sizes;
   function Size_Sums
     (Groups : Values.Groups; X : Real_Array; S : Long_Float) return Sizes
   is
      Z : Sizes;
   begin
      for J in 0 .. Groups.N - 1 loop
         declare
            Xn : constant Long_Float := Long_Float (X (X'First + J)) / S;
            P  : constant Pair := Size_Pair (Groups, J);
         begin
            Z.Rs := Z.Rs + Xn * P.R;
            Z.Qs := Z.Qs + Xn * P.Q;
            Z.Ws := Z.Ws + Xn * Wide.Exp (0.75 * Wide.Log (P.R));
         end;
      end loop;
      return Z;
   end Size_Sums;

   function Comb_Dn
     (Groups : Values.Groups; Z : Sizes; Dortmund : Boolean; I, J : Natural)
      return Long_Float;
   function Comb_Dn
     (Groups : Values.Groups; Z : Sizes; Dortmund : Boolean; I, J : Natural)
      return Long_Float
   is
      Pi     : constant Pair := Size_Pair (Groups, I);
      Pj     : constant Pair := Size_Pair (Groups, J);
      Dr     : constant Long_Float := Pj.R - Z.Rs;
      Dq     : constant Long_Float := Pj.Q - Z.Qs;
      V      : constant Long_Float := Pi.R / Z.Rs;
      U      : constant Long_Float := V / (Pi.Q / Z.Qs);
      Du     : constant Long_Float := U * (Dq / Z.Qs - Dr / Z.Rs);
      Second : constant Long_Float := (5.0 * Pi.Q) * ((1.0 / U - 1.0) * Du);
      First  : Long_Float;
   begin
      if Dortmund then
         declare
            W  : constant Long_Float :=
              Wide.Exp (0.75 * Wide.Log (Pi.R)) / Z.Ws;
            Dw : constant Long_Float :=
              -W * ((Wide.Exp (0.75 * Wide.Log (Pj.R)) - Z.Ws) / Z.Ws);
         begin
            First := (1.0 / W - 1.0) * Dw;
         end;
      else
         First := (1.0 / V - 1.0) * (-V * (Dr / Z.Rs));
      end if;
      return First - Second;
   end Comb_Dn;

   --  Writes theta, d, nbar in Work (0 .. 3G-1) for the mixture.
   procedure Dn_State
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      X      : Real_Array;
      S      : Long_Float;
      Work   : in out Work_Array);
   procedure Dn_State
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      X      : Real_Array;
      S      : Long_Float;
      Work   : in out Work_Array)
   is
      G    : constant Natural := Groups.R'Length;
      B    : constant Natural := Work'First;
      Ln_T : constant Long_Float := Wide.Log (T);
      Den  : Long_Float := 0.0;
   begin
      for K in 0 .. G - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for J in 0 .. Groups.N - 1 loop
               Acc :=
                 Acc + (Long_Float (X (X'First + J)) / S) * Nu (Groups, J, K);
            end loop;
            Work (B + Slot (G, 2, K)) := Acc;
            Den := Den + Long_Float (Groups.Q (Groups.Q'First + K)) * Acc;
         end;
      end loop;
      for K in 0 .. G - 1 loop
         Work (B + K) :=
           (Long_Float (Groups.Q (Groups.Q'First + K))
            * Work (B + Slot (G, 2, K)))
           / Den;
      end loop;
      for K in 0 .. G - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for M in 0 .. G - 1 loop
               Acc :=
                 Acc
                 + Work (B + M)
                   * Wide.Exp
                       (Eval
                          (Psi,
                           Groups.Main (Groups.Main'First + M),
                           Groups.Main (Groups.Main'First + K),
                           T,
                           Ln_T));
            end loop;
            Work (B + G + K) := Acc;
         end;
      end loop;
   end Dn_State;

   --  The residual sum of subgroup K for the added component J, in Work
   --  (5G + K); uses theta, d, nbar from Dn_State.
   procedure Dn_Column
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      J      : Natural;
      Work   : in out Work_Array);
   procedure Dn_Column
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      J      : Natural;
      Work   : in out Work_Array)
   is
      G     : constant Natural := Groups.R'Length;
      B     : constant Natural := Work'First;
      Ln_T  : constant Long_Float := Wide.Log (T);
      Den   : Long_Float := 0.0;
      Sum_Q : Long_Float := 0.0;
      function Q (K : Natural) return Long_Float
      is (Long_Float (Groups.Q (Groups.Q'First + K)));
      function Main (K : Natural) return Natural
      is (Groups.Main (Groups.Main'First + K));
      function Nbar (K : Natural) return Long_Float
      is (Work (B + Slot (G, 2, K)));
      function Psi_Exp (I, K : Natural) return Long_Float
      is (Wide.Exp (Eval (Psi, Main (I), Main (K), T, Ln_T)));
   begin
      for K in 0 .. G - 1 loop
         Den := Den + Q (K) * Nbar (K);
         Sum_Q := Sum_Q + Q (K) * (Nu (Groups, J, K) - Nbar (K));
      end loop;
      for K in 0 .. G - 1 loop
         Work (B + Slot (G, 3, K)) :=
           (Q (K) * (Nu (Groups, J, K) - Nbar (K)) - Work (B + K) * Sum_Q)
           / Den;
      end loop;
      for K in 0 .. G - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for M in 0 .. G - 1 loop
               Acc := Acc + Work (B + Slot (G, 3, M)) * Psi_Exp (M, K);
            end loop;
            Work (B + Slot (G, 4, K)) := Acc;
         end;
      end loop;
      for K in 0 .. G - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for M in 0 .. G - 1 loop
               declare
                  P  : constant Long_Float := Psi_Exp (K, M);
                  Dm : constant Long_Float := Work (B + G + M);
               begin
                  Acc :=
                    Acc
                    + (Work (B + Slot (G, 3, M)) * P) / Dm
                    - ((Work (B + M) * P) * Work (B + Slot (G, 4, M)))
                      / (Dm * Dm);
               end;
            end loop;
            Work (B + Slot (G, 5, K)) :=
              Q (K) * ((-Work (B + Slot (G, 4, K)) / Work (B + G + K)) - Acc);
         end;
      end loop;
   end Dn_Column;

   function Dn_Run
     (Dortmund   : Boolean;
      Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   function Dn_Run
     (Dortmund   : Boolean;
      Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is
      G     : constant Natural := Groups.R'Length;
      N     : constant Natural := Groups.N;
      Tk, S : Long_Float;
      F0    : constant Status :=
        Checked (Groups, Psi, T, X, Unifac_Dn_Work_Len (G), Work, Tk, S);
   begin
      if F0.Kind /= Success then
         return F0;
      end if;
      declare
         F : constant Status := Length ("out", Out_Values'Length, N * N, True);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      declare
         Z : constant Sizes := Size_Sums (Groups, X, S);
      begin
         Dn_State (Groups, Psi, Tk, X, S, Work);
         for J in 0 .. N - 1 loop
            Dn_Column (Groups, Psi, Tk, J, Work);
            for I in 0 .. N - 1 loop
               declare
                  Acc : Long_Float := Comb_Dn (Groups, Z, Dortmund, I, J);
               begin
                  for K in 0 .. G - 1 loop
                     Acc :=
                       Acc
                       + Nu (Groups, I, K)
                         * Work (Work'First + Slot (G, 5, K));
                  end loop;
                  declare
                     V : constant Scalar_Result := Value (Acc);
                  begin
                     if not V.Ok then
                        return V.Fault;
                     end if;
                     Out_Values (Out_Values'First + I * N + J) := V.Value;
                  end;
               end;
            end loop;
         end loop;
      end;
      return Good;
   end Dn_Run;

   function Unifac_Ln_Gamma_Dn
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is (Dn_Run (False, Groups, Psi, T, X, Work, Out_Values));

   function Dortmund_Ln_Gamma_Dn
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is (Dn_Run (True, Groups, Psi, T, X, Work, Out_Values));
end Ricemath_Activity.Unifac_Derivatives;
