package body Ricemath_Activity.Wilson
  with SPARK_Mode => Off
is
   subtype Table_Type is Values.Interaction;
   type Terms is record
      T, Ln_T, S : Long_Float := 0.0;
   end record;

   function Amount (A : Real_Array; I : Natural) return Long_Float
   is (Long_Float (A (A'First + I)));

   function Fail (F : Status) return Scalar_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   --  Checks t, then x. The fault is in U.Fault when Ok is False.
   function Checked
     (Tau : Table_Type; T : Real; X : Real_Array; U : out Terms) return Status;
   function Checked
     (Tau : Table_Type; T : Real; X : Real_Array; U : out Terms) return Status
   is
      Tr : constant Wide_Result := Support.Positive ("t", T);
      Sr : constant Wide_Result :=
        (if Tr.Ok then Composition ("x", X, Tau.N) else Tr);
   begin
      U := (others => 0.0);
      if not Sr.Ok then
         return Sr.Fault;
      end if;
      U.T := Tr.Value;
      U.Ln_T := Wide.Log (U.T);
      U.S := Sr.Value;
      return Good;
   end Checked;

   --  xn_j * Lambda_ij
   function Weight
     (Tau : Table_Type; U : Terms; X : Real_Array; I, J : Natural)
      return Long_Float
   is ((Amount (X, J) / U.S) * Wide.Exp (Eval (Tau, I, J, U.T, U.Ln_T)));

   function Wilson_Ln_Gamma
     (Tau        : Values.Interaction;
      T          : Real;
      X          : Real_Array;
      Work       : in out Work_Array;
      Out_Values : in out Real_Array) return Status
   is
      N : constant Natural := Tau.N;
      U : Terms;
      F : constant Status := Checked (Tau, T, X, U);
   begin
      if F.Kind /= Success then
         return F;
      end if;
      declare
         Wf  : constant Status :=
           Length ("work", Work'Length, Wilson_Work * N, False);
         Ofs : constant Status :=
           (if Wf.Kind = Success
            then Length ("out", Out_Values'Length, N, True)
            else Wf);
      begin
         if Ofs.Kind /= Success then
            return Ofs;
         end if;
      end;
      for I in 0 .. N - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for J in 0 .. N - 1 loop
               Acc := Acc + Weight (Tau, U, X, I, J);
            end loop;
            Work (Work'First + I) := Acc;
         end;
      end loop;
      for I in 0 .. N - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for K in 0 .. N - 1 loop
               Acc :=
                 Acc
                 + ((Amount (X, K) / U.S)
                    * Wide.Exp (Eval (Tau, K, I, U.T, U.Ln_T)))
                   / Work (Work'First + K);
            end loop;
            declare
               V : constant Scalar_Result :=
                 Value ((1.0 - Wide.Log (Work (Work'First + I))) - Acc);
            begin
               if not V.Ok then
                  return V.Fault;
               end if;
               Out_Values (Out_Values'First + I) := V.Value;
            end;
         end;
      end loop;
      return Good;
   end Wilson_Ln_Gamma;

   function Wilson_Gibbs_Excess
     (Tau : Values.Interaction; T : Real; X : Real_Array) return Scalar_Result
   is
      U   : Terms;
      F   : constant Status := Checked (Tau, T, X, U);
      Acc : Long_Float := 0.0;
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      for I in 0 .. Tau.N - 1 loop
         declare
            Si : Long_Float := 0.0;
         begin
            for J in 0 .. Tau.N - 1 loop
               Si := Si + Weight (Tau, U, X, I, J);
            end loop;
            Acc := Acc + (Amount (X, I) / U.S) * Wide.Log (Si);
         end;
      end loop;
      return Value (-Acc);
   end Wilson_Gibbs_Excess;
end Ricemath_Activity.Wilson;
