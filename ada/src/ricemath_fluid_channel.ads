--  The root package: version, error values and shared constants.
--  An error is a value (a record with a discriminant), not an exception.
--  SPARK_Mode is On: this unit has no float arithmetic.
package Ricemath_Fluid_Channel
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   Max_Text : constant := 80;

   --  A short text of at most Max_Text characters, held by value.
   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
     with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
     with Post => Image'Result'Length = T.Length;

   type Error_Kind is
     (Invalid_Input, Out_Of_Range, No_Value, No_Convergence);

   --  Every variant of the Rust Error enum.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      case Kind is
         when Invalid_Input | Out_Of_Range =>
            Name   : Text;
            Reason : Text;
         when No_Value | No_Convergence =>
            Why : Text;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
     with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   function Out_Of_Range_Error (Name, Reason : String) return Error
     with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   function No_Value_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;
   function No_Convergence_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;

   --  The Rust Display text of the error.
   function Message (E : Error) return String;

   --  A slice length differs from the output length (Rust BatchError).
   type Batch_Error is record
      Input    : Text;
      Expected : Natural := 0;
      Actual   : Natural := 0;
   end record;

   function Message (E : Batch_Error) return String;

   --  The Taylor coefficients of src/section.rs, as Long_Float constants.
   --  A generic unit builds Real (C64) from them.
   G_Series : constant array (1 .. 12) of Long_Float :=
     [6.666_666_666_666_666e-1, -1.333_333_333_333_333_3e-1,
      1.269_841_269_841_269_8e-2, -7.054_673_721_340_388e-4,
      2.565_335_898_669_232e-5, -6.577_784_355_562_133e-7,
      1.252_911_305_821_358_7e-8, -1.842_516_626_207_880_4e-10,
      2.154_990_206_091_088_2e-12, -2.052_371_624_848_655_7e-14,
      1.622_428_161_935_696e-16, -1.081_618_774_623_797_4e-18];

   F_Series : constant array (1 .. 13) of Long_Float :=
     [1.333_333_333_333_333_3e-1, -3.492_063_492_063_492e-2,
      4.497_354_497_354_497e-3, -3.695_687_029_020_362_4e-4,
      2.133_411_855_634_078e-5, -9.143_927_794_721_446e-7,
      3.025_595_832_162_903_4e-8, -7.962_104_817_578_651e-10,
      1.706_165_599_902_919_4e-11, -3.034_681_958_951_251_4e-13,
      4.552_022_949_773_51e-15, -5.835_926_860_447_255e-17,
      6.468_391_840_632_451e-19];

   Manning_Max_Discharge_Depth_Ratio : constant Long_Float :=
     0.938_181_216_160_607_1;
   Chezy_Max_Discharge_Depth_Ratio   : constant Long_Float :=
     0.949_713_845_237_237_9;

   --  Gradually varied flow classes.
   type Profile is (M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3);

end Ricemath_Fluid_Channel;
