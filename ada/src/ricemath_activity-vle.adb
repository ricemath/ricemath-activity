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
     (Psat     : Real_Array;
      X        : Real_Array;
      Ln_Gamma :
        not null access function
          (X : Real_Array; Lg : in out Real_Array) return Status;
      Y        : in out Real_Array) return Scalar_Result
   is
      N : constant Natural := Psat'Length;
      F : constant Status := Pressures (Psat);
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
         declare
            Yf : constant Status := Length ("y", Y'Length, N, True);
            Mf : constant Status :=
              (if Yf.Kind = Success then Ln_Gamma (X, Y) else Yf);
         begin
            if Mf.Kind /= Success then
               return Fail (Mf);
            end if;
         end;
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

   --  One reciprocal-pressure sum, in index order. Initial lg is zero.
   function Reciprocal
     (Psat, Y, Lg : Real_Array; S : Long_Float) return Wide_Result;
   function Reciprocal
     (Psat, Y, Lg : Real_Array; S : Long_Float) return Wide_Result
   is
      Acc : Long_Float := 0.0;
   begin
      for I in 0 .. Psat'Length - 1 loop
         Acc :=
           Acc
           + (Amount (Y, I) / S)
             / (Wide.Exp (Amount (Lg, I)) * Amount (Psat, I));
      end loop;
      return Finite_Value (1.0 / Acc);
   end Reciprocal;

   --  Store Real fractions, but measure dx before rounding, as in Rust.
   function Fractions
     (Psat, Y, Lg : Real_Array;
      S, P        : Long_Float;
      Initial     : Boolean;
      X           : in out Real_Array;
      Dx          : out Long_Float) return Status;
   function Fractions
     (Psat, Y, Lg : Real_Array;
      S, P        : Long_Float;
      Initial     : Boolean;
      X           : in out Real_Array;
      Dx          : out Long_Float) return Status is
   begin
      Dx := 0.0;
      for I in 0 .. Psat'Length - 1 loop
         declare
            Den    : constant Long_Float :=
              (if Initial
               then Amount (Psat, I)
               else Wide.Exp (Amount (Lg, I)) * Amount (Psat, I));
            Nx     : constant Long_Float := ((Amount (Y, I) / S) * P) / Den;
            Stored : constant Scalar_Result := Value (Nx);
         begin
            if not Stored.Ok then
               return Stored.Fault;
            end if;
            if not Initial then
               Dx := Long_Float'Max (Dx, abs (Nx - Amount (X, I)));
            end if;
            X (X'First + I) := Stored.Value;
         end;
      end loop;
      return Good;
   end Fractions;

   --  This helper runs only after all caller inputs have been checked.
   function Iterate
     (Psat, Y  : Real_Array;
      S        : Long_Float;
      Ln_Gamma :
        not null access function
          (X : Real_Array; Lg : in out Real_Array) return Status;
      Work, X  : in out Real_Array) return Scalar_Result;
   function Iterate
     (Psat, Y  : Real_Array;
      S        : Long_Float;
      Ln_Gamma :
        not null access function
          (X : Real_Array; Lg : in out Real_Array) return Status;
      Work, X  : in out Real_Array) return Scalar_Result
   is
      Tol   : constant Long_Float := 16.0 * 2.0**(1 - Real'Machine_Mantissa);
      Acc   : Long_Float := 0.0;
      P, Dx : Long_Float;
   begin
      for I in 0 .. Psat'Length - 1 loop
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
      declare
         F : constant Status := Fractions (Psat, Y, Work, S, P, True, X, Dx);
      begin
         if F.Kind /= Success then
            return Fail (F);
         end if;
      end;
      for Step in 1 .. Dew_Steps loop
         declare
            F : constant Status := Ln_Gamma (X, Work);
         begin
            if F.Kind /= Success then
               return Fail (F);
            end if;
         end;
         declare
            Pr : constant Wide_Result := Reciprocal (Psat, Y, Work, S);
         begin
            if not Pr.Ok then
               return Fail (Pr.Fault);
            end if;
            declare
               F : constant Status :=
                 Fractions (Psat, Y, Work, S, Pr.Value, False, X, Dx);
            begin
               if F.Kind /= Success then
                  return Fail (F);
               end if;
            end;
            if abs (Pr.Value - P) <= Tol * Pr.Value and then Dx <= Tol then
               return Value (Pr.Value);
            end if;
            P := Pr.Value;
         end;
      end loop;
      return Fail ((Not_Converged, 0, 0, Step_Count (Dew_Steps)));
   end Iterate;

   function Dew_Pressure
     (Psat     : Real_Array;
      Y        : Real_Array;
      Ln_Gamma :
        not null access function
          (X : Real_Array; Lg : in out Real_Array) return Status;
      Work     : in out Real_Array;
      X        : in out Real_Array) return Scalar_Result
   is
      N : constant Natural := Psat'Length;
      F : constant Status := Pressures (Psat);
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      declare
         Sr : constant Wide_Result := Composition ("y", Y, N);
      begin
         if not Sr.Ok then
            return Fail (Sr.Fault);
         end if;
         declare
            Wf : constant Status := Length ("work", Work'Length, N, False);
            Xf : constant Status :=
              (if Wf.Kind = Success
               then Length ("x", X'Length, N, True)
               else Wf);
         begin
            if Xf.Kind /= Success then
               return Fail (Xf);
            end if;
         end;
         return
           Iterate
             (Psat,
              Y,
              Sr.Value,
              Ln_Gamma,
              Work (Work'First .. Work'First + N - 1),
              X);
      end;
   end Dew_Pressure;
end Ricemath_Activity.Vle;
