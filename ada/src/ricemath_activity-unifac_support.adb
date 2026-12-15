package body Ricemath_Activity.Unifac_Support
  with SPARK_Mode => Off
is
   function Failed (F : Status) return Groups_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);
   function Counts (N, G : Natural; Nu : Values.Real_Array_View) return Status;
   function Counts (N, G : Natural; Nu : Values.Real_Array_View) return Status
   is
      Fault : constant Status := Length ("nu", Nu'Length, N * G, True);
      Sum   : Long_Float;
   begin
      if Fault.Kind /= Success then
         return Fault;
      end if;
      for I in 0 .. N - 1 loop
         Sum := 0.0;
         for K in 0 .. G - 1 loop
            declare
               V : constant Wide_Result :=
                 Non_Negative ("nu", Nu (Nu'First + I * G + K));
            begin
               if not V.Ok then
                  return V.Fault;
               elsif V.Value - Wide.Trunc (V.Value) > 0.0 then
                  return Invalid ("nu", "each count must be a whole number");
               end if;
               Sum := Sum + V.Value;
            end;
         end loop;
         if Sum <= 0.0 then
            return Invalid ("nu", "each component needs at least one group");
         end if;
      end loop;
      return Good;
   end Counts;
   function New_Groups
     (N, M : Natural;
      R, Q : not null Values.Real_Array_View;
      Main : not null Values.Index_Array_View;
      Nu   : not null Values.Real_Array_View) return Groups_Result
   is
      Names  : constant String := "rq";
      Tables : constant array (1 .. 2) of Values.Real_Array_View := [R, Q];
   begin
      if N = 0 then
         return Failed (Invalid ("n", "needs at least one component"));
      elsif M = 0 then
         return Failed (Invalid ("m", "needs at least one main group"));
      elsif R'Length = 0 then
         return Failed (Invalid ("r", "needs at least one subgroup"));
      end if;
      for K in Tables'Range loop
         declare
            F : constant Status :=
              Length ([1 => Names (K)], Tables (K)'Length, R'Length, True);
         begin
            if F.Kind /= Success then
               return Failed (F);
            end if;
            for V of Tables (K).all loop
               declare
                  P : constant Wide_Result :=
                    Support.Positive ([1 => Names (K)], V);
               begin
                  if not P.Ok then
                     return Failed (P.Fault);
                  end if;
               end;
            end loop;
         end;
      end loop;
      declare
         F : constant Status := Length ("main", Main'Length, R'Length, True);
      begin
         if F.Kind /= Success then
            return Failed (F);
         end if;
      end;
      for K of Main.all loop
         if K >= M then
            return
              Failed
                (Invalid ("main", "each main group index must be below m"));
         end if;
      end loop;
      declare
         F : constant Status := Counts (N, R'Length, Nu);
      begin
         if F.Kind /= Success then
            return Failed (F);
         end if;
      end;
      return (True, Success, 0, 0, (N, M, R, Q, Nu, Main));
   end New_Groups;
   procedure Residual
     (Groups : Values.Groups;
      Psi    : Values.Interaction;
      T      : Long_Float;
      X      : Real_Array;
      S      : Long_Float;
      Work   : in out Work_Array)
   is
      G    : constant Natural := Groups.R'Length;
      Base : constant Natural := Work'First;
      Ln_T : constant Long_Float := Wide.Log (T);
      function Nu (I, K : Natural) return Long_Float
      is (Long_Float (Groups.Nu (Groups.Nu'First + I * G + K)));
      function Q (K : Natural) return Long_Float
      is (Long_Float (Groups.Q (Groups.Q'First + K)));
      function Interaction (I, J : Natural) return Long_Float
      is (Wide.Exp
            (Eval
               (Psi,
                Groups.Main (Groups.Main'First + I),
                Groups.Main (Groups.Main'First + J),
                T,
                Ln_T)));
      procedure Group_Sums (Component : Natural);
      procedure Group_Sums (Component : Natural) is
         Den, Acc : Long_Float := 0.0;
         function Amount (K : Natural) return Long_Float;
         function Amount (K : Natural) return Long_Float is
            Sum : Long_Float := 0.0;
         begin
            if Component < Groups.N then
               return Nu (Component, K);
            end if;
            for J in 0 .. Groups.N - 1 loop
               Sum := Sum + (Long_Float (X (X'First + J)) / S) * Nu (J, K);
            end loop;
            return Sum;
         end Amount;
      begin
         for K in 0 .. G - 1 loop
            Den := Den + Q (K) * Amount (K);
         end loop;
         for K in 0 .. G - 1 loop
            Work (Base + K) := (Q (K) * Amount (K)) / Den;
         end loop;
         for K in 0 .. G - 1 loop
            Acc := 0.0;
            for M in 0 .. G - 1 loop
               Acc := Acc + Work (Base + M) * Interaction (M, K);
            end loop;
            Work (Base + G + K) := Acc;
         end loop;
      end Group_Sums;
      function Gamma (K : Natural) return Long_Float;
      function Gamma (K : Natural) return Long_Float is
         Acc : Long_Float := 0.0;
      begin
         for M in 0 .. G - 1 loop
            Acc :=
              Acc
              + (Work (Base + M) * Interaction (K, M)) / Work (Base + G + M);
         end loop;
         return Q (K) * ((1.0 - Wide.Log (Work (Base + G + K))) - Acc);
      end Gamma;
      Acc  : Long_Float;
   begin
      Group_Sums (Groups.N);
      for K in 0 .. G - 1 loop
         Work (Base + 2 * G + K) := Gamma (K);
      end loop;
      for I in 0 .. Groups.N - 1 loop
         Group_Sums (I);
         Acc := 0.0;
         for K in 0 .. G - 1 loop
            Acc := Acc + Nu (I, K) * (Work (Base + 2 * G + K) - Gamma (K));
         end loop;
         Work (Base + 3 * G + I) := Acc;
      end loop;
   end Residual;
end Ricemath_Activity.Unifac_Support;
