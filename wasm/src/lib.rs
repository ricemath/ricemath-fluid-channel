//! Numbered WebAssembly boundary for open-channel hydraulics.
macro_rules! native_tests { ($t:ident; $($i:literal, $args:expr, $expected:expr;)*) => {
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        for function in [0, 50, u32::MAX] {
            let mut out = vec![9.0];
            assert!(matches!(call::<f64>(function, &[], &mut out), Err(Fault::BadCall(_))));
            assert_eq!(out.len(), 0);
        }
        assert_eq!(rm_fluidchannel_wasm_args(16_777_217), 0);
        assert_eq!(run::<f64>(11), 100);
        rm_fluidchannel_wasm_args(0);
        STATE.with(|s| s.borrow_mut().out.push(9.0));
        assert_eq!(run::<f64>(u32::MAX), 100);
        assert_eq!(rm_fluidchannel_wasm_result_len(), 0);
    }
    #[test]
    fn names_match_c_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = source
            .lines()
            .filter(|s| s.contains("! { ") && s.contains(", rm_fluidchannel_"))
            .filter_map(|s| s.split(", ").nth(1))
            .filter_map(|s| s.strip_prefix("rm_fluidchannel_"))
            .collect();
        assert_eq!(names.len(), FUNCTION_NAMES.len());
        for (actual, expected) in FUNCTION_NAMES.iter().zip(names) {
            assert_eq!(actual.to_bytes(), expected.as_bytes());
        }
    }

    fn check<T: Float>(i: u32, args: &[f64], expected: Vec<f64>) {
        let bits = |xs: &[f64]| xs.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        let mut actual = vec![99.0];
        assert!(call::<T>(i, args, &mut actual).is_ok(), "function {i}");
        assert_eq!(bits(&actual), bits(&expected), "function {i}");
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        let status = if core::mem::size_of::<T>() == 4 {
            rm_fluidchannel_wasm_call_f32(i)
        } else { rm_fluidchannel_wasm_call(i) };
        assert_eq!(status, 0);
        STATE.with(|s| assert_eq!(bits(&s.borrow().out), bits(&actual)));
        STATE.with(|s| assert_eq!(s.borrow().detail, Some(EMPTY)));
        for bad in [args.get(..args.len().saturating_sub(1)).unwrap_or(&[]).to_vec(),
                    [args, &[0.0]].concat()] {
            STATE.with(|s| s.borrow_mut().args = bad);
            let status = run::<T>(i);
            if i != 33 { assert_eq!(status, 100); }
            assert_eq!(rm_fluidchannel_wasm_result_len(), 0);
        }
        let mut bad = args.to_vec();
        if let Some(first) = bad.first_mut() { *first = 0.0; }
        STATE.with(|s| s.borrow_mut().args = bad);
        assert_eq!(run::<T>(i), 257);
        let field = match i { 9 | 10 | 27 | 28 => "diameter", 24 | 39 => "angle", 40..=43 => "c", 44..=49 => "bottom_width", _ => "width" };
        STATE.with(|s| {
            let d = s.borrow().detail.unwrap_or(EMPTY);
            let text: Vec<_> = d.field.iter().map(|c| c.to_ne_bytes()[0]).take_while(|c| *c != 0).collect();
            assert_eq!(text, field.as_bytes());
        });
    }
    fn ok<T: core::fmt::Debug>(r: Result<T, Error>) -> T {
        assert!(r.is_ok(), "{r:?}");
        r.ok().into_iter().next().unwrap_or_else(|| std::process::abort())
    }
    #[test]
    fn core_bits_f64() { type $t = f64; $(check::<$t>($i, &$args, $expected);)* }
    #[test]
    fn core_bits_f32() { type $t = f32; $(check::<$t>($i, &$args, $expected);)* }
}
}; }
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_fluid_channel::{Error, Float, Section, gvf, step};
use ricemath_fluid_channel_capi as capi;
/// Malformed numbered call.
pub const RM_FLUIDCHANNEL_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// A malformed call or a core error with C argument positions.
#[derive(Debug)]
pub enum Fault {
    /// Invalid number, count, integer or list length.
    BadCall(&'static str),
    /// Core error encoded by the C boundary.
    Core(capi::Fault),
}
const EMPTY: capi::RmFluidchannelErrorDetail = capi::RmFluidchannelErrorDetail {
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
struct Input<'a>(&'a [f64]);
impl Input<'_> {
    fn next(&mut self) -> Result<f64, Fault> {
        let (x, rest) = self.0.split_first().ok_or(Fault::BadCall("wrong count"))?;
        self.0 = rest;
        Ok(*x)
    }
    fn integer(&mut self) -> Result<u32, Fault> {
        self.next()?
            .to_string()
            .parse()
            .map_err(|_| Fault::BadCall("expected u32"))
    }
    fn values<T: Float>(&mut self, n: usize) -> Result<Vec<T>, Fault> {
        let values = self.0.get(..n).ok_or(Fault::BadCall("wrong count"))?;
        self.0 = self.0.get(n..).ok_or(Fault::BadCall("wrong count"))?;
        Ok(values.iter().copied().map(T::from_f64).collect())
    }
}
macro_rules! read {
    (float, $a:ident) => {
        $a.next().map(T::from_f64)
    };
    (integer, $a:ident) => {
        $a.integer()
    };
    (pair, $a:ident) => {
        Ok::<_, Fault>([read!(float, $a)?, read!(float, $a)?])
    };
    (record $name:ident { $($field:ident),* }, $tag:ident, $a:ident) => {
        capi::$name { $($field: read!(float, $a)?,)* $tag: i32::try_from($a.integer()?).map_err(|_| Fault::BadCall("tag"))? }
    };
    (section, $a:ident) => {{
        let s = read!(record RmFluidchannelSection { width, bottom_width, side_slope, diameter }, kind, $a);
        capi::section_of(&s).map_err(|e| Fault::Core(capi::fault_of(&e, &["section"])))
    }};
    (culvert, $a:ident) => {{
        let c = read!(record RmFluidchannelCulvert { diameter, span, rise, length, n, entrance_loss }, barrel, $a);
        capi::culvert_of(&c).map_err(|e| Fault::Core(capi::fault_of(&e, &["culvert"])))
    }};
    (reach, $a:ident) => { Ok::<_, Fault>(step::Reach { discharge: read!(float, $a)?, n: read!(float, $a)?, slope: read!(float, $a)?, k: read!(float, $a)?, g: read!(float, $a)? }) };
    (stations, $a:ident) => {{
        let n = usize::try_from($a.integer()?).map_err(|_| Fault::BadCall("length"))?;
        $a.values::<T>(n)
    }};
    (rest, $a:ident) => {
        $a.values::<T>($a.0.len())
    };
}
fn profile_number(p: gvf::Profile) -> f64 {
    use gvf::Profile::{A2, A3, C1, C3, H2, H3, M1, M2, M3, S1, S2, S3};
    [M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3]
        .into_iter()
        .zip(0_u32..)
        .find(|(v, _)| *v == p)
        .map_or(-1.0, |(_, n)| f64::from(n))
}

