--  Measured values, notes and propagation helpers for the uncertain overloads.
--  Standard deviations use the unit of the input. The default correlation is the identity.
--  SPARK_Mode is Off: this unit uses float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Uncertain
  with SPARK_Mode => Off
is
   Max_Inputs : constant := 4;
   subtype Input_Index is Positive range 1 .. Max_Inputs;

   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   function Exact (Value : Real) return Measured is (Value, 0.0);

   --  Raised by Value access on an unavailable output.
   Unavailable_Value : exception;

   type Note_Kind is (No_Note, Near_Limit);
   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Text;
   end record;

   --  "" for no note, otherwise "near_limit: <input name>".
   function Image (Item : Note) return String;

   type Gradient_Array is array (Input_Index) of Real;
   type Correlation is array (Positive range <>, Positive range <>) of Real;

   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value    : Real := 0.0;
            Std_Dev  : Real := 0.0;
            Count    : Natural range 0 .. Max_Inputs := 0;
            Gradient : Gradient_Array := [others => 0.0];
            Note     : Uncertain.Note;
         when False =>
            Fault : Error;
      end case;
   end record;

   --  Value access that raises Unavailable_Value for a failed result.
   function Value_Of (Item : Result) return Real;

   type Names is array (Input_Index range <>) of Text;
   type Inputs is array (Input_Index range <>) of Measured;

   --  Check each standard deviation (an error names std_dev), then form
   --  sigma = sqrt (g' C S g) with the plain value Nominal, and add near_limit
   --  when Value - 2 Std_Dev leaves the range of an input (Lower, strict if Open).
   function Propagate
     (Nominal : Real; Item : Inputs; Gradient : Gradient_Array; Corr : Correlation;
      Lower : Gradient_Array; Open : Gradient_Array; Name : Names) return Result
     with Pre => Item'First = 1 and then Name'First = 1 and then Name'Last = Item'Last
       and then Corr'First (1) = 1 and then Corr'First (2) = 1;

   function Identity (N : Positive) return Correlation;
end Ricemath_Fluid_Channel.Uncertain;
