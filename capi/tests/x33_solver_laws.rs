//! X33 through the C exports: the sparse solver and the two loss laws agree with the Rust results.
use core::ptr::null_mut;
use ricemath_fluid_network::{law_variants, sparse};
use ricemath_fluid_network_capi as c;

macro_rules! agree {
    ($name:ident, $t:ty, $tol:expr, $rhw:ident, $cw:ident, $pcg:ident) => {
        mod $name {
            use super::*;
            fn near(a: $t, b: $t) {
                let tol: $t = $tol;
                assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
            }
            #[test]
            fn rhw() {
                let mut o: [$t; 2] = [0.0; 2];
                let op = &raw mut o;
                // SAFETY: every pointer is valid, aligned and sized as each call states; null is allowed for detail.
                unsafe {
                    assert_eq!(c::$rhw(0.05, 800.0, 0.2, 110.0, op, null_mut()), 0);
                    let want = law_variants::hazen_williams_loss_rhw::<$t>(0.05, 800.0, 0.2, 110.0)
                        .unwrap();
                    near(o[0], want[0]);
                    near(o[1], want[1]);
                    o = [7.0; 2];
                    assert_eq!(c::$rhw(0.05, -1.0, 0.2, 110.0, op, null_mut()) & 255, 1);
                    assert_eq!(o, [7.0; 2]);
                    assert_eq!(
                        c::$rhw(0.05, 1.0, 0.2, 110.0, null_mut(), null_mut()) & 255,
                        6
                    );
                }
            }
            #[test]
            fn cw() {
                let mut o: [$t; 2] = [0.0; 2];
                let op = &raw mut o;
                // SAFETY: every pointer is valid, aligned and sized as each call states; null is allowed for detail.
                unsafe {
                    for q in [0.0005, 0.05, 0.4] {
                        assert_eq!(c::$cw(q, 500.0, 0.3, 0.0001, 0.000001, op, null_mut()), 0);
                        let want = law_variants::darcy_weisbach_loss_cw::<$t>(
                            q, 500.0, 0.3, 0.0001, 0.000001,
                        )
                        .unwrap();
                        near(o[0], want[0]);
                        near(o[1], want[1]);
                    }
                    o = [7.0; 2];
                    assert_eq!(
                        c::$cw(0.1, 500.0, 0.3, 0.0001, 0.0, op, null_mut()) & 255,
                        1
                    );
                    assert_eq!(o, [7.0; 2]);
                }
            }
            #[test]
            fn pcg() {
                let z: $t = 0.0;
                // SAFETY: every pointer is valid, aligned and sized as each call states; null is allowed for detail.
                unsafe {
                    // A 3 x 3 SPD system in CSR form.
                    let rp: [usize; 4] = [0, 2, 5, 7];
                    let col: [usize; 7] = [0, 1, 0, 1, 2, 1, 2];
                    let val: [$t; 7] = [4.0, 1.0, 1.0, 3.0, 1.0, 1.0, 2.0];
                    let b: [$t; 3] = [1.0, 2.0, 3.0];
                    let (mut x, mut w, mut xr, mut wr) = ([z; 3], [z; 12], [z; 3], [z; 12]);
                    let mut it = 0usize;
                    let rc = c::$pcg(
                        rp.as_ptr(),
                        4,
                        col.as_ptr(),
                        val.as_ptr(),
                        7,
                        b.as_ptr(),
                        3,
                        x.as_mut_ptr(),
                        w.as_mut_ptr(),
                        12,
                        1e-6,
                        50,
                        &raw mut it,
                        null_mut(),
                    );
                    assert_eq!(rc, 0);
                    let stop = sparse::PcgStop {
                        tol: 1e-6,
                        max_iter: 50,
                    };
                    let want =
                        sparse::sparse_pcg_solve(&rp, &col, &val, &b, &mut xr, &mut wr, stop)
                            .unwrap();
                    assert_eq!(it, want);
                    for (a, e) in x.iter().zip(&xr) {
                        near(*a, *e);
                    }
                }
            }
            #[test]
            fn pcg_errors() {
                let z: $t = 0.0;
                let rp: [usize; 4] = [0, 2, 5, 7];
                let col: [usize; 7] = [0, 1, 0, 1, 2, 1, 2];
                let val: [$t; 7] = [4.0, 1.0, 1.0, 3.0, 1.0, 1.0, 2.0];
                let b: [$t; 3] = [1.0, 2.0, 3.0];
                let (mut x, mut w) = ([z; 3], [z; 12]);
                let mut it = 0usize;
                // SAFETY: every pointer is valid, aligned and sized as each call states; null is allowed for detail.
                unsafe {
                    // Short work, null input and no convergence.
                    it = 99;
                    assert_eq!(
                        c::$pcg(
                            rp.as_ptr(),
                            4,
                            col.as_ptr(),
                            val.as_ptr(),
                            7,
                            b.as_ptr(),
                            3,
                            x.as_mut_ptr(),
                            w.as_mut_ptr(),
                            11,
                            1e-6,
                            50,
                            &raw mut it,
                            null_mut()
                        ) & 255,
                        1
                    );
                    assert_eq!(
                        c::$pcg(
                            core::ptr::null(),
                            4,
                            col.as_ptr(),
                            val.as_ptr(),
                            7,
                            b.as_ptr(),
                            3,
                            x.as_mut_ptr(),
                            w.as_mut_ptr(),
                            12,
                            1e-6,
                            50,
                            &raw mut it,
                            null_mut()
                        ) & 255,
                        6
                    );
                    assert_eq!(it, 99);
                    let mut x0 = [z; 3];
                    assert_eq!(
                        c::$pcg(
                            rp.as_ptr(),
                            4,
                            col.as_ptr(),
                            val.as_ptr(),
                            7,
                            b.as_ptr(),
                            3,
                            x0.as_mut_ptr(),
                            w.as_mut_ptr(),
                            12,
                            1e-12,
                            1,
                            &raw mut it,
                            null_mut()
                        ) & 255,
                        3
                    );
                }
            }
        }
    };
}

agree!(
    x33_c_agrees_f64,
    f64,
    1e-12,
    rm_fluidnetwork_hazen_williams_loss_rhw,
    rm_fluidnetwork_darcy_weisbach_loss_cw,
    rm_fluidnetwork_sparse_pcg_solve
);
agree!(
    x33_c_agrees_f32,
    f32,
    1e-5,
    rm_fluidnetwork_hazen_williams_loss_rhw_f32,
    rm_fluidnetwork_darcy_weisbach_loss_cw_f32,
    rm_fluidnetwork_sparse_pcg_solve_f32
);
