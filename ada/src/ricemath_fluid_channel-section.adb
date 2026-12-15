--  SPARK_Mode is Off: geometry uses float arithmetic and elementary functions.
package body Ricemath_Fluid_Channel.Section
  with SPARK_Mode => Off
is
   use Shapes;
   Passed : constant Result := (True, 0.0);

   function Invalid (Name, Reason : String) return Result is
     ((False, Invalid_Input_Error (Name, Reason)));

   function Check_Non_Negative (Name : String; V : Real) return Result is
     (if not Math.Is_Finite (V) then Invalid (Name, "must be finite")
      elsif V < 0.0 then Invalid (Name, "must be at least 0") else Passed);

   function Check_Positive (Name : String; V : Real) return Result is
      Step : constant Result := Check_Non_Negative (Name, V);
   begin
      return (if not Step.Success then Step
              elsif V = 0.0 then Invalid (Name, "must be greater than 0") else Passed);
   end Check_Positive;

   function Check_Section (Item : Shapes.Section) return Result is
      Step : Result := Passed;
   begin
      case Item.Kind is
         when Rectangular => return Check_Positive ("width", Item.Width);
         when Trapezoidal =>
            Step := Check_Positive ("bottom_width", Item.Bottom_Width);
            return (if Step.Success then Check_Non_Negative ("side_slope", Item.Trap_Slope)
                    else Step);
         when Triangular => return Check_Positive ("side_slope", Item.Tri_Slope);
         when Circular => return Check_Positive ("diameter", Item.Diameter);
      end case;
   end Check_Section;

   --  Horner sums in phi^2; each coefficient is converted from its f64 value.
   function Series (Moment : Boolean; X2 : Real) return Real is
      Acc : Real := 0.0;
   begin
      if Moment then
         for I in reverse F_Series'Range loop
            Acc := Acc * X2 + Real (F_Series (I));
         end loop;
      else
         for I in reverse G_Series'Range loop
            Acc := Acc * X2 + Real (G_Series (I));
         end loop;
      end if;
      return Acc;
   end Series;

   --  Stable half angle and shallow-segment series preserve small depths.
   function Circle (D, Y : Real) return Geometry is
      Phi : constant Real :=
        (if Y <= D * 0.5 then 2.0 * Math.Asin (Math.Sqrt (Y / D))
         else Math.Pi - 2.0 * Math.Asin (Math.Sqrt ((D - Y) / D)));
      Top : constant Real := 2.0 * Math.Sqrt (Y * (D - Y));
      R : constant Real := D * 0.5;
      G, F : Real;
   begin
      if Phi < 1.0 then
         declare
            P2 : constant Real := Phi * Phi;
         begin
            G := Phi * P2 * Series (False, P2);
            F := Phi * P2 * P2 * Series (True, P2);
         end;
      else
         declare
            S : constant Real := Top / D;
            C : constant Real := (D - (Y + Y)) / D;
         begin
            G := Phi - S * C;
            F := 2.0 / Real (3.0) * (S * S * S) - C * G;
         end;
      end if;
      return ((R * R) * G, D * Phi, Top, (R * R * R) * F);
   end Circle;

   function Get_Geometry (Item : Shapes.Section; Depth : Real) return Geometry_Result is
      Step : Result := Check_Section (Item);
      Y : constant Real := Depth;
      A, B, T : Real;
   begin
      if Step.Success then Step := Check_Positive ("depth", Depth); end if;
      if not Step.Success then return (False, Step.Fault); end if;
      case Item.Kind is
         when Rectangular =>
            B := Item.Width;
            A := B * Y;
            return (True, (A, B + (Y + Y), B, A * (Y * 0.5)));
         when Trapezoidal =>
            B := Item.Bottom_Width;
            T := Item.Trap_Slope * Y;
            A := (B + T) * Y;
            return (True, (A, B + (Y + Y) * Math.Hypot (1.0, Item.Trap_Slope),
                           B + (T + T),
                           A * Y * (B * Real (3.0) + T * 2.0) / ((B + T) * Real (6.0))));
         when Triangular =>
            T := Item.Tri_Slope * Y;
            A := T * Y;
            return (True, (A, (Y + Y) * Math.Hypot (1.0, Item.Tri_Slope),
                           T + T, A * Y / Real (3.0)));
         when Circular =>
            if Depth > Item.Diameter then
               return (False, Invalid_Input_Error
                 ("depth", "must be at most the diameter of a circular section"));
            end if;
            return (True, Circle (Item.Diameter, Y));
      end case;
   end Get_Geometry;

   type Quantity is (Area, Perimeter, Top, Radius, Centroid);

   function Evaluate (Item : Shapes.Section; Depth : Real; Field : Quantity) return Result is
      G : constant Geometry_Result := Get_Geometry (Item, Depth);
      V : Real;
   begin
      if not G.Success then return (False, G.Fault); end if;
      V := (case Field is
               when Area => G.Value.Area,
               when Perimeter => G.Value.Perimeter,
               when Top => G.Value.Top_Width,
               when Radius => G.Value.Area / G.Value.Perimeter,
               when Centroid => G.Value.First_Moment / G.Value.Area);
      return (if Math.Is_Finite (V) then (True, V)
              else (False, No_Value_Error ("the result is not a finite value of the type")));
   end Evaluate;

   function Flow_Area (Item : Shapes.Section; Depth : Real) return Result is
     (Evaluate (Item, Depth, Area));
   function Wetted_Perimeter (Item : Shapes.Section; Depth : Real) return Result is
     (Evaluate (Item, Depth, Perimeter));
   function Top_Width (Item : Shapes.Section; Depth : Real) return Result is
     (Evaluate (Item, Depth, Top));
   function Hydraulic_Radius (Item : Shapes.Section; Depth : Real) return Result is
     (Evaluate (Item, Depth, Radius));
   function Centroid_Depth (Item : Shapes.Section; Depth : Real) return Result is
     (Evaluate (Item, Depth, Centroid));
end Ricemath_Fluid_Channel.Section;
