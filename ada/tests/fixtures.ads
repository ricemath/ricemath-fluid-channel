with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Unbounded;
with Ricemath_Fluid_Channel;

--  Test support uses allocation. Floating-point comparisons are not proved.
package Fixtures with SPARK_Mode => Off is
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Vectors is new Ada.Containers.Indefinite_Vectors
     (Positive, Strings.Vector, Strings."=");
   type Table is record
      Name : Ada.Strings.Unbounded.Unbounded_String;
      Columns : Strings.Vector;
      Rows : Row_Vectors.Vector;
   end record;
   Read_Error : exception;
   function Read (Path : String) return Table;
   function Col (Data : Table; Name : String) return Positive;
   function Num (Field : String) return Long_Float;
   type Optional_Number (Present : Boolean := False) is record
      case Present is
         when True => Value : Long_Float;
         when False => null;
      end case;
   end record;
   function Opt (Field : String) return Optional_Number;

   generic
      type Real is digits <>;
   package Replay is
      type Arguments is array (Positive range <>) of Real;
      type Outcome (Success : Boolean := True) is record
         case Success is
            when True => Value : Real;
            when False => Fault : Ricemath_Fluid_Channel.Error;
         end case;
      end record;
      type Report is record
         Rows, Error_Rows, X_Rows, Mono_Steps : Natural := 0;
         Worst : Long_Float := 0.0;
      end record;
      Replay_Error : exception;
      function Run
        (Data : Table; Function_Name : String;
         Call : not null access function (Variant : String; Args : Arguments)
           return Outcome) return Report;
   end Replay;
end Fixtures;
