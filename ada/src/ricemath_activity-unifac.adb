with Ricemath_Activity.Unifac_Support;

package body Ricemath_Activity.Unifac
  with SPARK_Mode => Off
is
   package Sup is new Unifac_Support (Real, Support);

   type Model is (Original, Dortmund);

   type Pair is record
      R, Q : Long_Float := 0.0;
   end record;

   type Sums is record
      Rs, Qs, Ws : Long_Float := 0.0;
   end record;

   function Sizes (G : Values.Groups; I : Natural) return Pair;
   function Totals (G : Values.Groups; X : Real_Array; S : Long_Float)
     return Sums;
   function Combinatorial
     (M : Model; G : Values.Groups; I : Natural; Tot : Sums) return Long_Float;
   function Check
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : Work_Array;
      Tk     : out Long_Float;
      S      : out Long_Float) return Status;
   function Ln_Gamma
     (M          : Model;
      Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status;
   function Gibbs
     (M      : Model;
      Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result;

   --  Size r_i and q_i of component I from its whole subgroup counts.
   function Sizes (G : Values.Groups; I : Natural) return Pair is
      Width  : constant Natural := G.R.all'Length;
      Result : Pair;
   begin
      for K in 0 .. Width - 1 loop
         declare
            Nu : constant Long_Float :=
              Long_Float (G.Nu.all (G.Nu.all'First + I * Width + K));
            Rk : constant Long_Float :=
              Long_Float (G.R.all (G.R.all'First + K));
            Qk : constant Long_Float :=
              Long_Float (G.Q.all (G.Q.all'First + K));
         begin
            Result.R := Result.R + Nu * Rk;
            Result.Q := Result.Q + Nu * Qk;
         end;
      end loop;
      return Result;
   end Sizes;

   --  Mole-weighted sums over all components, normalized by S.
   function Totals (G : Values.Groups; X : Real_Array; S : Long_Float)
     return Sums
   is
      Result : Sums;
   begin
      for J in 0 .. G.N - 1 loop
         declare
            Xn : constant Long_Float := Long_Float (X (X'First + J)) / S;
            P  : constant Pair := Sizes (G, J);
         begin
            Result.Rs := Result.Rs + Xn * P.R;
            Result.Qs := Result.Qs + Xn * P.Q;
            Result.Ws :=
              Result.Ws + Xn * Wide.Exp (0.75 * Wide.Log (P.R));
         end;
      end loop;
      return Result;
   end Totals;

   --  Combinatorial ln gamma_i of the model.
   function Combinatorial
     (M : Model; G : Values.Groups; I : Natural; Tot : Sums) return Long_Float
   is
      P : constant Pair := Sizes (G, I);
      V : constant Long_Float := P.R / Tot.Rs;
      F : constant Long_Float := P.Q / Tot.Qs;
      W : constant Long_Float :=
        (if M = Original
         then V
         else Wide.Exp (0.75 * Wide.Log (P.R)) / Tot.Ws);
   begin
      return
        ((1.0 - W) + Wide.Log (W))
        - (5.0 * P.Q) * ((1.0 - V / F) + Wide.Log (V / F));
   end Combinatorial;

   --  Checks in Rust order: psi, t, x, work. Sets the f64 t and sum s.
   function Check
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : Work_Array;
      Tk     : out Long_Float;
      S      : out Long_Float) return Status
   is
      Tr   : constant Wide_Result := Support.Positive ("t", T);
      Need : constant Natural :=
        Sup.Unifac_Work_Len (Groups.N, Groups.R.all'Length);
      Psi_Fault : constant Status := Length ("psi", Psi.N, Groups.M, True);
      Work_Fault : constant Status :=
        Length ("work", Work'Length, Need, False);
   begin
      Tk := 0.0;
      S := 0.0;
      if Psi_Fault.Kind /= Success then
         return Psi_Fault;
      elsif not Tr.Ok then
         return Tr.Fault;
      end if;
      declare
         Sr : constant Wide_Result := Composition ("x", X, Groups.N);
      begin
         if not Sr.Ok then
            return Sr.Fault;
         elsif Work_Fault.Kind /= Success then
            return Work_Fault;
         end if;
         Tk := Tr.Value;
         S := Sr.Value;
      end;
      return Good;
   end Check;

   function Ln_Gamma
     (M          : Model;
      Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is
      Tk, S : Long_Float;
      F     : constant Status := Check (Groups, Psi, T, X, Work, Tk, S);
      Width : constant Natural := Groups.R.all'Length;
      Tot   : Sums;
   begin
      if F.Kind /= Success then
         return F;
      end if;
      declare
         Out_Fault : constant Status :=
           Length ("out", Out_Values'Length, Groups.N, True);
      begin
         if Out_Fault.Kind /= Success then
            return Out_Fault;
         end if;
      end;
      Sup.Residual (Groups, Psi, Tk, X, S, Work);
      Tot := Totals (Groups, X, S);
      for I in 0 .. Groups.N - 1 loop
         declare
            V : constant Scalar_Result :=
              Value
                (Combinatorial (M, Groups, I, Tot)
                 + Work (Work'First + 3 * Width + I));
         begin
            if not V.Ok then
               return V.Fault;
            end if;
            Out_Values (Out_Values'First + I) := V.Value;
         end;
      end loop;
      return Good;
   end Ln_Gamma;

   function Gibbs
     (M      : Model;
      Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result
   is
      Tk, S : Long_Float;
      F     : constant Status := Check (Groups, Psi, T, X, Work, Tk, S);
      Width : constant Natural := Groups.R.all'Length;
      Tot   : Sums;
      Acc   : Long_Float := 0.0;
   begin
      if F.Kind /= Success then
         return (False, F.Kind, F.Name_Length, F.Reason_Length, F);
      end if;
      Sup.Residual (Groups, Psi, Tk, X, S, Work);
      Tot := Totals (Groups, X, S);
      for I in 0 .. Groups.N - 1 loop
         Acc :=
           Acc
           + (Long_Float (X (X'First + I)) / S)
             * (Combinatorial (M, Groups, I, Tot)
                + Work (Work'First + 3 * Width + I));
      end loop;
      return Value (Acc);
   end Gibbs;

   function Unifac_Ln_Gamma
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is (Ln_Gamma (Original, Groups, Psi, T, X, Work, Out_Values));

   function Unifac_Gibbs_Excess
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result
   is (Gibbs (Original, Groups, Psi, T, X, Work));

   function Dortmund_Ln_Gamma
     (Groups     : Values.Groups;
      Psi        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is (Ln_Gamma (Dortmund, Groups, Psi, T, X, Work, Out_Values));

   function Dortmund_Gibbs_Excess
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Real;
      X      : Real_Array;
      Work   : in out Work_Array) return Scalar_Result
   is (Gibbs (Dortmund, Groups, Psi, T, X, Work));

end Ricemath_Activity.Unifac;
