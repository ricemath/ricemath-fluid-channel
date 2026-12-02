//! Fixture replay through the C exports and independent checks of concurrent calls.
#[cfg(test)]
mod tests {
    use ricemath_fluid_channel::{
        Barrel, Culvert, Error, Float, Section, critical, culvert, energy, gvf, jump, normal,
        section, step, uniform, weir,
    };
    use ricemath_fluid_channel_capi::*;

    const F64: &str = include_str!("../../tests/fixtures/values.tsv");
    const F32: &str = include_str!("../../tests/fixtures/values_f32.tsv");
    const MARKER: f64 = -9876.5;

    trait Bits: Float {
        fn bits(self) -> u64;
    }
    impl Bits for f64 {
        fn bits(self) -> u64 { self.to_bits() }
    }
    impl Bits for f32 {
        fn bits(self) -> u64 { u64::from(self.to_bits()) }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Outcome { code: i32, bits: u64 }

    #[derive(Debug)]
    struct Row<'a, T> {
        function: &'a str,
        variant: &'a str,
        error: &'a str,
        a: [T; 8],
        shape: &'a str,
        d: [T; 2],
        steps: u32,
    }
    fn number<T: Float>(s: &str) -> T { T::from_f64(s.parse::<f64>().unwrap()) }

    fn read<T: Float>(text: &str) -> Vec<Row<'_, T>> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        assert_eq!(lines.next().unwrap(), "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\terror\to\to_dec\tscale\tk\tx\tmono");
        lines.filter_map(|line| {
            let mut fields = line.split('\t');
            let function = fields.next().unwrap();
            if !COUNTS.iter().any(|&(name, _, _)| name == function) { return None; }
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 17);
            let mut a = [T::ZERO; 8];
            for (slot, value) in a.iter_mut().zip(f[2..10].iter().filter(|&&v| v != "-")) {
                *slot = number(value);
            }
            let (body, steps) = f[1].split_once('@').map_or((f[1], 0), |(b, n)| (b, n.parse().unwrap()));
            let mut parts = body.split('/');
            let shape = parts.next().unwrap();
            let mut d = [T::ZERO; 2];
            for (slot, value) in d.iter_mut().zip(parts) { *slot = number(value); }
            Some(Row { function, variant: f[1], error: f[10], a, shape, d, steps })
        }).collect()
    }
    impl<T: Float> Row<'_, T> {
        fn section(&self) -> (Section<T>, RmFluidchannelSection<T>) {
            let [x, y] = self.d;
            let mut c = RmFluidchannelSection {
                width: T::ZERO, bottom_width: T::ZERO, side_slope: T::ZERO,
                diameter: T::ZERO, kind: 0,
            };
            let s = match self.shape {
                "rect" => { c.width = x; Section::Rectangular { width: x } }
                "trap" => { c.kind = 1; c.bottom_width = x; c.side_slope = y;
                    Section::Trapezoidal { bottom_width: x, side_slope: y } }
                "tri" => { c.kind = 2; c.side_slope = x; Section::Triangular { side_slope: x } }
                "circ" => { c.kind = 3; c.diameter = x; Section::Circular { diameter: x } }
                _ => panic!("bad section {}", self.variant),
            };
            (s, c)
        }
        fn culvert(&self) -> (Culvert<T>, RmFluidchannelCulvert<T>) {
            let [x, y] = self.d;
            let (barrel, kind, diameter, span, rise) = match self.shape {
                "circ" => (Barrel::Circular { diameter: x }, 0, x, T::ZERO, T::ZERO),
                "box" => (Barrel::Box { span: x, rise: y }, 1, T::ZERO, x, y),
                _ => panic!("bad barrel {}", self.variant),
            };
            (Culvert { barrel, length: self.a[1], n: self.a[2], entrance_loss: self.a[3] },
             RmFluidchannelCulvert { diameter, span, rise, barrel: kind,
                 length: self.a[1], n: self.a[2], entrance_loss: self.a[3] })
        }
        fn reach(&self) -> RmFluidchannelReach<T> {
            RmFluidchannelReach { discharge: self.a[0], n: self.a[1], slope: self.a[2], k: self.a[3], g: self.a[4] }
        }
    }

    // Independent C parameter positions, zero based; grouped struct fields share a position.
    fn position(function: &str, name: &str) -> i32 {
        if function.starts_with("culvert_") {
            return match name {
                "diameter" | "span" | "rise" | "length" | "n" | "entrance_loss" => 0,
                "discharge" => 1, "k" => 2, "g" => 3,
                "outlet_depth" if function == "culvert_outlet_control_headwater" => 4,
                "slope" if function == "culvert_outlet_control_headwater" => 5,
                _ => panic!("unknown error {function}:{name}"),
            };
        }
        if function.contains("weir") {
            let names = match function {
                "v_notch_weir_discharge" => ["angle", "head", "cd", "g"],
                "rectangular_weir_head" => ["width", "discharge", "cd", "g"],
                _ => ["width", "head", "cd", "g"],
            };
            return i32::try_from(names.iter().position(|&n| n == name).expect("unknown weir error")).unwrap();
        }
        if ["width", "bottom_width", "side_slope", "diameter"].contains(&name) { return 0; }
        if ["direct_step_length", "standard_step_depth"].contains(&function) {
            return match (function, name) {
                (_, "discharge" | "n" | "slope" | "k" | "g") => 1,
                ("direct_step_length", "depth_start") | ("standard_step_depth", "depth") => 2,
                ("direct_step_length", "depth_end") | ("standard_step_depth", "dx") => 3,
                ("direct_step_length", "steps") => 4,
                _ => panic!("unknown error {function}:{name}"),
            };
        }
        let names: &[&str] = match function {
            "flow_area" | "wetted_perimeter" | "top_width" | "hydraulic_radius" | "centroid_depth" => &["depth"],
            "froude_number" | "specific_energy" | "alternate_depth" | "specific_force" | "sequent_depth" | "jump_head_loss" => &["depth", "discharge", "g"],
            "critical_depth" => &["discharge", "g"],
            "manning_discharge" => &["depth", "n", "slope", "k"],
            "chezy_discharge" => &["depth", "c", "slope"],
            "critical_slope" => &["discharge", "n", "k", "g"],
            "normal_depth" => &["discharge", "n", "slope", "k"],
            "chezy_normal_depth" => &["discharge", "c", "slope"],
            "friction_slope" => &["depth", "discharge", "n", "k"],
            "gvf_slope" => &["depth", "discharge", "n", "slope", "k", "g"],
            _ => panic!("unknown function {function}"),
        };
        i32::try_from(names.iter().position(|&n| n == name).unwrap_or_else(|| panic!("unknown error {function}:{name}"))).unwrap() + 1
    }
    fn expected_error(function: &str, e: &Error) -> (i32, String) {
        let (kind, name, label) = match e {
            Error::InvalidInput { name, .. } => (1, Some(*name), "InvalidInput"),
            Error::OutOfRange { name, .. } => (2, Some(*name), "OutOfRange"),
            Error::NoValue { .. } => (3, None, "NoValue"),
            Error::NoConvergence { .. } => (4, None, "NoConvergence"),
            _ => (7, None, "Unknown"),
        };
        name.map_or((kind, label.to_string()), |n| (kind + 256 * (position(function, n) + 1), format!("{label}:{n}")))
    }

    macro_rules! select {
        (double, $d:ident, $s:ident) => { $d };
        (single, $d:ident, $s:ident) => { $s };
    }
    macro_rules! invoke {
        (@run $core:path, $c:expr, $out:ident, $run:ident; [$($a:expr),*]; [$($b:expr),*]) => {{
            let expected = $run.then(|| $core($($a),*));
            let function = $c;
            // SAFETY: all pointers borrow aligned live locals; output is exclusively borrowed and detail is null.
            let code = unsafe { function($($b,)* &raw mut $out, core::ptr::null_mut()) };
            (expected, Outcome { code, bits: $out.bits() })
        }};
        (section, $core:path, $c:expr, $r:ident, $out:ident, $run:ident, [$($i:literal),*]) => {{
            let (s, c) = $r.section();
            invoke!(@run $core, $c, $out, $run; [s, $($r.a[$i]),*]; [&raw const c, $($r.a[$i]),*])
        }};
        (numbers, $core:path, $c:expr, $r:ident, $out:ident, $run:ident, [$($i:literal),*]) => {
            invoke!(@run $core, $c, $out, $run; [$($r.a[$i]),*]; [$($r.a[$i]),*])
        };
        (culvert, $core:path, $c:expr, $r:ident, $out:ident, $run:ident, [$($i:literal),*]) => {{
            let (s, c) = $r.culvert();
            invoke!(@run $core, $c, $out, $run; [s, $($r.a[$i]),*]; [&raw const c, $($r.a[$i]),*])
        }};
        (reach, $core:path, $c:expr, $r:ident, $out:ident, $run:ident, [$($i:literal),*]) => {{
            let (s, c) = $r.section(); let reach = $r.reach();
            invoke!(@run $core, $c, $out, $run; [s, $($r.a[$i]),*]; [&raw const c, &raw const reach, $r.a[5], $r.a[6]])
        }};
        (steps, $core:path, $c:expr, $r:ident, $out:ident, $run:ident, [$($i:literal),*]) => {{
            let (s, c) = $r.section(); let reach = $r.reach();
            invoke!(@run $core, $c, $out, $run; [s, $($r.a[$i],)* [$r.a[5], $r.a[6]], $r.steps]; [&raw const c, &raw const reach, $r.a[5], $r.a[6], $r.steps])
        }};
    }
    macro_rules! table {
        ($emit:ident, $($prefix:tt)*) => { $emit! { $($prefix)*;
