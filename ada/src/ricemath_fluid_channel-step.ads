with Ricemath_Fluid_Channel.Gvf;
--  SPARK_Mode is Off: the standard step uses floating-point arithmetic and roots.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Step with SPARK_Mode => Off is
   package Gvf is new Ricemath_Fluid_Channel.Gvf (Real);
   subtype Result is Gvf.Result;
   --  Solve E2-dx*Sf2/2=E1+dx*Sf1/2-slope*dx. E=y+(Q/A)^2/(2g).
   --  Depth and dx are lengths; positive dx goes upstream on the subcritical branch.
   --  Invalid_Input: section, Q/n/k/g>0, finite slope, geometry, finite nonzero dx.
   --  Out_Of_Range: wrong dx sign. No_Value: missing/nonfinite root.
   --  No_Convergence: solver limit. Use consistent length/time and Manning units.
   function Standard_Step_Depth (Item : Gvf.Shapes.Section;
      Discharge, N, Slope, K, G, Depth, Dx : Real) return Result;
   type Real_Array is array (Positive range <>) of Real;
   --  Step the depth from station to station: Depths(I) is the depth at Stations(I),
   --  measured from the start depth (Stations are signed distances from it, finite,
   --  nonzero, of one sign, growing in size). Depths must have the length of Stations.
   --  Outcome.Value is the last depth. Invalid_Input: section, Q/n/k/g>0, finite slope,
   --  geometry, stations, depths, in that order. Errors of Standard_Step_Depth
   --  stop the run; Depths holds the depths found before the error.
   procedure Standard_Step_Profile (Item : Gvf.Shapes.Section;
      Discharge, N, Slope, K, G, Depth : Real; Stations : Real_Array;
      Depths : out Real_Array; Outcome : out Result);
end Ricemath_Fluid_Channel.Step;
