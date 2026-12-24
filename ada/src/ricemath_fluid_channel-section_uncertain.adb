package body Ricemath_Fluid_Channel.Section_Uncertain with SPARK_Mode => Off is
   use Plain.Shapes;
   type Operation is (Area, Perimeter, Top);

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
         when Top => Plain.Top_Width (S, Y));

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
      --  Depth is the last input; its range is y > 0.
      case Item.Kind is
         when Rectangular =>
            G := (case Op is
                    when Area => [Y, Item.Width.Value, 0.0, 0.0],
                    when Perimeter => [1.0, 2.0, 0.0, 0.0],
                    when Top => [1.0, 0.0, 0.0, 0.0]);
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
                       when Top => [1.0, 2.0 * Y, 2.0 * Z, 0.0]);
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
                       when Top => [2.0 * Y, 2.0 * Z, 0.0, 0.0]);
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
end Ricemath_Fluid_Channel.Section_Uncertain;
