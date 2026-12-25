with Ricemath_Fluid_Channel.Normal;
--  SPARK_Mode is Off: classification uses float arithmetic and root solvers.
--  Port of profile_class in src/gvf.rs. Use one consistent set of units per call.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Profile_Class with SPARK_Mode => Off is
   package Normal is new Ricemath_Fluid_Channel.Normal (Real);
   package Shapes renames Normal.Shapes;
   --  The order is the order of the Rust enum; Profile'Pos + 1 is the fixture index.
   type Profile is (M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3);
   type Result (Success : Boolean := True) is record
      case Success is
         when True => Value : Profile := M1;
         when False => Fault : Error;
      end case;
   end record;
   --  Class of a gradually varied profile from the normal and critical depths.
   --  depth, Q, n, k, g > 0 and finite; slope finite (negative is adverse).
   --  Exact comparisons in Real. Invalid_Input: geometry, Q, n, slope, k, g in order.
   --  No_Value: depth on a zone boundary (critical or normal depth), or a root
   --  with no value. Solver errors pass through.
   function Classify (Item : Shapes.Section; Depth, Discharge, N, Slope, K, G : Real)
     return Result;
end Ricemath_Fluid_Channel.Profile_Class;