fn series<T: Float>(
    section: Section<T>,
    reach: step::Reach<T>,
    depth: T,
    stations: &[T],
    mut depths: Vec<T>,
) -> Result<Vec<f64>, Error> {
    step::standard_step_profile(section, reach, depth, stations, &mut depths)?;
    Ok(depths.into_iter().map(Float::to_f64).collect())
}
macro_rules! invoke {
    (scalar, $m:ident::$f:ident, $($a:ident),*) => { ricemath_fluid_channel::$m::$f($($a),*).map(|v| vec![v.to_f64()]) };
    (profile, $m:ident::$f:ident, $($a:ident),*) => { ricemath_fluid_channel::$m::$f($($a),*).map(|v| vec![profile_number(v)]) };
    (compound, $m:ident::$f:ident, $bw:ident, $ss:ident, $bh:ident, $lw:ident, $rw:ident, $d:ident) => { ricemath_fluid_channel::$m::$f(&ricemath_fluid_channel::shapes::Compound { bottom_width: $bw, side_slope: $ss, bank_height: $bh, left_width: $lw, right_width: $rw }, $d).map(|v| vec![v.to_f64()]) };
    (conveyance, $m:ident::$f:ident, $bw:ident, $ss:ident, $bh:ident, $lw:ident, $rw:ident, $d:ident, $nm:ident, $np:ident, $k:ident) => { ricemath_fluid_channel::$m::$f(&ricemath_fluid_channel::shapes::Compound { bottom_width: $bw, side_slope: $ss, bank_height: $bh, left_width: $lw, right_width: $rw }, $d, $nm, $np, $k).map(|v| vec![v.to_f64()]) };
    (series, $m:ident::$f:ident, $s:ident, $r:ident, $d:ident, $stations:ident, $depths:ident) => { series($s, $r, $d, &$stations, $depths) };
}
macro_rules! calls {
    ($t:ident; $($i:literal, $name:literal, $m:ident::$f:ident, $out:ident, [$($p:literal),*], $($a:ident:$kind:ident),* => $args:expr, $expected:expr;)*) => {
        native_tests! { $t; $($i, $args, $expected;)* }
        /// Names indexed by function number; the first 27 preserve C export order.
        pub const FUNCTION_NAMES: [&CStr; 50] = [$($name),*];
        /// Call the core, rounding float inputs to `T`; clear results on every error.
        /// # Errors
        /// Returns `BadCall` for malformed lists, otherwise the C fault of the core error.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            if args.len() > LIMIT { return Err(Fault::BadCall("list too long")); }
            let mut input = Input(args);
            let values = match function { $($i => {
                let fixed: usize = [$(match stringify!($kind) { "section" => 5, "culvert" => 7, "reach" => 5, "pair" => 2, _ => 1 }),*].into_iter().sum();
                if (stringify!($out) != "series" && args.len() != fixed) || (stringify!($out) == "series" && args.len() < 12) { return Err(Fault::BadCall("wrong count")); }
                $(let $a = read!($kind, input)?;)*
                if !input.0.is_empty() { return Err(Fault::BadCall("wrong count")); }
                invoke!($out, $m::$f, $($a),*).map_err(|e| Fault::Core(capi::fault_of(&e, &[$($p),*])))?
            },)* _ => return Err(Fault::BadCall("unknown function")) };
            *out = values;
            Ok(())
        }
    };
}
calls! { T;
    0, c"manning_discharge", uniform::manning_discharge, scalar, ["section", "depth", "n", "slope", "k"], section:section, depth:float, n:float, slope:float, k:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.013, 0.001, 1.0], vec![ok(ricemath_fluid_channel::uniform::manning_discharge(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(0.013), T::from_f64(0.001), T::from_f64(1.0))).to_f64()];
    1, c"chezy_discharge", uniform::chezy_discharge, scalar, ["section", "depth", "c", "slope"], section:section, depth:float, c:float, slope:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 30.0, 0.001], vec![ok(ricemath_fluid_channel::uniform::chezy_discharge(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(30.0), T::from_f64(0.001))).to_f64()];
    2, c"critical_slope", uniform::critical_slope, scalar, ["section", "discharge", "n", "k", "g"], section:section, discharge:float, n:float, k:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.013, 1.0, 9.81], vec![ok(ricemath_fluid_channel::uniform::critical_slope(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(0.013), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    3, c"normal_depth", normal::normal_depth, scalar, ["section", "discharge", "n", "slope", "k"], section:section, discharge:float, n:float, slope:float, k:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.013, 0.001, 1.0], vec![ok(ricemath_fluid_channel::normal::normal_depth(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(0.013), T::from_f64(0.001), T::from_f64(1.0))).to_f64()];
    4, c"chezy_normal_depth", normal::chezy_normal_depth, scalar, ["section", "discharge", "c", "slope"], section:section, discharge:float, c:float, slope:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 30.0, 0.001], vec![ok(ricemath_fluid_channel::normal::chezy_normal_depth(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(30.0), T::from_f64(0.001))).to_f64()];
    5, c"friction_slope", gvf::friction_slope, scalar, ["section", "depth", "discharge", "n", "k"], section:section, depth:float, discharge:float, n:float, k:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.013, 1.0], vec![ok(gvf::friction_slope(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(0.013), T::from_f64(1.0))).to_f64()];
    6, c"gvf_slope", gvf::gvf_slope, scalar, ["section", "depth", "discharge", "n", "slope", "k", "g"], section:section, depth:float, discharge:float, n:float, slope:float, k:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.013, 0.001, 1.0, 9.81], vec![ok(gvf::gvf_slope(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(0.013), T::from_f64(0.001), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    7, c"standard_step_depth", step::standard_step_depth, scalar, ["section", "reach", "depth", "dx"], section:section, discharge:float, n:float, slope:float, k:float, g:float, depth:float, dx:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.013, 0.001, 1.0, 9.81, 1.0, 10.0], vec![ok(step::standard_step_depth(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(0.013), T::from_f64(0.001), T::from_f64(1.0), T::from_f64(9.81), T::from_f64(1.0), T::from_f64(10.0))).to_f64()];
    8, c"direct_step_length", gvf::direct_step_length, scalar, ["section", "reach", "depth_start", "depth_end", "steps"], section:section, discharge:float, n:float, slope:float, k:float, g:float, depths:pair, steps:integer => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.013, 0.001, 1.0, 9.81, 1.0, 1.1, 8.0], vec![ok(gvf::direct_step_length(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(0.013), T::from_f64(0.001), T::from_f64(1.0), T::from_f64(9.81), [T::ONE, T::from_f64(1.1)], 8)).to_f64()];
    9, c"culvert_full_flow_loss", culvert::culvert_full_flow_loss, scalar, ["culvert", "discharge", "k", "g"], culvert:culvert, discharge:float, k:float, g:float => [1.2, 0.0, 0.0, 8.0, 0.013, 0.5, 0.0, 1.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::culvert::culvert_full_flow_loss(ricemath_fluid_channel::Culvert { barrel: ricemath_fluid_channel::Barrel::Circular { diameter: T::from_f64(1.2) }, length: T::from_f64(8.0), n: T::from_f64(0.013), entrance_loss: T::from_f64(0.5) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    10, c"culvert_outlet_control_headwater", culvert::culvert_outlet_control_headwater, scalar, ["culvert", "discharge", "k", "g", "outlet_depth", "slope"], culvert:culvert, discharge:float, k:float, g:float, outlet_depth:float, slope:float => [1.2, 0.0, 0.0, 8.0, 0.013, 0.5, 0.0, 1.0, 1.0, 9.81, 1.0, 0.001], vec![ok(ricemath_fluid_channel::culvert::culvert_outlet_control_headwater(ricemath_fluid_channel::Culvert { barrel: ricemath_fluid_channel::Barrel::Circular { diameter: T::from_f64(1.2) }, length: T::from_f64(8.0), n: T::from_f64(0.013), entrance_loss: T::from_f64(0.5) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(9.81), T::from_f64(1.0), T::from_f64(0.001))).to_f64()];
    11, c"flow_area", section::flow_area, scalar, ["section", "depth"], section:section, depth:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0], vec![ok(ricemath_fluid_channel::section::flow_area(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0))).to_f64()];
    12, c"wetted_perimeter", section::wetted_perimeter, scalar, ["section", "depth"], section:section, depth:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0], vec![ok(ricemath_fluid_channel::section::wetted_perimeter(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0))).to_f64()];
    13, c"top_width", section::top_width, scalar, ["section", "depth"], section:section, depth:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0], vec![ok(ricemath_fluid_channel::section::top_width(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0))).to_f64()];
    14, c"hydraulic_radius", section::hydraulic_radius, scalar, ["section", "depth"], section:section, depth:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0], vec![ok(ricemath_fluid_channel::section::hydraulic_radius(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0))).to_f64()];
    15, c"centroid_depth", section::centroid_depth, scalar, ["section", "depth"], section:section, depth:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0], vec![ok(ricemath_fluid_channel::section::centroid_depth(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0))).to_f64()];
    16, c"froude_number", critical::froude_number, scalar, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::critical::froude_number(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    17, c"critical_depth", critical::critical_depth, scalar, ["section", "discharge", "g"], section:section, discharge:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::critical::critical_depth(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    18, c"specific_energy", energy::specific_energy, scalar, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::energy::specific_energy(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    19, c"alternate_depth", energy::alternate_depth, scalar, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::energy::alternate_depth(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    20, c"specific_force", jump::specific_force, scalar, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::jump::specific_force(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    21, c"sequent_depth", jump::sequent_depth, scalar, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::jump::sequent_depth(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    22, c"jump_head_loss", jump::jump_head_loss, scalar, ["section", "depth", "discharge", "g"], section:section, depth:float, discharge:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::jump::jump_head_loss(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    23, c"rectangular_weir_discharge", weir::rectangular_weir_discharge, scalar, ["width", "head", "cd", "g"], width:float, head:float, cd:float, g:float => [3.0, 0.3, 0.6, 9.81], vec![ok(ricemath_fluid_channel::weir::rectangular_weir_discharge(T::from_f64(3.0), T::from_f64(0.3), T::from_f64(0.6), T::from_f64(9.81))).to_f64()];
    24, c"v_notch_weir_discharge", weir::v_notch_weir_discharge, scalar, ["angle", "head", "cd", "g"], angle:float, head:float, cd:float, g:float => [1.0, 0.3, 0.6, 9.81], vec![ok(ricemath_fluid_channel::weir::v_notch_weir_discharge(T::from_f64(1.0), T::from_f64(0.3), T::from_f64(0.6), T::from_f64(9.81))).to_f64()];
    25, c"broad_crested_weir_discharge", weir::broad_crested_weir_discharge, scalar, ["width", "head", "cd", "g"], width:float, head:float, cd:float, g:float => [3.0, 0.3, 0.6, 9.81], vec![ok(ricemath_fluid_channel::weir::broad_crested_weir_discharge(T::from_f64(3.0), T::from_f64(0.3), T::from_f64(0.6), T::from_f64(9.81))).to_f64()];
    26, c"rectangular_weir_head", weir::rectangular_weir_head, scalar, ["width", "discharge", "cd", "g"], width:float, discharge:float, cd:float, g:float => [3.0, 1.0, 0.6, 9.81], vec![ok(ricemath_fluid_channel::weir::rectangular_weir_head(T::from_f64(3.0), T::from_f64(1.0), T::from_f64(0.6), T::from_f64(9.81))).to_f64()];
    27, c"culvert_full_flow_discharge", culvert::culvert_full_flow_discharge, scalar, ["culvert", "loss", "k", "g"], culvert:culvert, loss:float, k:float, g:float => [1.2, 0.0, 0.0, 8.0, 0.013, 0.5, 0.0, 0.1, 1.0, 9.81], vec![ok(ricemath_fluid_channel::culvert::culvert_full_flow_discharge(ricemath_fluid_channel::Culvert { barrel: ricemath_fluid_channel::Barrel::Circular { diameter: T::from_f64(1.2) }, length: T::from_f64(8.0), n: T::from_f64(0.013), entrance_loss: T::from_f64(0.5) }, T::from_f64(0.1), T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    28, c"culvert_outlet_control_discharge", culvert::culvert_outlet_control_discharge, scalar, ["culvert", "headwater", "k", "g", "outlet_depth", "slope"], culvert:culvert, headwater:float, k:float, g:float, outlet_depth:float, slope:float => [1.2, 0.0, 0.0, 8.0, 0.013, 0.5, 0.0, 2.0, 1.0, 9.81, 1.0, 0.001], vec![ok(ricemath_fluid_channel::culvert::culvert_outlet_control_discharge(ricemath_fluid_channel::Culvert { barrel: ricemath_fluid_channel::Barrel::Circular { diameter: T::from_f64(1.2) }, length: T::from_f64(8.0), n: T::from_f64(0.013), entrance_loss: T::from_f64(0.5) }, T::from_f64(2.0), T::from_f64(1.0), T::from_f64(9.81), T::from_f64(1.0), T::from_f64(0.001))).to_f64()];
    29, c"minimum_specific_energy", energy::minimum_specific_energy, scalar, ["section", "discharge", "g"], section:section, discharge:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 9.81], vec![ok(ricemath_fluid_channel::energy::minimum_specific_energy(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(9.81))).to_f64()];
    30, c"energy_discharge", energy::energy_discharge, scalar, ["section", "depth", "energy", "g"], section:section, depth:float, energy:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 9.81], vec![ok(ricemath_fluid_channel::energy::energy_discharge(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(2.0), T::from_f64(9.81))).to_f64()];
    31, c"max_discharge_at_energy", energy::max_discharge_at_energy, scalar, ["section", "energy", "g"], section:section, energy:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 2.0, 9.81], vec![ok(ricemath_fluid_channel::energy::max_discharge_at_energy(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(2.0), T::from_f64(9.81))).to_f64()];
    32, c"profile_class", gvf::profile_class, profile, ["section", "depth", "discharge", "n", "slope", "k", "g"], section:section, depth:float, discharge:float, n:float, slope:float, k:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.013, 0.001, 1.0, 9.81], vec![profile_number(ok(gvf::profile_class(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(0.013), T::from_f64(0.001), T::from_f64(1.0), T::from_f64(9.81))))];
    33, c"standard_step_profile", step::standard_step_profile, series, ["section", "reach", "depth", "stations", "depths"], section:section, reach:reach, depth:float, stations:stations, depths:rest => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.013, 0.001, 1.0, 9.81, 1.0, 2.0, 10.0, 20.0, 0.0, 0.0], { let mut depths = [T::ZERO; 2]; assert!(step::standard_step_profile(Section::Rectangular { width: T::from_f64(3.0) }, step::Reach { discharge: T::ONE, n: T::from_f64(0.013), slope: T::from_f64(0.001), k: T::ONE, g: T::from_f64(9.81) }, T::from_f64(1.0), &[T::from_f64(10.0), T::from_f64(20.0)], &mut depths).is_ok()); depths.into_iter().map(Float::to_f64).collect() };
    34, c"manning_roughness", uniform::manning_roughness, scalar, ["section", "depth", "discharge", "slope", "k"], section:section, depth:float, discharge:float, slope:float, k:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.001, 1.0], vec![ok(ricemath_fluid_channel::uniform::manning_roughness(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(0.001), T::from_f64(1.0))).to_f64()];
    35, c"chezy_coefficient", uniform::chezy_coefficient, scalar, ["section", "depth", "discharge", "slope"], section:section, depth:float, discharge:float, slope:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.001], vec![ok(ricemath_fluid_channel::uniform::chezy_coefficient(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(1.0), T::from_f64(0.001))).to_f64()];
    36, c"mean_boundary_shear_stress", uniform::mean_boundary_shear_stress, scalar, ["section", "depth", "slope", "density", "g"], section:section, depth:float, slope:float, density:float, g:float => [3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.001, 1000.0, 9.81], vec![ok(ricemath_fluid_channel::uniform::mean_boundary_shear_stress(Section::Rectangular { width: T::from_f64(3.0) }, T::from_f64(1.0), T::from_f64(0.001), T::from_f64(1000.0), T::from_f64(9.81))).to_f64()];
    37, c"trapezoidal_weir_discharge", weir::trapezoidal_weir_discharge, scalar, ["width", "side_slope", "head", "cd", "g"], width:float, side_slope:float, head:float, cd:float, g:float => [3.0, 1.5, 0.3, 0.6, 9.81], vec![ok(ricemath_fluid_channel::weir::trapezoidal_weir_discharge(T::from_f64(3.0), T::from_f64(1.5), T::from_f64(0.3), T::from_f64(0.6), T::from_f64(9.81))).to_f64()];
    38, c"trapezoidal_weir_head", weir::trapezoidal_weir_head, scalar, ["width", "side_slope", "discharge", "cd", "g"], width:float, side_slope:float, discharge:float, cd:float, g:float => [3.0, 1.5, 1.0, 0.6, 9.81], vec![ok(ricemath_fluid_channel::weir::trapezoidal_weir_head(T::from_f64(3.0), T::from_f64(1.5), T::from_f64(1.0), T::from_f64(0.6), T::from_f64(9.81))).to_f64()];
    39, c"v_notch_weir_head", weir::v_notch_weir_head, scalar, ["angle", "discharge", "cd", "g"], angle:float, discharge:float, cd:float, g:float => [1.0, 1.0, 0.6, 9.81], vec![ok(ricemath_fluid_channel::weir::v_notch_weir_head(T::from_f64(1.0), T::from_f64(1.0), T::from_f64(0.6), T::from_f64(9.81))).to_f64()];
    40, c"parabola_area", shapes::parabola_area, scalar, ["c", "depth"], c:float, depth:float => [1.5, 4.0], vec![ok(ricemath_fluid_channel::shapes::parabola_area(T::from_f64(1.5), T::from_f64(4.0))).to_f64()];
    41, c"parabola_wetted_perimeter", shapes::parabola_wetted_perimeter, scalar, ["c", "depth"], c:float, depth:float => [1.5, 4.0], vec![ok(ricemath_fluid_channel::shapes::parabola_wetted_perimeter(T::from_f64(1.5), T::from_f64(4.0))).to_f64()];
    42, c"parabola_top_width", shapes::parabola_top_width, scalar, ["c", "depth"], c:float, depth:float => [1.5, 4.0], vec![ok(ricemath_fluid_channel::shapes::parabola_top_width(T::from_f64(1.5), T::from_f64(4.0))).to_f64()];
    43, c"parabola_hydraulic_radius", shapes::parabola_hydraulic_radius, scalar, ["c", "depth"], c:float, depth:float => [1.5, 4.0], vec![ok(ricemath_fluid_channel::shapes::parabola_hydraulic_radius(T::from_f64(1.5), T::from_f64(4.0))).to_f64()];
    44, c"compound_flow_area", shapes::compound_flow_area, compound, ["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"], bottom_width:float, side_slope:float, bank_height:float, left_width:float, right_width:float, depth:float => [4.0, 1.0, 1.5, 10.0, 8.0, 2.5], vec![ok(ricemath_fluid_channel::shapes::compound_flow_area(&ricemath_fluid_channel::shapes::Compound { bottom_width: T::from_f64(4.0), side_slope: T::from_f64(1.0), bank_height: T::from_f64(1.5), left_width: T::from_f64(10.0), right_width: T::from_f64(8.0) }, T::from_f64(2.5))).to_f64()];
    45, c"compound_wetted_perimeter", shapes::compound_wetted_perimeter, compound, ["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"], bottom_width:float, side_slope:float, bank_height:float, left_width:float, right_width:float, depth:float => [4.0, 1.0, 1.5, 10.0, 8.0, 2.5], vec![ok(ricemath_fluid_channel::shapes::compound_wetted_perimeter(&ricemath_fluid_channel::shapes::Compound { bottom_width: T::from_f64(4.0), side_slope: T::from_f64(1.0), bank_height: T::from_f64(1.5), left_width: T::from_f64(10.0), right_width: T::from_f64(8.0) }, T::from_f64(2.5))).to_f64()];
    46, c"compound_top_width", shapes::compound_top_width, compound, ["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"], bottom_width:float, side_slope:float, bank_height:float, left_width:float, right_width:float, depth:float => [4.0, 1.0, 1.5, 10.0, 8.0, 2.5], vec![ok(ricemath_fluid_channel::shapes::compound_top_width(&ricemath_fluid_channel::shapes::Compound { bottom_width: T::from_f64(4.0), side_slope: T::from_f64(1.0), bank_height: T::from_f64(1.5), left_width: T::from_f64(10.0), right_width: T::from_f64(8.0) }, T::from_f64(2.5))).to_f64()];
    47, c"compound_hydraulic_radius", shapes::compound_hydraulic_radius, compound, ["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"], bottom_width:float, side_slope:float, bank_height:float, left_width:float, right_width:float, depth:float => [4.0, 1.0, 1.5, 10.0, 8.0, 2.5], vec![ok(ricemath_fluid_channel::shapes::compound_hydraulic_radius(&ricemath_fluid_channel::shapes::Compound { bottom_width: T::from_f64(4.0), side_slope: T::from_f64(1.0), bank_height: T::from_f64(1.5), left_width: T::from_f64(10.0), right_width: T::from_f64(8.0) }, T::from_f64(2.5))).to_f64()];
    48, c"compound_conveyance_dcm", shapes::compound_conveyance_dcm, conveyance, ["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth", "n_main", "n_plain", "k"], bottom_width:float, side_slope:float, bank_height:float, left_width:float, right_width:float, depth:float, n_main:float, n_plain:float, k:float => [4.0, 1.0, 1.5, 10.0, 8.0, 2.5, 0.03, 0.06, 1.0], vec![ok(ricemath_fluid_channel::shapes::compound_conveyance_dcm(&ricemath_fluid_channel::shapes::Compound { bottom_width: T::from_f64(4.0), side_slope: T::from_f64(1.0), bank_height: T::from_f64(1.5), left_width: T::from_f64(10.0), right_width: T::from_f64(8.0) }, T::from_f64(2.5), T::from_f64(0.03), T::from_f64(0.06), T::from_f64(1.0))).to_f64()];
    49, c"compound_conveyance_scm", shapes::compound_conveyance_scm, conveyance, ["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth", "n_main", "n_plain", "k"], bottom_width:float, side_slope:float, bank_height:float, left_width:float, right_width:float, depth:float, n_main:float, n_plain:float, k:float => [4.0, 1.0, 1.5, 10.0, 8.0, 2.5, 0.03, 0.06, 1.0], vec![ok(ricemath_fluid_channel::shapes::compound_conveyance_scm(&ricemath_fluid_channel::shapes::Compound { bottom_width: T::from_f64(4.0), side_slope: T::from_f64(1.0), bank_height: T::from_f64(1.5), left_width: T::from_f64(10.0), right_width: T::from_f64(8.0) }, T::from_f64(2.5), T::from_f64(0.03), T::from_f64(0.06), T::from_f64(1.0))).to_f64()];
}
#[derive(Default)]
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: Option<capi::RmFluidchannelErrorDetail>,
    invalid: bool,
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut state = s.borrow_mut();
        let State {
            args, out, invalid, ..
        } = &mut *state;
        out.clear();
        let result = if *invalid {
            Err(Fault::BadCall("invalid allocation"))
        } else {
            call::<T>(function, args, out)
        };
        let detail = match result {
            Ok(()) => EMPTY,
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(reason)) => {
                let mut d = EMPTY;
                d.code = RM_FLUIDCHANNEL_WASM_BAD_CALL;
                for (slot, byte) in d.reason.iter_mut().zip(reason.bytes()) {
                    *slot = core::ffi::c_char::from_ne_bytes([byte]);
                }
                d
            }
        };
        let code = detail.code;
        state.detail = Some(detail);
        code
    })
}
fn address<T>(p: *const T) -> u32 {
    u32::try_from(p as usize).unwrap_or(0)
}
macro_rules! export {
    ($name:ident($($a:ident:$t:ty),*) -> $r:ty $body:block) => {
        #[doc = concat!("WebAssembly ABI: `", stringify!($name), "`; see docs/wasm.md.")]
        // SAFETY: this unique ABI symbol accepts only values, never host pointers.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($a:$t),*) -> $r $body
    };
}
export! { rm_fluidchannel_wasm_args(count:u32) -> u32 {
    STATE.with(|s| {
        let mut state = s.borrow_mut();
        state.out.clear();
        state.args.clear();
        state.detail = Some(EMPTY);
        let count = usize::try_from(count).unwrap_or(usize::MAX);
        state.invalid = count > LIMIT || state.args.try_reserve(count).is_err();
        if state.invalid { return 0; }
        state.args.resize(count, 0.0);
        address(state.args.as_ptr())
    })
} }
export! { rm_fluidchannel_wasm_call(function:u32) -> i32 { run::<f64>(function) } }
export! { rm_fluidchannel_wasm_call_f32(function:u32) -> i32 { run::<f32>(function) } }
export! { rm_fluidchannel_wasm_result_ptr() -> u32 { STATE.with(|s| address(s.borrow().out.as_ptr())) } }
export! { rm_fluidchannel_wasm_result_len() -> u32 { STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0)) } }
export! { rm_fluidchannel_wasm_error_ptr() -> u32 { STATE.with(|s| { let mut s = s.borrow_mut(); address(core::ptr::from_ref(s.detail.get_or_insert(EMPTY))) }) } }
export! { rm_fluidchannel_wasm_function_count() -> u32 { 50 } }
export! { rm_fluidchannel_wasm_function_name(function:u32) -> u32 { usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).map_or(0, |s| address(s.as_ptr())) } }
export! { rm_fluidchannel_wasm_status_name(status:i32) -> u32 { if status == RM_FLUIDCHANNEL_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_fluidchannel_error_kind_name(status)) } } }
export! { rm_fluidchannel_wasm_version() -> u32 { address(capi::rm_fluidchannel_version()) } }
