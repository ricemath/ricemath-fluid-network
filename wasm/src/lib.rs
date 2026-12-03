//! Numbered WebAssembly calls for fluid network hydraulics.
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    #[test]
    fn given_emitter_when_called_then_matches_core_bits() {
        for single in [false, true] {
            let mut out = vec![];
            let result = if single { call::<f32>(0, &[0.123, 0.5, 20.0], &mut out) } else { call::<f64>(0, &[0.123, 0.5, 20.0], &mut out) };
            assert!(result.is_ok());
            let expected: Vec<f64> = if single { ricemath_fluid_network::emitter_flow(f32::from_f64(0.123), 0.5_f32, 20.0).unwrap().map(f64::from).to_vec() } else { ricemath_fluid_network::emitter_flow(0.123, 0.5, 20.0).unwrap().to_vec() };
            assert_eq!(out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
        }
    }
    #[test]
    fn given_bad_calls_when_run_then_empty_results_and_status_100() {
        for (number, args) in [(0, vec![]), (u32::MAX, vec![1.0]), (0, vec![1.0; 4])] {
            STATE.with(|s| s.borrow_mut().args = args);
            assert_eq!(rm_fluidnetwork_wasm_call(number), 100);
            assert_eq!(rm_fluidnetwork_wasm_result_len(), 0);
            assert_eq!(rm_fluidnetwork_wasm_call_f32(number), 100);
        }
    }
}
