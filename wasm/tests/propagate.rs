//! Given the numbered uncertainty call, when it runs natively, then it equals the core calculation.
use ricemath_fluid_network as fluid;
use ricemath_fluid_network_wasm::{FUNCTION_NAMES, Fault, propagate};

fn number(name: &str) -> u32 {
    let at = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == name.as_bytes());
    at.and_then(|i| u32::try_from(i).ok()).unwrap_or(u32::MAX)
}

#[test]
fn given_reynolds_when_propagated_then_slots_equal_the_core_result() {
    let (x, s): ([f64; 3], [f64; 3]) = ([0.1, 0.2, 1e-6], [0.002, 0.001, 0.0]);
    let core = fluid::darcy::reynolds_propagate(x, s, None).unwrap();
    let mut out = Vec::new();
    propagate::<f64>(
        number("reynolds"),
        &[0.1, 0.2, 1e-6, 0.002, 0.001, 0.0],
        &mut out,
    )
    .unwrap();
    assert_eq!(out.len(), 5 + 3);
    assert_eq!(out[0].to_bits(), core.value.to_bits());
    assert_eq!(out[1].to_bits(), core.std_dev.to_bits());
    assert_eq!(out[2], 0.0);
    assert_eq!(out[5..], core.gradient);
}

#[test]
fn given_bad_slots_or_deviation_when_propagated_then_error_and_cleared_output() {
    let mut out = vec![1.0];
    let bad = propagate::<f64>(number("reynolds"), &[0.1, 0.2], &mut out);
    assert!(matches!(bad, Err(Fault::BadCall(_))) && out.is_empty());
    let args = [0.1, 0.2, 1e-6, -1.0, 0.0, 0.0];
    let err = propagate::<f64>(number("reynolds"), &args, &mut out);
    assert!(matches!(
        err,
        Err(Fault::Core(fluid::Error::InvalidInput {
            name: "std_dev",
            ..
        }))
    ));
    let unsupported = propagate::<f64>(number("work_len"), &[1.0, 1.0, 0.0, 0.0], &mut out);
    assert!(matches!(unsupported, Err(Fault::BadCall(_))));
}
