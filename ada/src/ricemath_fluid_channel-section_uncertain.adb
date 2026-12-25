package body Ricemath_Fluid_Channel.Section_Uncertain with SPARK_Mode => Off is
   use Plain.Shapes;
   type Operation is (Area, Perimeter, Top, Radius, Centroid);

   function Nominal_Section (Item : Measured_Section) return Plain.Shapes.Section is
     (case Item.Kind is
         when Rectangular => (Rectangular, Item.Width.Value),
         when Trapezoidal => (Trapezoidal, Item.Bottom_Width.Value, Item.Trap_Slope.Value),
         when Triangular => (Triangular, Item.Tri_Slope.Value),
         when Circular => (Circular, Item.Diameter.Value));

   function Plain_Value (Op : Operation; S : Plain.Shapes.Section; Y : Real)
     return Plain.Result is
     (case Op is
         when Area => Plain.Flow_Area (S, Y),
         when Perimeter => Plain.Wetted_Perimeter (S, Y),
         when Top => Plain.Top_Width (S, Y),
         when Radius => Plain.Hydraulic_Radius (S, Y),
         when Centroid => Plain.Centroid_Depth (S, Y));

   --  Gradient of Area, Perimeter, Top, then the derived radius and centroid depth.
   --  Order: section dimensions in field order, then depth.
   function Base_Gradient (Op : Operation; Item : Measured_Section; Y : Real)
     return Unc.Gradient_Array
   is
      Z : Real := 0.0;
      B : Real := 0.0;
      H : Real := 1.0;
      function Pick (Area_G, Per_G, Top_G : Unc.Gradient_Array) return Unc.Gradient_Array is
        (case Op is when Area => Area_G, when Perimeter => Per_G, when others => Top_G);
   begin
      case Item.Kind is
         when Rectangular =>
            B := Item.Width.Value;
            return Pick ([Y, B, 0.0, 0.0], [1.0, 2.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]);
         when Trapezoidal =>
            Z := Item.Trap_Slope.Value; B := Item.Bottom_Width.Value;
            H := Plain.Math.Hypot (1.0, Z);
            return Pick ([Y, Y * Y, B + 2.0 * Z * Y, 0.0],
                         [1.0, 2.0 * Y * Z / H, 2.0 * H, 0.0],
                         [1.0, 2.0 * Y, 2.0 * Z, 0.0]);
         when Triangular =>
            Z := Item.Tri_Slope.Value;
            H := Plain.Math.Hypot (1.0, Z);
            return Pick ([Y * Y, 2.0 * Z * Y, 0.0, 0.0],
                         [2.0 * Y * Z / H, 2.0 * H, 0.0, 0.0],
                         [2.0 * Y, 2.0 * Z, 0.0, 0.0]);
         when Circular =>
            return [others => 0.0];
      end case;
   end Base_Gradient;

   --  Hydraulic radius R = A / P by the quotient rule on the area and perimeter gradients.
   function Radius_Gradient (Item : Measured_Section; Y : Real) return Unc.Gradient_Array is
      A : constant Plain.Result := Plain.Flow_Area (Nominal_Section (Item), Y);
      P : constant Plain.Result := Plain.Wetted_Perimeter (Nominal_Section (Item), Y);
      GA : constant Unc.Gradient_Array := Base_Gradient (Area, Item, Y);
      GP : constant Unc.Gradient_Array := Base_Gradient (Perimeter, Item, Y);
      G : Unc.Gradient_Array := [others => 0.0];
   begin
      for I in G'Range loop
         G (I) := (GA (I) * P.Value - A.Value * GP (I)) / (P.Value * P.Value);
      end loop;
      return G;
   end Radius_Gradient;

   --  Centroid depth: rectangle y/2, triangle y/3, trapezoid y (3b + 2 z y) / (6 (b + z y)).
   function Centroid_Gradient (Item : Measured_Section; Y : Real) return Unc.Gradient_Array is
   begin
      case Item.Kind is
         when Rectangular => return [0.0, 0.5, 0.0, 0.0];
         when Triangular => return [0.0, 1.0 / 3.0, 0.0, 0.0];
         when Trapezoidal =>
            declare
               B : constant Real := Item.Bottom_Width.Value;
               Z : constant Real := Item.Trap_Slope.Value;
               W : constant Real := B + Z * Y;
            begin
               return [
                       (3.0 * Y * 6.0 * W - (3.0 * B * Y + 2.0 * Z * Y * Y) * 6.0)
                         / (36.0 * W * W),
                       (2.0 * Y * Y * 6.0 * W - (3.0 * B * Y + 2.0 * Z * Y * Y) * 6.0 * Y)
                         / (36.0 * W * W),
                       (((3.0 * B + 4.0 * Z * Y) * 6.0 * W)
                          - (3.0 * B * Y + 2.0 * Z * Y * Y) * 6.0 * Z) / (36.0 * W * W),
                       0.0];
            end;
         when Circular => return [others => 0.0];
      end case;
   end Centroid_Gradient;

   function Evaluate (Op : Operation; Item : Measured_Section; Depth : Measured;
                      Corr : Correlation) return Result
   is
      Nominal : constant Plain.Result := Plain_Value (Op, Nominal_Section (Item), Depth.Value);
      Y : constant Real := Depth.Value;
      G : Unc.Gradient_Array := [others => 0.0];
      L : constant Unc.Gradient_Array := [others => 0.0];
      O : Unc.Gradient_Array := [others => 1.0];
      H : Real;
   begin
      if not Nominal.Success then return (False, Nominal.Fault); end if;
      if Op in Radius | Centroid and then Item.Kind /= Circular then
         declare
            GD : constant Unc.Gradient_Array :=
              (if Op = Radius then Radius_Gradient (Item, Y) else Centroid_Gradient (Item, Y));
            O2 : Unc.Gradient_Array := [others => 1.0];
         begin
            case Item.Kind is
               when Rectangular =>
                  return Unc.Propagate
                    (Nominal.Value, [Item.Width, Depth], GD, Corr, L, O2,
                     [To_Text ("width"), To_Text ("depth")]);
               when Trapezoidal =>
                  O2 (2) := 0.0;
                  return Unc.Propagate
                    (Nominal.Value, [Item.Bottom_Width, Item.Trap_Slope, Depth], GD, Corr, L, O2,
                     [To_Text ("bottom_width"), To_Text ("side_slope"), To_Text ("depth")]);
               when Triangular =>
                  return Unc.Propagate
                    (Nominal.Value, [Item.Tri_Slope, Depth], GD, Corr, L, O2,
                     [To_Text ("side_slope"), To_Text ("depth")]);
               when Circular => null;
            end case;
         end;
      end if;
      --  Depth is the last input; its range is y > 0.
      case Item.Kind is
         when Rectangular =>
            G := (case Op is
                    when Area => [Y, Item.Width.Value, 0.0, 0.0],
                    when Perimeter => [1.0, 2.0, 0.0, 0.0],
                    when others => [1.0, 0.0, 0.0, 0.0]);
            return Unc.Propagate
              (Nominal.Value, [Item.Width, Depth], G, Corr, L, O,
               [To_Text ("width"), To_Text ("depth")]);
         when Trapezoidal =>
            H := Plain.Math.Hypot (1.0, Item.Trap_Slope.Value);
            declare
               Z : constant Real := Item.Trap_Slope.Value;
               B : constant Real := Item.Bottom_Width.Value;
            begin
               G := (case Op is
                       when Area => [Y, Y * Y, B + 2.0 * Z * Y, 0.0],
                       when Perimeter => [1.0, 2.0 * Y * Z / H, 2.0 * H, 0.0],
                       when others => [1.0, 2.0 * Y, 2.0 * Z, 0.0]);
            end;
            O (2) := 0.0;
            return Unc.Propagate
              (Nominal.Value, [Item.Bottom_Width, Item.Trap_Slope, Depth], G, Corr, L, O,
               [To_Text ("bottom_width"), To_Text ("side_slope"), To_Text ("depth")]);
         when Triangular =>
            H := Plain.Math.Hypot (1.0, Item.Tri_Slope.Value);
            declare
               Z : constant Real := Item.Tri_Slope.Value;
            begin
               G := (case Op is
                       when Area => [Y * Y, 2.0 * Z * Y, 0.0, 0.0],
                       when Perimeter => [2.0 * Y * Z / H, 2.0 * H, 0.0, 0.0],
                       when others => [2.0 * Y, 2.0 * Z, 0.0, 0.0]);
            end;
            return Unc.Propagate
              (Nominal.Value, [Item.Tri_Slope, Depth], G, Corr, L, O,
               [To_Text ("side_slope"), To_Text ("depth")]);
         when Circular =>
            return (False, No_Value_Error ("circular uncertain section is not available"));
      end case;
   end Evaluate;

   function Size (Item : Measured_Section) return Positive is
     (case Item.Kind is
         when Trapezoidal => 3,
         when others => 2);

   function Flow_Area (Item : Measured_Section; Depth : Measured) return Result is
     (Evaluate (Area, Item, Depth, Unc.Identity (Size (Item))));
   function Flow_Area (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result is (Evaluate (Area, Item, Depth, Corr));
   function Wetted_Perimeter (Item : Measured_Section; Depth : Measured) return Result is
     (Evaluate (Perimeter, Item, Depth, Unc.Identity (Size (Item))));
   function Wetted_Perimeter (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result is (Evaluate (Perimeter, Item, Depth, Corr));
   function Top_Width (Item : Measured_Section; Depth : Measured) return Result is
     (Evaluate (Top, Item, Depth, Unc.Identity (Size (Item))));
   function Top_Width (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result is (Evaluate (Top, Item, Depth, Corr));
   function Hydraulic_Radius (Item : Measured_Section; Depth : Measured) return Result is
     (Evaluate (Radius, Item, Depth, Unc.Identity (Size (Item))));
   function Hydraulic_Radius (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result is (Evaluate (Radius, Item, Depth, Corr));
   function Centroid_Depth (Item : Measured_Section; Depth : Measured) return Result is
     (Evaluate (Centroid, Item, Depth, Unc.Identity (Size (Item))));
   function Centroid_Depth (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result is (Evaluate (Centroid, Item, Depth, Corr));
end Ricemath_Fluid_Channel.Section_Uncertain;
