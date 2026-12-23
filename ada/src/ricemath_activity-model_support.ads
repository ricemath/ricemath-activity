with Ricemath_Activity.Float_Ops;

generic
   type Real is digits <>;
package Ricemath_Activity.Model_Support
--  Checks and the interaction table; float arithmetic, outside SPARK proof.
  with SPARK_Mode => Off
is
   package Values is new Numeric (Real);
   package Ops is new Float_Ops (Real);
   package Wide is new Float_Ops (Long_Float);
   subtype Real_Array is Values.Real_Array;
   subtype Scalar_Result is Values.Scalar_Result;
   subtype Wide_Result is Float_64.Scalar_Result;
   --  Scratch space of the models: f64 entries in all cases.
   type Work_Array is array (Natural range <>) of Long_Float;

   --  A table that was checked by New_Interaction, or its error.
   type Interaction_Result
     (Ok                         : Boolean;
      Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case Ok is
         when True =>
            Value : Values.Interaction;

         when False =>
            Fault : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   Missing : constant String := "the result is not a finite value of the type";

   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Good return Status
   is (Success, 0, 0);

   --  A slice length: equal to Need (Exact) or at least Need.
   function Length
     (Name : String; Len, Need : Natural; Exact : Boolean) return Status;
   --  Finite and greater than 0; the value is in f64.
   function Positive (Name : String; V : Real) return Wide_Result;
   --  Finite and at least 0; the value is in f64.
   function Non_Negative (Name : String; V : Real) return Wide_Result;
   --  Length N, each entry finite and at least 0, the sum finite and > 0.
   --  The value is the sum s; the mole fraction is x_i / s.
   function Composition
     (Name : String; X : Real_Array; N : Natural) return Wide_Result;
   --  V rounded to the type; No_Value when the rounded value is not finite.
   function Value (V : Long_Float) return Scalar_Result;
   --  V as it is; No_Value when V is not finite (an f64 result).
   function Finite_Value (V : Long_Float) return Wide_Result;

   --  Rust Interaction::new: n >= 1; each table is empty or n*n finite
   --  entries with a zero diagonal. Checked in the order n, a, b, e, f.
   function New_Interaction
     (N : Natural; A, B, E, F : not null Values.Real_Array_View)
      return Interaction_Result;

   --  tau_ij = ((a + b/t) + e*ln t) + f*t in f64; a missing entry is 0.
   function Eval
     (Tau  : Values.Interaction;
      I, J : Natural;
      T    : Long_Float;
      Ln_T : Long_Float) return Long_Float;

   --  dE_ij/dt = ((-b/t)/t + e/t) + f in f64, in 1/K; a missing entry is 0.
   function Eval_Dt
     (Tau : Values.Interaction; I, J : Natural; T : Long_Float)
      return Long_Float;
end Ricemath_Activity.Model_Support;
