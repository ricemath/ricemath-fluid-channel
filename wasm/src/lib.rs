//! Numbered WebAssembly boundary for open-channel hydraulics.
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
