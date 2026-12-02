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
        fn bits(self) -> u64 {
            self.to_bits()
        }
    }
    impl Bits for f32 {
        fn bits(self) -> u64 {
            u64::from(self.to_bits())
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Outcome {
        code: i32,
        bits: u64,
    }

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
    fn number<T: Float>(s: &str) -> T {
        T::from_f64(s.parse::<f64>().unwrap())
    }

    fn read<T: Float>(text: &str) -> Vec<Row<'_, T>> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        assert_eq!(
            lines.next().unwrap(),
            "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\terror\to\to_dec\tscale\tk\tx\tmono"
        );
        lines
            .filter_map(|line| {
                let mut fields = line.split('\t');
                let function = fields.next().unwrap();
                if !COUNTS.iter().any(|&(name, _, _)| name == function) {
                    return None;
                }
                let f: Vec<_> = line.split('\t').collect();
                assert_eq!(f.len(), 17);
                let mut a = [T::ZERO; 8];
                for (slot, value) in a.iter_mut().zip(f[2..10].iter().filter(|&&v| v != "-")) {
                    *slot = number(value);
                }
                let (body, steps) = f[1]
                    .split_once('@')
                    .map_or((f[1], 0), |(b, n)| (b, n.parse().unwrap()));
                let mut parts = body.split('/');
                let shape = parts.next().unwrap();
                let mut d = [T::ZERO; 2];
                for (slot, value) in d.iter_mut().zip(parts) {
                    *slot = number(value);
                }
                Some(Row {
                    function,
                    variant: f[1],
                    error: f[10],
                    a,
                    shape,
                    d,
                    steps,
                })
            })
            .collect()
    }
    impl<T: Float> Row<'_, T> {
        fn section(&self) -> (Section<T>, RmFluidchannelSection<T>) {
            let [x, y] = self.d;
            let mut c = RmFluidchannelSection {
                width: T::ZERO,
                bottom_width: T::ZERO,
                side_slope: T::ZERO,
                diameter: T::ZERO,
                kind: 0,
            };
            let s = match self.shape {
                "rect" => {
                    c.width = x;
                    Section::Rectangular { width: x }
                }
                "trap" => {
                    c.kind = 1;
                    c.bottom_width = x;
                    c.side_slope = y;
                    Section::Trapezoidal {
                        bottom_width: x,
                        side_slope: y,
                    }
                }
                "tri" => {
                    c.kind = 2;
                    c.side_slope = x;
                    Section::Triangular { side_slope: x }
                }
                "circ" => {
                    c.kind = 3;
                    c.diameter = x;
                    Section::Circular { diameter: x }
                }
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
            (
                Culvert {
                    barrel,
                    length: self.a[1],
                    n: self.a[2],
                    entrance_loss: self.a[3],
                },
                RmFluidchannelCulvert {
                    diameter,
                    span,
                    rise,
                    barrel: kind,
                    length: self.a[1],
                    n: self.a[2],
                    entrance_loss: self.a[3],
                },
            )
        }
        fn reach(&self) -> RmFluidchannelReach<T> {
            RmFluidchannelReach {
                discharge: self.a[0],
                n: self.a[1],
                slope: self.a[2],
                k: self.a[3],
                g: self.a[4],
            }
        }
    }

    // Independent C parameter positions, zero based; grouped struct fields share a position.
    fn position(function: &str, name: &str) -> i32 {
        if function.starts_with("culvert_") {
            return match name {
                "diameter" | "span" | "rise" | "length" | "n" | "entrance_loss" => 0,
                "discharge" => 1,
                "k" => 2,
                "g" => 3,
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
            return i32::try_from(
                names
                    .iter()
                    .position(|&n| n == name)
                    .expect("unknown weir error"),
            )
            .unwrap();
        }
        if ["width", "bottom_width", "side_slope", "diameter"].contains(&name) {
            return 0;
        }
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
            "flow_area" | "wetted_perimeter" | "top_width" | "hydraulic_radius"
            | "centroid_depth" => &["depth"],
            "froude_number" | "specific_energy" | "alternate_depth" | "specific_force"
            | "sequent_depth" | "jump_head_loss" => &["depth", "discharge", "g"],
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
        i32::try_from(
            names
                .iter()
                .position(|&n| n == name)
                .unwrap_or_else(|| panic!("unknown error {function}:{name}")),
        )
        .unwrap()
            + 1
    }
    fn expected_error(function: &str, e: &Error) -> (i32, String) {
        let (kind, name, label) = match e {
            Error::InvalidInput { name, .. } => (1, Some(*name), "InvalidInput"),
            Error::OutOfRange { name, .. } => (2, Some(*name), "OutOfRange"),
            Error::NoValue { .. } => (3, None, "NoValue"),
            Error::NoConvergence { .. } => (4, None, "NoConvergence"),
            _ => (7, None, "Unknown"),
        };
        name.map_or((kind, label.to_string()), |n| {
            (
                kind + 256 * (position(function, n) + 1),
                format!("{label}:{n}"),
            )
        })
    }

    macro_rules! select {
        (double, $d:ident, $s:ident) => {
            $d
        };
        (single, $d:ident, $s:ident) => {
            $s
        };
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
            (section::flow_area, rm_fluidchannel_flow_area, rm_fluidchannel_flow_area_f32, section, [0], 79, 17),
            (section::wetted_perimeter, rm_fluidchannel_wetted_perimeter, rm_fluidchannel_wetted_perimeter_f32, section, [0], 79, 17),
            (section::top_width, rm_fluidchannel_top_width, rm_fluidchannel_top_width_f32, section, [0], 79, 17),
            (section::hydraulic_radius, rm_fluidchannel_hydraulic_radius, rm_fluidchannel_hydraulic_radius_f32, section, [0], 79, 17),
            (section::centroid_depth, rm_fluidchannel_centroid_depth, rm_fluidchannel_centroid_depth_f32, section, [0], 79, 17),
            (critical::froude_number, rm_fluidchannel_froude_number, rm_fluidchannel_froude_number_f32, section, [0, 1, 2], 146, 22),
            (critical::critical_depth, rm_fluidchannel_critical_depth, rm_fluidchannel_critical_depth_f32, section, [0, 1], 75, 19),
            (energy::specific_energy, rm_fluidchannel_specific_energy, rm_fluidchannel_specific_energy_f32, section, [0, 1, 2], 129, 22),
            (energy::alternate_depth, rm_fluidchannel_alternate_depth, rm_fluidchannel_alternate_depth_f32, section, [0, 1, 2], 91, 29),
            (jump::specific_force, rm_fluidchannel_specific_force, rm_fluidchannel_specific_force_f32, section, [0, 1, 2], 127, 22),
            (jump::sequent_depth, rm_fluidchannel_sequent_depth, rm_fluidchannel_sequent_depth_f32, section, [0, 1, 2], 92, 27),
            (jump::jump_head_loss, rm_fluidchannel_jump_head_loss, rm_fluidchannel_jump_head_loss_f32, section, [0, 1, 2], 92, 27),
            (weir::rectangular_weir_discharge, rm_fluidchannel_rectangular_weir_discharge, rm_fluidchannel_rectangular_weir_discharge_f32, numbers, [0, 1, 2, 3], 25, 15),
            (weir::v_notch_weir_discharge, rm_fluidchannel_v_notch_weir_discharge, rm_fluidchannel_v_notch_weir_discharge_f32, numbers, [0, 1, 2, 3], 32, 16),
            (weir::broad_crested_weir_discharge, rm_fluidchannel_broad_crested_weir_discharge, rm_fluidchannel_broad_crested_weir_discharge_f32, numbers, [0, 1, 2, 3], 25, 15),
            (weir::rectangular_weir_head, rm_fluidchannel_rectangular_weir_head, rm_fluidchannel_rectangular_weir_head_f32, numbers, [0, 1, 2, 3], 23, 15),
            (uniform::manning_discharge, rm_fluidchannel_manning_discharge, rm_fluidchannel_manning_discharge_f32, section, [0, 1, 2, 3], 131, 26),
            (uniform::chezy_discharge, rm_fluidchannel_chezy_discharge, rm_fluidchannel_chezy_discharge_f32, section, [0, 1, 2], 127, 22),
            (uniform::critical_slope, rm_fluidchannel_critical_slope, rm_fluidchannel_critical_slope_f32, section, [0, 1, 2, 3], 55, 27),
            (normal::normal_depth, rm_fluidchannel_normal_depth, rm_fluidchannel_normal_depth_f32, section, [0, 1, 2, 3], 83, 34),
            (normal::chezy_normal_depth, rm_fluidchannel_chezy_normal_depth, rm_fluidchannel_chezy_normal_depth_f32, section, [0, 1, 2], 79, 30),
            (gvf::friction_slope, rm_fluidchannel_friction_slope, rm_fluidchannel_friction_slope_f32, section, [0, 1, 2, 3], 88, 26),
            (gvf::gvf_slope, rm_fluidchannel_gvf_slope, rm_fluidchannel_gvf_slope_f32, section, [0, 1, 2, 3, 4, 5], 157, 33),
            (gvf::direct_step_length, rm_fluidchannel_direct_step_length, rm_fluidchannel_direct_step_length_f32, steps, [0, 1, 2, 3, 4], 123, 39),
            (step::standard_step_depth, rm_fluidchannel_standard_step_depth, rm_fluidchannel_standard_step_depth_f32, reach, [0, 1, 2, 3, 4, 5, 6], 121, 60),
            (culvert::culvert_full_flow_loss, rm_fluidchannel_culvert_full_flow_loss, rm_fluidchannel_culvert_full_flow_loss_f32, culvert, [0, 4, 5], 48, 24),
            (culvert::culvert_outlet_control_headwater, rm_fluidchannel_culvert_outlet_control_headwater, rm_fluidchannel_culvert_outlet_control_headwater_f32, culvert, [0, 4, 5, 6, 7], 78, 30),
        } };
    }
    macro_rules! dispatch {
        ($name:ident, $t:ty, $precision:ident; $(($module:ident::$core:ident, $d:ident, $s:ident, $shape:ident, [$($i:literal),*], $n:literal, $e:literal)),* $(,)?) => {
            fn $name(r: &Row<'_, $t>, run: bool) -> (Option<Result<$t, Error>>, Outcome) {
                let mut out = <$t as Float>::from_f64(MARKER);
                match r.function {
                    $(stringify!($core) => invoke!($shape, $module::$core, select!($precision, $d, $s), r, out, run, [$($i),*]),)*
                    _ => panic!("uncovered function {}", r.function),
                }
            }
        };
    }
    macro_rules! counts {
        (; $(($module:ident::$core:ident, $d:ident, $s:ident, $shape:ident, $args:tt, $n:literal, $e:literal)),* $(,)?) => {
            const COUNTS: &[(&str, usize, usize)] = &[$((stringify!($core), $n, $e)),*];
        };
    }
    table!(dispatch, call64, f64, double);
    table!(dispatch, call32, f32, single);
    table!(counts,);

    fn replay_file<T: Bits>(
        file: &str,
        text: &str,
        call: impl Fn(&Row<'_, T>, bool) -> (Option<Result<T, Error>>, Outcome),
    ) {
        let rows = read::<T>(text);
        let mut failures = Vec::new();
        let mut counts = std::collections::HashMap::new();
        let mut dx = 0;
        let mut direct_n = 0;
        for row in &rows {
            let count = counts.entry(row.function).or_insert((0, 0));
            count.0 += 1;
            count.1 += usize::from(row.error != "-");
            let (core, actual) = call(row, true);
            let (expected, label) = match core.unwrap() {
                Ok(value) => (
                    Outcome {
                        code: 0,
                        bits: value.bits(),
                    },
                    "-".to_string(),
                ),
                Err(e) => {
                    let (code, label) = expected_error(row.function, &e);
                    (
                        Outcome {
                            code,
                            bits: T::from_f64(MARKER).bits(),
                        },
                        label,
                    )
                }
            };
            if row.function == "standard_step_depth" && row.error == "OutOfRange:dx" {
                dx += 1;
                assert_eq!(expected.code, 1026);
            }
            if row.function == "direct_step_length" && row.error == "InvalidInput:n" {
                direct_n += 1;
                assert_eq!(expected.code, 513);
            }
            if expected != actual || label != row.error {
                failures.push(format!(
                    "{file} {} {} {:?}: expected {expected:?}/{}, got {actual:?}/{label}",
                    row.function, row.variant, row.a, row.error
                ));
            }
        }
        for &(name, n, e) in COUNTS {
            let extra = usize::from(T::MANTISSA_DIGITS == 24 && name == "specific_energy");
            assert_eq!(counts.get(name), Some(&(n, e + extra)), "{file} {name}");
        }
        let errors: usize = counts.values().map(|c| c.1).sum();
        assert_eq!(
            (rows.len(), errors),
            (2342, 665 + usize::from(T::MANTISSA_DIGITS == 24))
        );
        assert_eq!(dx, 21);
        assert!(direct_n > 0);
        println!("{file}: {} rows ({errors} error rows)", rows.len());
        assert!(
            failures.is_empty(),
            "{} differences:\n{}",
            failures.len(),
            failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    #[test]
    fn replay() {
        replay_file("values.tsv", F64, call64);
        replay_file("values_f32.tsv", F32, call32);
    }
    #[test]
    fn threads() {
        let rows: Vec<_> = read::<f64>(F64)
            .into_iter()
            .filter(|r| {
                [
                    "froude_number",
                    "standard_step_depth",
                    "rectangular_weir_discharge",
                ]
                .contains(&r.function)
            })
            .collect();
        let expected: Vec<_> = std::thread::scope(|s| {
            s.spawn(|| rows.iter().map(|r| call64(r, false).1).collect())
                .join()
                .unwrap()
        });
        std::thread::scope(|s| {
            for start in 0..4 {
                let (rows, expected) = (&rows, &expected);
                s.spawn(move || {
                    for _ in 0..3 {
                        for offset in 0..rows.len() {
                            let i = (start + offset) % rows.len();
                            assert_eq!(
                                call64(&rows[i], false).1,
                                expected[i],
                                "row {i}: {:?}",
                                rows[i]
                            );
                        }
                    }
                });
            }
        });
    }
}
