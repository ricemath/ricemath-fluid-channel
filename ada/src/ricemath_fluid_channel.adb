package body Ricemath_Fluid_Channel
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      R : Text;
   begin
      R.Length := S'Length;
      R.Data (1 .. S'Length) := S;
      return R;
   end To_Text;

   function Image (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end Image;

   function Invalid_Input_Error (Name, Reason : String) return Error is
   begin
      return (Kind   => Invalid_Input,
              Name   => To_Text (Name),
              Reason => To_Text (Reason));
   end Invalid_Input_Error;

   function Out_Of_Range_Error (Name, Reason : String) return Error is
   begin
      return (Kind   => Out_Of_Range,
              Name   => To_Text (Name),
              Reason => To_Text (Reason));
   end Out_Of_Range_Error;

   function No_Value_Error (Reason : String) return Error is
   begin
      return (Kind => No_Value, Why => To_Text (Reason));
   end No_Value_Error;

   function No_Convergence_Error (Reason : String) return Error is
   begin
      return (Kind => No_Convergence, Why => To_Text (Reason));
   end No_Convergence_Error;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return "invalid input " & Image (E.Name) & ": " & Image (E.Reason);
         when Out_Of_Range =>
            return "out of range " & Image (E.Name) & ": " & Image (E.Reason);
         when No_Value =>
            return "no value: " & Image (E.Why);
         when No_Convergence =>
            return "no convergence: " & Image (E.Why);
      end case;
   end Message;

   function Message (E : Batch_Error) return String is
      function Img (N : Natural) return String is
         S : constant String := Natural'Image (N);
      begin
         return S (S'First + 1 .. S'Last);
      end Img;
   begin
      return Image (E.Input) & " length is " & Img (E.Actual)
        & ", expected " & Img (E.Expected);
   end Message;

end Ricemath_Fluid_Channel;
