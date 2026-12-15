package body Ricemath_Activity.Regular
  with SPARK_Mode => Off
is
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

   type Means is record
      Vbar, Dbar, Rt : Long_Float;
   end record;

   function Failed (F : Status) return Inputs
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   function Scalar_Fail (F : Status) return Scalar_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   function At_Index (A : Real_Array; K : Natural) return Long_Float
   is (Long_Float (A (A'First + K)));

   --  Checks v, delta, t, x in the order of the Rust function.
   function Read_Inputs
     (V, Solub : Real_Array; T : Real; X : Real_Array) return Inputs;
   function Read_Inputs
     (V, Solub : Real_Array; T : Real; X : Real_Array) return Inputs
   is
      Fault : constant Status := Length ("v", V'Length, 1, False);
   begin
      if Fault.Kind = Success then
         for E of V loop
            declare
               R : constant Wide_Result := Support.Positive ("v", E);
            begin
               if not R.Ok then
                  return Failed (R.Fault);
               end if;
            end;
         end loop;

      end if;
      if Fault.Kind /= Success then
         return Failed (Fault);
      end if;
      declare
         Df : constant Status :=
           Length ("delta", Solub'Length, V'Length, True);
      begin
         if Df.Kind /= Success then
            return Failed (Df);
         end if;
      end;
      for E of Solub loop
         declare
            R : constant Wide_Result := Support.Non_Negative ("delta", E);
         begin
            if not R.Ok then
               return Failed (R.Fault);
            end if;
         end;
      end loop;
      declare
         Tr : constant Wide_Result := Support.Positive ("t", T);
         Sr : constant Wide_Result :=
           (if Tr.Ok then Composition ("x", X, V'Length) else Tr);
      begin
         if not Tr.Ok then
            return Failed (Tr.Fault);
         elsif not Sr.Ok then
            return Failed (Sr.Fault);
         end if;
         return (True, Success, 0, 0, Tr.Value, Sr.Value);
      end;
   end Read_Inputs;

   --  vbar, dbar and rt; every sum starts at 0 and adds in index order.
   function Mean_Values
     (V, Solub : Real_Array; X : Real_Array; C : Inputs) return Means;
   function Mean_Values
     (V, Solub : Real_Array; X : Real_Array; C : Inputs) return Means
   is
      Vbar : Long_Float := 0.0;
      Vd   : Long_Float := 0.0;
   begin
      for J in 0 .. V'Length - 1 loop
         declare
            Xn  : constant Long_Float := At_Index (X, J) / C.S;
            Vol : constant Long_Float := At_Index (V, J);
         begin
            Vbar := Vbar + Xn * Vol;
            Vd := Vd + (Xn * Vol) * At_Index (Solub, J);
         end;
      end loop;
      return (Vbar, Vd / Vbar, Values.Gas_Constant_64 * C.T);
   end Mean_Values;

   function Ln_Gamma_Value
     (V, Solub : Real_Array; I : Natural; M : Means; Flory : Boolean)
      return Long_Float;
   function Ln_Gamma_Value
     (V, Solub : Real_Array; I : Natural; M : Means; Flory : Boolean)
      return Long_Float
   is
      Vol   : constant Long_Float := At_Index (V, I);
      Dd    : constant Long_Float := At_Index (Solub, I) - M.Dbar;
      Ratio : constant Long_Float := Vol / M.Vbar;
      Lg    : constant Long_Float := (Vol * (Dd * Dd)) / M.Rt;
   begin
      return (if Flory then Lg + ((Wide.Log (Ratio) + 1.0) - Ratio) else Lg);
   end Ln_Gamma_Value;

   function Write_Ln_Gamma
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array;
      Flory    : Boolean) return Status;
   function Write_Ln_Gamma
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array;
      Flory    : Boolean) return Status
   is
      C : constant Inputs := Read_Inputs (V, Solub, T, X);
   begin
      if not C.Ok then
         return C.Fault;
      end if;
      declare
         Fault : constant Status :=
           Length ("out", Out_Data'Length, V'Length, True);
         M     : constant Means := Mean_Values (V, Solub, X, C);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
         for I in 0 .. V'Length - 1 loop
            declare
               R : constant Scalar_Result :=
                 Value (Ln_Gamma_Value (V, Solub, I, M, Flory));
            begin
               if not R.Ok then
                  return R.Fault;
               end if;
               Out_Data (Out_Data'First + I) := R.Value;
            end;
         end loop;
      end;
      return Good;
   end Write_Ln_Gamma;

   function Excess
     (V, Solub : Real_Array; T : Real; X : Real_Array; Flory : Boolean)
      return Scalar_Result;
   function Excess
     (V, Solub : Real_Array; T : Real; X : Real_Array; Flory : Boolean)
      return Scalar_Result
   is
      C     : constant Inputs := Read_Inputs (V, Solub, T, X);
      Acc   : Long_Float := 0.0;
      Extra : Long_Float := 0.0;
   begin
      if not C.Ok then
         return Scalar_Fail (C.Fault);
      end if;
      declare
         M : constant Means := Mean_Values (V, Solub, X, C);
      begin
         for I in 0 .. V'Length - 1 loop
            declare
               Xn  : constant Long_Float := At_Index (X, I) / C.S;
               Vol : constant Long_Float := At_Index (V, I);
               Dd  : constant Long_Float := At_Index (Solub, I) - M.Dbar;
            begin
               Acc := Acc + (Xn * Vol) * (Dd * Dd);
            end;
         end loop;
         if Flory then
            for I in 0 .. V'Length - 1 loop
               Extra :=
                 Extra
                 + (At_Index (X, I) / C.S)
                   * Wide.Log (At_Index (V, I) / M.Vbar);
            end loop;
            return Value (Acc / M.Rt + Extra);
         end if;
         return Value (Acc / M.Rt);
      end;
   end Excess;

   function Dn_Entry
     (V, Solub : Real_Array; I, J : Natural; M : Means; Flory : Boolean)
      return Long_Float;
   function Dn_Entry
     (V, Solub : Real_Array; I, J : Natural; M : Means; Flory : Boolean)
      return Long_Float
   is
      Vi     : constant Long_Float := At_Index (V, I);
      Vj     : constant Long_Float := At_Index (V, J);
      Ddi    : constant Long_Float := At_Index (Solub, I) - M.Dbar;
      Ddj    : constant Long_Float := At_Index (Solub, J) - M.Dbar;
      Result : constant Long_Float :=
        (((-2.0 * Vi) * Vj) * (Ddi * Ddj)) / (M.Rt * M.Vbar);
   begin
      return
        (if Flory
         then Result + ((Vi - M.Vbar) * (Vj - M.Vbar)) / (M.Vbar * M.Vbar)
         else Result);
   end Dn_Entry;

   function Write_Dn
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array;
      Flory    : Boolean) return Status;
   function Write_Dn
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array;
      Flory    : Boolean) return Status
   is
      C : constant Inputs := Read_Inputs (V, Solub, T, X);
   begin
      if not C.Ok then
         return C.Fault;
      end if;
      declare
         N     : constant Natural := V'Length;
         Fault : constant Status :=
           Length ("out", Out_Data'Length, N * N, True);
         M     : constant Means := Mean_Values (V, Solub, X, C);
         Den   : constant Wide_Result := Finite_Value (M.Rt * M.Vbar);
      begin
         if Fault.Kind /= Success then
            return Fault;
         elsif not Den.Ok then
            return Den.Fault;
         end if;
         for Index in 0 .. N * N - 1 loop
            declare
               R : constant Scalar_Result :=
                 Value (Dn_Entry (V, Solub, Index / N, Index mod N, M, Flory));
            begin
               if not R.Ok then
                  return R.Fault;
               end if;
               Out_Data (Out_Data'First + Index) := R.Value;
            end;
         end loop;
      end;
      return Good;
   end Write_Dn;

   function Regular_Ln_Gamma
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array) return Status
   is (Write_Ln_Gamma (V, Solub, T, X, Out_Data, False));

   function Regular_Gibbs_Excess
     (V, Solub : Real_Array; T : Real; X : Real_Array) return Scalar_Result
   is (Excess (V, Solub, T, X, False));

   function Regular_Flory_Huggins_Ln_Gamma
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array) return Status
   is (Write_Ln_Gamma (V, Solub, T, X, Out_Data, True));

   function Regular_Flory_Huggins_Gibbs_Excess
     (V, Solub : Real_Array; T : Real; X : Real_Array) return Scalar_Result
   is (Excess (V, Solub, T, X, True));

   function Regular_Ln_Gamma_Dn
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array) return Status
   is (Write_Dn (V, Solub, T, X, Out_Data, False));

   function Regular_Flory_Huggins_Ln_Gamma_Dn
     (V, Solub : Real_Array;
      T        : Real;
      X        : Real_Array;
      Out_Data : in out Real_Array) return Status
   is (Write_Dn (V, Solub, T, X, Out_Data, True));
end Ricemath_Activity.Regular;
