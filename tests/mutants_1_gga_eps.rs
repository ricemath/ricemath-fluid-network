//! Observable boundary regressions for the first mutation group.
use ricemath_fluid_network::linalg::ldlt_solve;
use ricemath_fluid_network::{
    Error, FixedHead, Network, Options, Pipe, gga_solve, pump_curve_three_points,
};

fn pipe(start: usize, end: usize) -> Pipe<f64> {
    Pipe {
        start,
        end,
        length: 1.0,
        diameter: 1.0,
        roughness: 1.0,
        minor_loss: 0.0,
        open: true,
    }
}

#[test]
fn convergence_requires_two_relative_changes_at_the_tolerance() {
    // Given two fixed heads and prescribed Newton updates, when the last two
    // relative changes equal 1/2, then the third evaluation completes the solve.
    let fixed = [FixedHead { head: 0.0 }; 2];
    let pipes = [pipe(0, 1)];
    let net = Network {
        junctions: &[],
        fixed: &fixed,
        pipes: &pipes,
    };
    let (mut work, mut heads, mut flows) = ([0.0; 2], [], [0.0]);
    let mut targets = [0.5, 1.0, 2.0].into_iter();
    let mut calls = 0;
    let result = gga_solve(
        &net,
        |_, q| {
            calls += 1;
            Ok([q - targets.next().unwrap_or(2.0), 1.0])
        },
        &Options {
            tolerance: 0.5,
            max_iterations: 3,
        },
        &mut work,
        &mut heads,
        &mut flows,
    )
    .unwrap();
    assert_eq!(calls, 3);
    assert_eq!(result.iterations, 3);
    assert_eq!(result.change.to_bits(), 0.5_f64.to_bits());
    assert_eq!(flows.map(f64::to_bits), [2.0_f64.to_bits()]);
}

#[test]
fn dense_three_by_three_factorization_uses_each_lower_triangle_entry() {
    // Given A = L D L^T with nonzero L[2,0], when A x = [20,24,36]
    // is solved, then x = [1,2,3] exactly (all arithmetic is binary exact).
    let mut a = [4.0_f64, 2.0, 4.0, 2.0, 5.0, 4.0, 4.0, 4.0, 8.0];
    let mut b = [20.0, 24.0, 36.0];
    assert_eq!(ldlt_solve(&mut a, &mut b), Ok(()));
    assert_eq!(b.map(f64::to_bits), [1.0_f64, 2.0, 3.0].map(f64::to_bits));
}

#[test]
fn equal_pump_coordinates_report_input_errors() {
    // Given a repeated flow or head, when fitting three points, then the
    // ordering error is reported before any logarithm is evaluated.
    for points in [
        [[0.0, 3.0], [1.0, 2.0], [1.0, 1.0]],
        [[0.0, 3.0], [1.0, 2.0], [2.0, 2.0]],
    ] {
        assert!(matches!(
            pump_curve_three_points(points),
            Err(Error::InvalidInput { name: "points", .. })
        ));
    }
}

#[test]
fn pivot_threshold_uses_the_original_diagonal() {
    // Given a positive pivot between the thresholds based on the off-diagonal
    // and diagonal, when solving, then the diagonal-based test rejects row 1.
    let mut a = [1.0_f64, 2.0, 2.0, 4.0 + 3072.0 * f64::EPSILON];
    let mut b = [0.0; 2];
    assert_eq!(
        ldlt_solve(&mut a, &mut b),
        Err(Error::Singular { junction: 1 })
    );
}
