//! Numbered WebAssembly boundary for open-channel hydraulics.
use core::ffi::CStr;
use std::cell::RefCell;
use ricemath_fluid_channel::{Float, Error, step, gvf, Section};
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
    code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
    found_value: 0.0, field: [0; 32], reason: [0; 128],
};
struct Input<'a>(&'a [f64]);
impl Input<'_> {
    fn next(&mut self) -> Result<f64, Fault> {
        let (x, rest) = self.0.split_first().ok_or(Fault::BadCall("wrong count"))?;
        self.0 = rest;
        Ok(*x)
    }
    fn integer(&mut self) -> Result<u32, Fault> {
        self.next()?.to_string().parse().map_err(|_| Fault::BadCall("expected u32"))
    }
    fn values<T: Float>(&mut self, n: usize) -> Result<Vec<T>, Fault> {
        let values = self.0.get(..n).ok_or(Fault::BadCall("wrong count"))?;
        self.0 = self.0.get(n..).ok_or(Fault::BadCall("wrong count"))?;
        Ok(values.iter().copied().map(T::from_f64).collect())
    }
}
macro_rules! read {
    (float, $a:ident) => { $a.next().map(T::from_f64) };
    (integer, $a:ident) => { $a.integer() };
    (pair, $a:ident) => { Ok::<_, Fault>([read!(float, $a)?, read!(float, $a)?]) };
    (section, $a:ident) => {{
        let s = capi::RmFluidchannelSection { width: read!(float, $a)?, bottom_width: read!(float, $a)?, side_slope: read!(float, $a)?, diameter: read!(float, $a)?, kind: i32::try_from($a.integer()?).map_err(|_| Fault::BadCall("kind"))? };
        capi::section_of(&s).map_err(|e| Fault::Core(capi::fault_of(&e, &["section"])))
    }};
    (culvert, $a:ident) => {{
        let c = capi::RmFluidchannelCulvert { diameter: read!(float, $a)?, span: read!(float, $a)?, rise: read!(float, $a)?, length: read!(float, $a)?, n: read!(float, $a)?, entrance_loss: read!(float, $a)?, barrel: i32::try_from($a.integer()?).map_err(|_| Fault::BadCall("barrel"))? };
        capi::culvert_of(&c).map_err(|e| Fault::Core(capi::fault_of(&e, &["culvert"])))
    }};
    (reach, $a:ident) => { Ok::<_, Fault>(step::Reach { discharge: read!(float, $a)?, n: read!(float, $a)?, slope: read!(float, $a)?, k: read!(float, $a)?, g: read!(float, $a)? }) };
    (stations, $a:ident) => {{ let n = usize::try_from($a.integer()?).map_err(|_| Fault::BadCall("length"))?; $a.values::<T>(n) }};
    (rest, $a:ident) => { $a.values::<T>($a.0.len()) };
}
fn profile_number(p: gvf::Profile) -> f64 {
    use gvf::Profile::{M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3};
    match p { M1 => 0.0, M2 => 1.0, M3 => 2.0, S1 => 3.0, S2 => 4.0, S3 => 5.0, C1 => 6.0, C3 => 7.0, H2 => 8.0, H3 => 9.0, A2 => 10.0, A3 => 11.0, _ => -1.0 }
}
fn series<T: Float>(section: Section<T>, reach: step::Reach<T>, depth: T, stations: Vec<T>, mut depths: Vec<T>) -> Result<Vec<f64>, Error> {
    step::standard_step_profile(section, reach, depth, &stations, &mut depths)?;
    Ok(depths.into_iter().map(Float::to_f64).collect())
}
macro_rules! invoke {
    (scalar, $m:ident::$f:ident, $($a:ident),*) => { ricemath_fluid_channel::$m::$f($($a),*).map(|v| vec![v.to_f64()]) };
    (profile, $m:ident::$f:ident, $($a:ident),*) => { ricemath_fluid_channel::$m::$f($($a),*).map(|v| vec![profile_number(v)]) };
    (series, $m:ident::$f:ident, $($a:ident),*) => { series($($a),*) };
}
macro_rules! calls {
    ($($i:literal, $name:literal, $m:ident::$f:ident, $out:ident, [$($p:literal),*], $($a:ident:$kind:ident),*;)*) => {
        /// Names indexed by function number; the first 27 preserve C export order.
        pub const FUNCTION_NAMES: [&CStr; 40] = [$($name),*];
        /// Call the core, rounding float inputs to `T`; clear results on every error.
        /// # Errors
        /// Returns `BadCall` for malformed lists, otherwise the C fault of the core error.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            if args.len() > LIMIT { return Err(Fault::BadCall("list too long")); }
            let mut input = Input(args);
            let values = match function { $($i => {
                $(let $a = read!($kind, input)?;)*
                if !input.0.is_empty() { return Err(Fault::BadCall("wrong count")); }
                invoke!($out, $m::$f, $($a),*).map_err(|e| Fault::Core(capi::fault_of(&e, &[$($p),*])))?
            },)* _ => return Err(Fault::BadCall("unknown function")) };
            *out = values;
            Ok(())
        }
    };
}
// CALL_TABLE
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        for function in [0, 40, u32::MAX] {
            let mut out = vec![9.0];
            assert!(matches!(call::<f64>(function, &[], &mut out), Err(Fault::BadCall(_))));
            assert!(out.is_empty());
        }
        STATE.with(|s| s.borrow_mut().out.push(9.0));
        assert_eq!(run::<f64>(u32::MAX), 100);
        assert_eq!(rm_fluidchannel_wasm_result_len(), 0);
    }
    #[test]
    fn names_follow_c_exports_then_additions() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = source.lines().filter(|s| s.starts_with("section! {") || s.starts_with("numbers! {") || s.starts_with("reach! {") || s.starts_with("reach_steps! {") || s.starts_with("culvert! {")).filter_map(|s| s.split(", ").nth(1)).map(|s| s.trim_start_matches("rm_fluidchannel_")).collect();
        assert_eq!(names.len() + 13, FUNCTION_NAMES.len());
        for (actual, expected) in FUNCTION_NAMES.iter().zip(names) {
            assert_eq!(actual.to_bytes(), expected.as_bytes());
        }
    }
}
