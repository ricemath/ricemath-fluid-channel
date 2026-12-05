//! Fixture replay through the C exports and independent checks of concurrent calls.
#[cfg(test)]
mod tests {
    use core::ffi::c_char;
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
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Outcome {
        code: i32,
        bits: u64,
        detail: RmFluidchannelErrorDetail,
    }

    fn used_detail() -> RmFluidchannelErrorDetail {
        RmFluidchannelErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: u64::MAX,
            found: u64::MAX,
            index: u64::MAX,
            expected_value: -1.0,
            found_value: -1.0,
            field: [c_char::from_ne_bytes([0x5A]); 32],
            reason: [c_char::from_ne_bytes([0x5A]); 128],
        }
    }
    const ZERO_DETAIL: RmFluidchannelErrorDetail = RmFluidchannelErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    fn detail_text(bytes: &[c_char]) -> String {
        let end = bytes.iter().position(|&b| b == 0).unwrap();
        assert!(bytes.iter().skip(end).all(|&b| b == 0));
        String::from_utf8(bytes.iter().take(end).map(|b| b.to_ne_bytes()[0]).collect()).unwrap()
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

    fn from_like<T: Float>(_: T, n: f64) -> T {
        T::from_f64(n)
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

    // Independent (function, error field, zero-based C parameter) table.
    macro_rules! positions {
        ($($functions:pat => {$($names:pat => $position:expr),*}),* $(,)?) => {
            fn position(function: &str, name: &str) -> i32 {
                if !function.contains("weir") && !function.starts_with("culvert_")
                    && ["width", "bottom_width", "side_slope", "diameter"].contains(&name) {
                    return 0;
                }
                match (function, name) {
                    $($(($functions, $names) => $position,)*)*
                    _ => panic!("unknown error {function}:{name}"),
                }
            }
        };
    }
    positions! {
        "manning_roughness" => {"depth" => 1, "discharge" => 2, "slope" => 3, "k" => 4},
        "chezy_coefficient" => {"depth" => 1, "discharge" => 2, "slope" => 3},
        "mean_boundary_shear_stress" => {"depth" => 1, "slope" => 2, "density" => 3, "g" => 4},
        "trapezoidal_weir_discharge" => {"width" => 0, "side_slope" => 1, "head" => 2, "cd" => 3, "g" => 4},
        "trapezoidal_weir_head" => {"width" => 0, "side_slope" => 1, "discharge" => 2, "cd" => 3, "g" => 4},
        "v_notch_weir_head" => {"angle" => 0, "discharge" => 1, "cd" => 2, "g" => 3},
        "profile_class" => {"depth" => 1, "discharge" => 2, "n" => 3, "slope" => 4, "k" => 5, "g" => 6},
        "standard_step_profile" => {"depth" => 2, "stations" => 3, "discharge" => 1, "n" => 1, "slope" => 1, "k" => 1, "g" => 1, "dx" => -1, "depths" => 5},
        "flow_area" | "wetted_perimeter" | "top_width" | "hydraulic_radius" | "centroid_depth" => {"depth" => 1},
        "froude_number" | "specific_energy" | "alternate_depth" | "specific_force" | "sequent_depth" | "jump_head_loss" => {"depth" => 1, "discharge" => 2, "g" => 3},
        "critical_depth" => {"discharge" => 1, "g" => 2},
        "manning_discharge" => {"depth" => 1, "n" => 2, "slope" => 3, "k" => 4},
        "chezy_discharge" => {"depth" => 1, "c" => 2, "slope" => 3},
        "critical_slope" => {"discharge" => 1, "n" => 2, "k" => 3, "g" => 4},
        "normal_depth" => {"discharge" => 1, "n" => 2, "slope" => 3, "k" => 4},
        "chezy_normal_depth" => {"discharge" => 1, "c" => 2, "slope" => 3},
        "friction_slope" => {"depth" => 1, "discharge" => 2, "n" => 3, "k" => 4},
        "gvf_slope" => {"depth" => 1, "discharge" => 2, "n" => 3, "slope" => 4, "k" => 5, "g" => 6},
        "direct_step_length" => {"discharge" | "n" | "slope" | "k" | "g" => 1, "depth_start" => 2, "depth_end" => 3, "steps" => 4},
        "standard_step_depth" => {"discharge" | "n" | "slope" | "k" | "g" => 1, "depth" => 2, "dx" => 3},
        "rectangular_weir_discharge" | "broad_crested_weir_discharge" => {"width" => 0, "head" => 1, "cd" => 2, "g" => 3},
        "v_notch_weir_discharge" => {"angle" => 0, "head" => 1, "cd" => 2, "g" => 3},
        "rectangular_weir_head" => {"width" => 0, "discharge" => 1, "cd" => 2, "g" => 3},
        "culvert_full_flow_loss" => {"diameter" | "span" | "rise" | "length" | "n" | "entrance_loss" => 0, "discharge" => 1, "k" => 2, "g" => 3},
        "culvert_outlet_control_headwater" => {"diameter" | "span" | "rise" | "length" | "n" | "entrance_loss" => 0, "discharge" => 1, "k" => 2, "g" => 3, "outlet_depth" => 4, "slope" => 5},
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
            let mut detail = used_detail();
            let mut fresh_out = $out;
            // SAFETY: pointers borrow aligned live locals; output and detail are exclusive and disjoint.
            let code = unsafe { function($($b,)* &raw mut $out, &raw mut detail) };
            if expected.as_ref().is_some_and(Result::is_err) {
                let before = fresh_out.bits();
                // SAFETY: input locals remain live; fresh output is exclusive and detail is null.
                let again = unsafe { function($($b,)* &raw mut fresh_out, core::ptr::null_mut()) };
                assert_eq!(again, code);
                assert_eq!(fresh_out.bits(), before);
            }
            (expected, Outcome { code, bits: $out.bits(), detail })
        }};
        (classification, $core:path, $c:expr, $r:ident, $out:ident, $run:ident, [$($i:literal),*]) => {{
            let (section, c) = $r.section();
            let expected = $run.then(|| $core(section, $($r.a[$i]),*).map(|p| {
                use gvf::Profile::{M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3};
                let (_, n) = [M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3].iter().zip(1..).find(|(v, _)| **v == p).unwrap();
                Float::from_f64(f64::from(n))
            }));
            let mut value = -9876;
            let mut detail = used_detail();
            // SAFETY: disjoint live locals.
            let code = unsafe { $c(&c, $($r.a[$i],)* &raw mut value, &raw mut detail) };
            if code == 0 { $out = Float::from_f64(f64::from(value)); }
            (expected, Outcome { code, bits: $out.bits(), detail })
        }};
        (profile, $core:path, $c:expr, $r:ident, $out:ident, $run:ident, [$($i:literal),*]) => {{
            let (section, c) = $r.section(); let r = $r.reach();
            let reach = step::Reach { discharge: r.discharge, n: r.n, slope: r.slope, k: r.k, g: r.g };
            let mut xs = Vec::new(); let mut i = 0;
            while f64::from(i) < $r.a[7].to_f64() { i += 1; xs.push(from_like($out, f64::from(i)) * $r.a[6]); }
            let mut depths = vec![$out; xs.len()]; let mut expected_depths = depths.clone();
            let expected = $run.then(|| $core(section, reach, $r.a[5], &xs, &mut expected_depths).map(|()| expected_depths.last().copied().unwrap_or($out)));
            let mut detail = used_detail();
            // SAFETY: disjoint live buffers of the stated lengths.
            let code = unsafe { $c(&c, &r, $r.a[5], xs.as_ptr(), xs.len(), depths.len(), depths.as_mut_ptr(), &raw mut detail) };
            if code == 0 { $out = *depths.last().unwrap(); }
            assert_eq!(depths.iter().map(|v| v.bits()).collect::<Vec<_>>(), expected_depths.iter().map(|v| v.bits()).collect::<Vec<_>>());
            (expected, Outcome { code, bits: $out.bits(), detail })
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
            (uniform::manning_roughness, rm_fluidchannel_manning_roughness, rm_fluidchannel_manning_roughness_f32, section, [0, 1, 2, 3], ["section", "depth", "discharge", "slope", "k", "out"], 37, 29),
            (uniform::chezy_coefficient, rm_fluidchannel_chezy_coefficient, rm_fluidchannel_chezy_coefficient_f32, section, [0, 1, 2], ["section", "depth", "discharge", "slope", "out"], 33, 25),
            (uniform::mean_boundary_shear_stress, rm_fluidchannel_mean_boundary_shear_stress, rm_fluidchannel_mean_boundary_shear_stress_f32, section, [0, 1, 2, 3], ["section", "depth", "slope", "density", "g", "out"], 37, 28),
            (weir::trapezoidal_weir_discharge, rm_fluidchannel_trapezoidal_weir_discharge, rm_fluidchannel_trapezoidal_weir_discharge_f32, numbers, [0, 1, 2, 3, 4], ["width", "side_slope", "head", "cd", "g", "out"], 11, 3),
            (weir::trapezoidal_weir_head, rm_fluidchannel_trapezoidal_weir_head, rm_fluidchannel_trapezoidal_weir_head_f32, numbers, [0, 1, 2, 3, 4], ["width", "side_slope", "discharge", "cd", "g", "out"], 11, 3),
            (weir::v_notch_weir_head, rm_fluidchannel_v_notch_weir_head, rm_fluidchannel_v_notch_weir_head_f32, numbers, [0, 1, 2, 3], ["angle", "discharge", "cd", "g", "out"], 11, 3),
            (gvf::profile_class, rm_fluidchannel_profile_class, rm_fluidchannel_profile_class_f32, classification, [0, 1, 2, 3, 4, 5], ["section", "depth", "discharge", "n", "slope", "k", "g", "out"], 86, 6),
            (step::standard_step_profile, rm_fluidchannel_standard_step_profile, rm_fluidchannel_standard_step_profile_f32, profile, [], ["section", "reach", "depth", "stations", "stations_len", "depths_len", "out"], 28, 4),
            (section::flow_area, rm_fluidchannel_flow_area, rm_fluidchannel_flow_area_f32, section, [0], ["section", "depth", "out"], 79, 17),
            (section::wetted_perimeter, rm_fluidchannel_wetted_perimeter, rm_fluidchannel_wetted_perimeter_f32, section, [0], ["section", "depth", "out"], 79, 17),
            (section::top_width, rm_fluidchannel_top_width, rm_fluidchannel_top_width_f32, section, [0], ["section", "depth", "out"], 79, 17),
            (section::hydraulic_radius, rm_fluidchannel_hydraulic_radius, rm_fluidchannel_hydraulic_radius_f32, section, [0], ["section", "depth", "out"], 79, 17),
            (section::centroid_depth, rm_fluidchannel_centroid_depth, rm_fluidchannel_centroid_depth_f32, section, [0], ["section", "depth", "out"], 79, 17),
            (critical::froude_number, rm_fluidchannel_froude_number, rm_fluidchannel_froude_number_f32, section, [0, 1, 2], ["section", "depth", "discharge", "g", "out"], 146, 22),
            (critical::critical_depth, rm_fluidchannel_critical_depth, rm_fluidchannel_critical_depth_f32, section, [0, 1], ["section", "discharge", "g", "out"], 75, 19),
            (energy::specific_energy, rm_fluidchannel_specific_energy, rm_fluidchannel_specific_energy_f32, section, [0, 1, 2], ["section", "depth", "discharge", "g", "out"], 129, 22),
            (energy::alternate_depth, rm_fluidchannel_alternate_depth, rm_fluidchannel_alternate_depth_f32, section, [0, 1, 2], ["section", "depth", "discharge", "g", "out"], 91, 29),
            (jump::specific_force, rm_fluidchannel_specific_force, rm_fluidchannel_specific_force_f32, section, [0, 1, 2], ["section", "depth", "discharge", "g", "out"], 127, 22),
            (jump::sequent_depth, rm_fluidchannel_sequent_depth, rm_fluidchannel_sequent_depth_f32, section, [0, 1, 2], ["section", "depth", "discharge", "g", "out"], 92, 27),
            (jump::jump_head_loss, rm_fluidchannel_jump_head_loss, rm_fluidchannel_jump_head_loss_f32, section, [0, 1, 2], ["section", "depth", "discharge", "g", "out"], 92, 27),
            (weir::rectangular_weir_discharge, rm_fluidchannel_rectangular_weir_discharge, rm_fluidchannel_rectangular_weir_discharge_f32, numbers, [0, 1, 2, 3], ["width", "head", "cd", "g", "out"], 25, 15),
            (weir::v_notch_weir_discharge, rm_fluidchannel_v_notch_weir_discharge, rm_fluidchannel_v_notch_weir_discharge_f32, numbers, [0, 1, 2, 3], ["angle", "head", "cd", "g", "out"], 32, 16),
            (weir::broad_crested_weir_discharge, rm_fluidchannel_broad_crested_weir_discharge, rm_fluidchannel_broad_crested_weir_discharge_f32, numbers, [0, 1, 2, 3], ["width", "head", "cd", "g", "out"], 25, 15),
            (weir::rectangular_weir_head, rm_fluidchannel_rectangular_weir_head, rm_fluidchannel_rectangular_weir_head_f32, numbers, [0, 1, 2, 3], ["width", "discharge", "cd", "g", "out"], 23, 15),
            (uniform::manning_discharge, rm_fluidchannel_manning_discharge, rm_fluidchannel_manning_discharge_f32, section, [0, 1, 2, 3], ["section", "depth", "n", "slope", "k", "out"], 131, 26),
            (uniform::chezy_discharge, rm_fluidchannel_chezy_discharge, rm_fluidchannel_chezy_discharge_f32, section, [0, 1, 2], ["section", "depth", "c", "slope", "out"], 127, 22),
            (uniform::critical_slope, rm_fluidchannel_critical_slope, rm_fluidchannel_critical_slope_f32, section, [0, 1, 2, 3], ["section", "discharge", "n", "k", "g", "out"], 55, 27),
            (normal::normal_depth, rm_fluidchannel_normal_depth, rm_fluidchannel_normal_depth_f32, section, [0, 1, 2, 3], ["section", "discharge", "n", "slope", "k", "out"], 83, 34),
            (normal::chezy_normal_depth, rm_fluidchannel_chezy_normal_depth, rm_fluidchannel_chezy_normal_depth_f32, section, [0, 1, 2], ["section", "discharge", "c", "slope", "out"], 79, 30),
            (gvf::friction_slope, rm_fluidchannel_friction_slope, rm_fluidchannel_friction_slope_f32, section, [0, 1, 2, 3], ["section", "depth", "discharge", "n", "k", "out"], 88, 26),
            (gvf::gvf_slope, rm_fluidchannel_gvf_slope, rm_fluidchannel_gvf_slope_f32, section, [0, 1, 2, 3, 4, 5], ["section", "depth", "discharge", "n", "slope", "k", "g", "out"], 157, 33),
            (gvf::direct_step_length, rm_fluidchannel_direct_step_length, rm_fluidchannel_direct_step_length_f32, steps, [0, 1, 2, 3, 4], ["section", "reach", "depth_start", "depth_end", "steps", "out"], 123, 39),
            (step::standard_step_depth, rm_fluidchannel_standard_step_depth, rm_fluidchannel_standard_step_depth_f32, reach, [0, 1, 2, 3, 4, 5, 6], ["section", "reach", "depth", "dx", "out"], 121, 60),
            (culvert::culvert_full_flow_loss, rm_fluidchannel_culvert_full_flow_loss, rm_fluidchannel_culvert_full_flow_loss_f32, culvert, [0, 4, 5], ["culvert", "discharge", "k", "g", "out"], 48, 24),
            (culvert::culvert_outlet_control_headwater, rm_fluidchannel_culvert_outlet_control_headwater, rm_fluidchannel_culvert_outlet_control_headwater_f32, culvert, [0, 4, 5, 6, 7], ["culvert", "discharge", "k", "g", "outlet_depth", "slope", "out"], 78, 30),
        } };
    }
    macro_rules! dispatch {
        ($name:ident, $t:ty, $precision:ident; $(($module:ident::$core:ident, $d:ident, $s:ident, $shape:ident, [$($i:literal),*], $params:tt, $n:literal, $e:literal)),* $(,)?) => {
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
        (; $(($module:ident::$core:ident, $d:ident, $s:ident, $shape:ident, $args:tt, [$($param:literal),*], $n:literal, $e:literal)),* $(,)?) => {
            const COUNTS: &[(&str, usize, usize)] = &[$((stringify!($core), $n, $e)),*];
            fn parameters(function: &str) -> &'static [&'static str] {
                match function {
                    $(stringify!($core) => &[$($param),*],)*
                    _ => panic!("uncovered function {function}"),
                }
            }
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
            let (result, actual) = call(row, true);
            let (code, bits, label, detail) = match result.unwrap() {
                Ok(value) => (0, value.bits(), "-".to_string(), ZERO_DETAIL),
                Err(e) => {
                    let (code, label) = expected_error(row.function, &e);
                    let detail = fault_of(&e, parameters(row.function)).detail();
                    assert_eq!(actual.detail.code, actual.code, "{file} {row:?}");
                    assert_eq!(actual.detail.set, 0, "{file} {row:?}");
                    let field = row.error.split_once(':').map_or("", |(_, name)| name);
                    assert_eq!(detail_text(&actual.detail.field), field, "{file} {row:?}");
                    let _ = detail_text(&actual.detail.reason);
                    (code, T::from_f64(MARKER).bits(), label, detail)
                }
            };
            let expected = Outcome { code, bits, detail };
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
            if text.contains(&format!("\n{name}\t")) {
                assert_eq!(counts.get(name), Some(&(n, e + extra)), "{file} {name}");
            }
        }
        let errors: usize = counts.values().map(|c| c.1).sum();
        if file.starts_with("values") {
            assert_eq!(
                (rows.len(), errors),
                (2342, 665 + usize::from(T::MANTISSA_DIGITS == 24))
            );
            assert_eq!(dx, 21);
            assert!(direct_n > 0);
        }
        println!("{file}: {} rows ({errors} error rows)", rows.len());
        let differences = failures.len();
        failures.truncate(20);
        assert!(
            failures.is_empty(),
            "{differences} differences:\n{}",
            failures.join("\n")
        );
    }
    #[test]
    fn replay() {
        replay_file("values.tsv", F64, call64);
        replay_file("values_f32.tsv", F32, call32);
    }
    #[test]
    fn supplemental_replay() {
        replay_file::<f64>(
            "profile_class",
            include_str!("../../tests/data/profile_class.tsv"),
            call64,
        );
        replay_file::<f32>(
            "profile_class_f32",
            include_str!("../../tests/data/profile_class_f32.tsv"),
            call32,
        );
        replay_file::<f64>(
            "step_profile",
            include_str!("../../tests/data/step_profile.tsv"),
            call64,
        );
        replay_file::<f32>(
            "step_profile_f32",
            include_str!("../../tests/data/step_profile_f32.tsv"),
            call32,
        );
        replay_file::<f64>(
            "uniform_inverse",
            include_str!("../../tests/data/uniform_inverse.tsv"),
            call64,
        );
        replay_file::<f32>(
            "uniform_inverse_f32",
            include_str!("../../tests/data/uniform_inverse_f32.tsv"),
            call32,
        );
        replay_file::<f64>(
            "weir_heads",
            include_str!("../../tests/data/weir_heads.tsv"),
            call64,
        );
        replay_file::<f32>(
            "weir_heads_f32",
            include_str!("../../tests/data/weir_heads_f32.tsv"),
            call32,
        );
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
