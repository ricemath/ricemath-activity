package body Ricemath_Activity.Electrolyte
  with SPARK_Mode => Off
is
   use Support;
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_32;
   function Fail (F : Status) return Scalar_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);
   type Debye_Terms is record
      A, Zz, I : Long_Float := 0.0;
   end record;
   function Check_Debye
     (A : Real; Z_Plus, Z_Minus : Charge; I : Real; U : out Debye_Terms)
      return Status;
   function Check_Debye
     (A : Real; Z_Plus, Z_Minus : Charge; I : Real; U : out Debye_Terms)
      return Status
   is
      Ar : constant Wide_Result := Support.Positive ("a", A);
   begin
      U := (others => 0.0);
      if not Ar.Ok then
         return Ar.Fault;
      end if;
      if Z_Plus = 0 then
         return Invalid ("z_plus", "must be finite and greater than 0");
      elsif Z_Minus = 0 then
         return Invalid ("z_minus", "must be finite and greater than 0");
      end if;
      declare
         Ir : constant Wide_Result := Non_Negative ("ionic_strength", I);
      begin
         if not Ir.Ok then
            return Ir.Fault;
         end if;
         U := (Ar.Value, Long_Float (Z_Plus) * Long_Float (Z_Minus), Ir.Value);
      end;
      return Good;
   end Check_Debye;
   function Dhll_Ln_Gamma
     (A : Real; Z_Plus, Z_Minus : Charge; I : Real) return Scalar_Result
   is
      U : Debye_Terms;
      F : constant Status := Check_Debye (A, Z_Plus, Z_Minus, I, U);
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      return Value (-U.A * U.Zz * Wide.Sqrt (U.I));
   end Dhll_Ln_Gamma;
   function Edh_Ln_Gamma
     (A, Ba : Real; Z_Plus, Z_Minus : Charge; I : Real) return Scalar_Result
   is
      U : Debye_Terms;
      F : constant Status := Check_Debye (A, Z_Plus, Z_Minus, I, U);
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      declare
         Br   : constant Wide_Result := Non_Negative ("ba", Ba);
         Root : constant Long_Float := Wide.Sqrt (U.I);
      begin
         if not Br.Ok then
            return Fail (Br.Fault);
         end if;
         return Value (-U.A * U.Zz * (Root / (1.0 + Br.Value * Root)));
      end;
   end Edh_Ln_Gamma;
   function Davies_Ln_Gamma
     (A : Real; Z_Plus, Z_Minus : Charge; I : Real) return Scalar_Result
   is
      U : Debye_Terms;
      F : constant Status := Check_Debye (A, Z_Plus, Z_Minus, I, U);
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      declare
         Root : constant Long_Float := Wide.Sqrt (U.I);
      begin
         return Value (-U.A * U.Zz * (Root / (1.0 + Root) - 0.3 * U.I));
      end;
   end Davies_Ln_Gamma;
   function Check_Salt (Salt : Pitzer_Salt) return Status;
   function Check_Salt (Salt : Pitzer_Salt) return Status is
      type Field is (A_Phi, Beta0, Beta1, C_Phi, Alpha, Z_M, Z_X, Nu_M, Nu_X);
      function Name (K : Field) return String
      is (case K is
            when A_Phi => "a_phi",
            when Beta0 => "beta0",
            when Beta1 => "beta1",
            when C_Phi => "c_phi",
            when Alpha => "alpha",
            when Z_M   => "z_m",
            when Z_X   => "z_x",
            when Nu_M  => "nu_m",
            when Nu_X  => "nu_x");
      V : constant array (Field) of Long_Float :=
        [Long_Float (Salt.A_Phi),
         Long_Float (Salt.Beta0),
         Long_Float (Salt.Beta1),
         Long_Float (Salt.C_Phi),
         Long_Float (Salt.Alpha),
         Long_Float (Salt.Z_M),
         Long_Float (Salt.Z_X),
         Long_Float (Salt.Nu_M),
         Long_Float (Salt.Nu_X)];
   begin
      for K in Field loop
         if not Wide.Is_Finite (V (K))
           or else (K not in Beta0 .. C_Phi and then V (K) <= 0.0)
         then
            return
              Invalid
                (Name (K),
                 (if K in Beta0 .. C_Phi
                  then "must be finite"
                  else "must be finite and greater than 0"));
         end if;
      end loop;
      if Interfaces.Unsigned_64 (Salt.Nu_M) * Interfaces.Unsigned_64 (Salt.Z_M)
        /= Interfaces.Unsigned_64 (Salt.Nu_X)
           * Interfaces.Unsigned_64 (Salt.Z_X)
      then
         return
           Invalid ("nu_x", "the salt must be neutral: nu_m z_m = nu_x z_x");
      end if;
      return Good;
   end Check_Salt;
   --  Both results share Rust's checked salt and molality calculation.
   function Pitzer
     (Salt : Pitzer_Salt; Molality : Real; Osmotic : Boolean)
      return Scalar_Result;
   function Pitzer
     (Salt : Pitzer_Salt; Molality : Real; Osmotic : Boolean)
      return Scalar_Result
   is
      F : constant Status := Check_Salt (Salt);
   begin
      if F.Kind /= Success then
         return Fail (F);
      end if;
      declare
         Mr : constant Wide_Result := Non_Negative ("molality", Molality);
      begin
         if not Mr.Ok then
            return Fail (Mr.Fault);
         elsif Mr.Value = 0.0 then
            return Value ((if Osmotic then 1.0 else 0.0));
         end if;
         declare
            M      : constant Long_Float := Mr.Value;
            Zm     : constant Long_Float := Long_Float (Salt.Z_M);
            Zx     : constant Long_Float := Long_Float (Salt.Z_X);
            Nm     : constant Long_Float := Long_Float (Salt.Nu_M);
            Nx     : constant Long_Float := Long_Float (Salt.Nu_X);
            Root   : constant Long_Float :=
              Wide.Sqrt (0.5 * M * (Nm * Zm * Zm + Nx * Zx * Zx));
            Zz     : constant Long_Float := Zm * Zx;
            Pairs  : constant Long_Float := Nm * Nx;
            Nu     : constant Long_Float := Nm + Nx;
            Second : constant Long_Float := M * (2.0 * Pairs / Nu);
            Third  : constant Long_Float :=
              M * M * (2.0 * Pairs * Wide.Sqrt (Pairs) / Nu);
            X      : constant Long_Float := Long_Float (Salt.Alpha) * Root;
            Dh     : constant Long_Float := Root / (1.0 + 1.2 * Root);
            Ap     : constant Long_Float := Long_Float (Salt.A_Phi);
            B0     : constant Long_Float := Long_Float (Salt.Beta0);
            B1     : constant Long_Float := Long_Float (Salt.Beta1);
            Cp     : constant Long_Float := Long_Float (Salt.C_Phi);
         begin
            if Osmotic then
               return
                 Value
                   (1.0
                    + Zz * (-Ap * Dh)
                    + Second * (B0 + B1 * Wide.Exp (-X))
                    + Third * Cp);
            end if;
            declare
               Fdh : constant Long_Float :=
                 -Ap * (Dh + (2.0 / 1.2) * Wide.Log1p (1.2 * Root));
               H   : constant Long_Float :=
                 (-Wide.Expm1 (-X) - (X - 0.5 * X * X) * Wide.Exp (-X))
                 / (X * X);
            begin
               return
                 Value
                   (Zz
                    * Fdh
                    + Second * (2.0 * B0 + 2.0 * B1 * H)
                    + Third * (1.5 * Cp));
            end;
         end;
      end;
   end Pitzer;
   function Pitzer_Ln_Gamma
     (Salt : Pitzer_Salt; Molality : Real) return Scalar_Result
   is (Pitzer (Salt, Molality, False));
   function Pitzer_Osmotic_Coefficient
     (Salt : Pitzer_Salt; Molality : Real) return Scalar_Result
   is (Pitzer (Salt, Molality, True));
end Ricemath_Activity.Electrolyte;
