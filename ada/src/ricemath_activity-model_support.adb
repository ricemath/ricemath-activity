package body Ricemath_Activity.Model_Support
  with SPARK_Mode => Off
is
   function Failure (F : Status) return Wide_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   function Success_Of (V : Long_Float) return Wide_Result
   is (True, Success, 0, 0, V);

   function Length
     (Name : String; Len, Need : Natural; Exact : Boolean) return Status is
   begin
      if (Exact and then Len /= Need) or else Len < Need then
         return
           Invalid
             (Name,
              (if Exact then "has the wrong length" else "is too short"));
      end if;
      return Good;
   end Length;

   function Positive (Name : String; V : Real) return Wide_Result is
      W : constant Long_Float := Long_Float (V);
   begin
      if Wide.Is_Finite (W) and then W > 0.0 then
         return Success_Of (W);
      end if;
      return Failure (Invalid (Name, "must be finite and greater than 0"));
   end Positive;

   function Non_Negative (Name : String; V : Real) return Wide_Result is
      W : constant Long_Float := Long_Float (V);
   begin
      if Wide.Is_Finite (W) and then W >= 0.0 then
         return Success_Of (W);
      end if;
      return Failure (Invalid (Name, "must be finite and at least 0"));
   end Non_Negative;

   function Composition
     (Name : String; X : Real_Array; N : Natural) return Wide_Result
   is
      Fault : constant Status := Length (Name, X'Length, N, True);
      Sum   : Long_Float := 0.0;
   begin
      if Fault.Kind /= Success then
         return Failure (Fault);
      end if;
      for V of X loop
         declare
            R : constant Wide_Result := Non_Negative (Name, V);
         begin
            if not R.Ok then
               return R;
            end if;
            Sum := Sum + R.Value;
         end;
      end loop;
      if Wide.Is_Finite (Sum) and then Sum > 0.0 then
         return Success_Of (Sum);
      end if;
      return
        Failure (Invalid (Name, "the sum must be finite and greater than 0"));
   end Composition;

   function Value (V : Long_Float) return Scalar_Result is
      R : constant Real := Ops.From_F64 (V);
   begin
      if Ops.Is_Finite (R) then
         return (True, Success, 0, 0, R);
      end if;
      return
        (False,
         No_Value,
         0,
         Missing'Length,
         (No_Value, 0, Missing'Length, Missing));
   end Value;

   function Finite_Value (V : Long_Float) return Wide_Result
   is (if Wide.Is_Finite (V)
       then Success_Of (V)
       else Failure ((No_Value, 0, Missing'Length, Missing)));

   --  One table: empty, or n*n finite entries with a zero diagonal.
   function Table
     (Name : String; M : Values.Real_Array_View; N : Natural) return Status;
   function Table
     (Name : String; M : Values.Real_Array_View; N : Natural) return Status is
   begin
      if M'Length = 0 then
         return Good;
      end if;
      declare
         Fault : constant Status := Length (Name, M'Length, N * N, True);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      for Index in 0 .. M'Length - 1 loop
         declare
            V : constant Real := M (M'First + Index);
         begin
            if not Ops.Is_Finite (V) then
               return Invalid (Name, "must be finite");
            elsif Index mod (N + 1) = 0 and then V /= 0.0 then
               return Invalid (Name, "the diagonal must be 0");
            end if;
         end;
      end loop;
      return Good;
   end Table;

   function Failed (F : Status) return Interaction_Result
   is (False, F.Kind, F.Name_Length, F.Reason_Length, F);

   function New_Interaction
     (N : Natural; A, B, E, F : not null Values.Real_Array_View)
      return Interaction_Result
   is
      Names  : constant String := "abef";
      Tables : constant array (1 .. 4) of Values.Real_Array_View :=
        [A, B, E, F];
   begin
      if N = 0 then
         return Failed (Invalid ("n", "needs at least one row"));
      end if;
      if N > Natural'Last / N then
         return Failed (Invalid ("n", "is too large: n*n overflows"));
      end if;
      for K in Tables'Range loop
         declare
            Fault : constant Status := Table ([1 => Names (K)], Tables (K), N);
         begin
            if Fault.Kind /= Success then
               return Failed (Fault);
            end if;
         end;
      end loop;
      return (True, Success, 0, 0, (N, A, B, E, F));
   end New_Interaction;

   function Entry_Of
     (M : Values.Real_Array_View; Index : Natural) return Long_Float
   is (if Index < M'Length then Long_Float (M (M'First + Index)) else 0.0);

   function Eval
     (Tau  : Values.Interaction;
      I, J : Natural;
      T    : Long_Float;
      Ln_T : Long_Float) return Long_Float
   is
      Index : constant Natural := I * Tau.N + J;
   begin
      return
        ((Entry_Of (Tau.A, Index) + Entry_Of (Tau.B, Index) / T)
         + Entry_Of (Tau.E, Index) * Ln_T)
        + Entry_Of (Tau.F, Index) * T;
   end Eval;

   function Eval_Dt
     (Tau : Values.Interaction; I, J : Natural; T : Long_Float)
      return Long_Float
   is
      Index : constant Natural := I * Tau.N + J;
   begin
      return
        (-Entry_Of (Tau.B, Index) / T)
        / T
        + Entry_Of (Tau.E, Index) / T
        + Entry_Of (Tau.F, Index);
   end Eval_Dt;
end Ricemath_Activity.Model_Support;
