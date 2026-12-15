package body Ricemath_Activity.Vle
  with SPARK_Mode => Off
is
   function Amount (A : Real_Array; I : Natural) return Long_Float
   is (Long_Float (A (A'First + I)));

   function Fail (F : Status) return Scalar_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   --  psat: at least one entry, each finite and > 0.
   function Pressures (Psat : Real_Array) return Status;
   function Pressures (Psat : Real_Array) return Status is
      F : constant Status := Length ("psat", Psat'Length, 1, False);
   begin
      if F.Kind /= Success then
         return F;
      end if;
      for P of Psat loop
         declare
            C : constant Wide_Result := Support.Positive ("psat", P);
         begin
            if not C.Ok then
               return C.Fault;
            end if;
         end;
      end loop;
      return Good;
   end Pressures;

   function Bubble_Pressure
     (Psat       : Real_Array;
      X          : Real_Array;
      Ln_Gamma   : not null access function
        (X : Real_Array; Lg : in out Real_Array) return Status;
      Y          : in out Real_Array) return Scalar_Result
   is
      N : constant Natural := Psat'Length;
      F : Status := Pressures (Psat);
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      declare
         Sr : constant Wide_Result := Composition ("x", X, N);
      begin
         if not Sr.Ok then
            return Fail (Sr.Fault);
         end if;
         F := Length ("y", Y'Length, N, True);
         if F.Kind /= Success then
            return Fail (F);
         end if;
         F := Ln_Gamma (X, Y);
         if F.Kind /= Success then
            return Fail (F);
         end if;
         declare
            S : constant Long_Float := Sr.Value;
            P : Long_Float := 0.0;
         begin
            for I in 0 .. N - 1 loop
               P :=
                 P
                 + ((Amount (X, I) / S) * Wide.Exp (Amount (Y, I)))
                   * Amount (Psat, I);
            end loop;
            declare
               Result : constant Scalar_Result := Value (P);
            begin
               if not Result.Ok then
                  return Result;
               end if;
               for I in 0 .. N - 1 loop
                  declare
                     V : constant Scalar_Result :=
                       Value
                         ((((Amount (X, I) / S) * Wide.Exp (Amount (Y, I)))
                           * Amount (Psat, I))
                          / P);
                  begin
                     if not V.Ok then
                        return V;
                     end if;
                     Y (Y'First + I) := V.Value;
                  end;
               end loop;
               return Result;
            end;
         end;
      end;
   end Bubble_Pressure;

   function Dew_Pressure
     (Psat     : Real_Array;
      Y        : Real_Array;
      Ln_Gamma : not null access function
        (X : Real_Array; Lg : in out Real_Array) return Status;
      Work     : in out Real_Array;
      X        : in out Real_Array) return Scalar_Result
   is
      N    : constant Natural := Psat'Length;
      F    : Status := Pressures (Psat);
      Tol  : constant Long_Float := 16.0 * 2.0 ** (1 - Real'Machine_Mantissa);
      Acc  : Long_Float := 0.0;
      P    : Long_Float;
      Step : Natural := 0;
      Sr   : constant Wide_Result := Composition ("y", Y, N);
   begin
      if F.Kind /= Success then
         return Fail (F);
      elsif not Sr.Ok then
         return Fail (Sr.Fault);
      end if;
      F := Length ("work", Work'Length, N, False);
      if F.Kind = Success then
         F := Length ("x", X'Length, N, True);
      end if;
      if F.Kind /= Success then
         return Fail (F);
      end if;
      declare
         S : constant Long_Float := Sr.Value;
         W : Real_Array renames Work (Work'First .. Work'First + N - 1);
         function Next_X (I : Natural; Pn : Long_Float) return Long_Float
         is (((Amount (Y, I) / S) * Pn)
             / (Wide.Exp (Amount (W, I)) * Amount (Psat, I)));
      begin
         for I in 0 .. N - 1 loop
            Acc := Acc + (Amount (Y, I) / S) / Amount (Psat, I);
         end loop;
         declare
            Pr : constant Wide_Result := Finite_Value (1.0 / Acc);
         begin
            if not Pr.Ok then
               return Fail (Pr.Fault);
            end if;
            P := Pr.Value;
         end;
         for I in 0 .. N - 1 loop
            declare
               V : constant Scalar_Result :=
                 Value (((Amount (Y, I) / S) * P) / Amount (Psat, I));
            begin
               if not V.Ok then
                  return V;
               end if;
               X (X'First + I) := V.Value;
            end;
         end loop;
         while Step < Dew_Steps loop
            Step := Step + 1;
            F := Ln_Gamma (X, W);
            if F.Kind /= Success then
               return Fail (F);
            end if;
            Acc := 0.0;
            for I in 0 .. N - 1 loop
               Acc :=
                 Acc
                 + (Amount (Y, I) / S)
                   / (Wide.Exp (Amount (W, I)) * Amount (Psat, I));
            end loop;
            declare
               Pr : constant Wide_Result := Finite_Value (1.0 / Acc);
               Dx : Long_Float := 0.0;
            begin
               if not Pr.Ok then
                  return Fail (Pr.Fault);
               end if;
               for I in 0 .. N - 1 loop
                  declare
                     Nx : constant Long_Float := Next_X (I, Pr.Value);
                     V  : constant Scalar_Result := Value (Nx);
                  begin
                     if not V.Ok then
                        return V;
                     end if;
                     Dx := Long_Float'Max (Dx, abs (Nx - Amount (X, I)));
                     X (X'First + I) := V.Value;
                  end;
               end loop;
               if abs (Pr.Value - P) <= Tol * Pr.Value and then Dx <= Tol then
                  return Value (Pr.Value);
               end if;
               P := Pr.Value;
            end;
         end loop;
         return Fail ((Not_Converged, 0, 0, Step_Count (Dew_Steps)));
      end;
   end Dew_Pressure;
end Ricemath_Activity.Vle;
