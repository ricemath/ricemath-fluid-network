//! Stateless C boundary for fluid network hydraulics.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(test)]
mod tests {
    use super::*;
    use core::{mem::{offset_of, size_of}, ptr};

    macro_rules! emitter_test {
        ($test:ident, $t:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixture).lines().find(|line| line.starts_with("emitter_flow\t") && line.split('\t').nth(2) == Some("-")).unwrap();
                let mut args = row.split('\t').nth(1).unwrap().split(',').skip(1).map(|s| s.parse::<$t>().unwrap());
                let (c, e, p) = (args.next().unwrap(), args.next().unwrap(), args.next().unwrap());
                let expected = ricemath_fluid_network::emitter_flow(c, e, p).unwrap();
                let mut out = [99.0; 2];
                let mut detail = RmFluidnetworkErrorDetail::default();
                // SAFETY: outputs point to live, disjoint writable objects.
                assert_eq!(unsafe { $call(c, e, p, &raw mut out, &raw mut detail) }, 0);
                assert_eq!(out.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                assert_eq!(detail, RmFluidnetworkErrorDetail::default());
                let sentinel = out;
                // SAFETY: outputs point to live, disjoint writable objects.
                assert_eq!(unsafe { $call(-1.0, e, p, &raw mut out, &raw mut detail) }, 257);
                assert_eq!(out.map(<$t>::to_bits), sentinel.map(<$t>::to_bits));
                assert_eq!(detail.code, 257);
                assert_eq!(detail.field, text("coefficient"));
                assert_eq!(detail.reason, text("must be finite and not less than 0"));
                // SAFETY: a null detail is permitted; out points to a live object.
                assert_eq!(unsafe { $call(-1.0, e, p, &raw mut out, ptr::null_mut()) }, 257);
                // SAFETY: null out is checked before the invalid input.
                assert_eq!(unsafe { $call(-1.0, e, p, ptr::null_mut(), &raw mut detail) }, 1030);
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: both null pointers are handled by the boundary.
                assert_eq!(unsafe { $call(c, e, p, ptr::null_mut(), ptr::null_mut()) }, 1030);
            }
        };
    }
    emitter_test!(emitter_f64, f64, rm_fluidnetwork_emitter_flow, "../../tests/fixtures/values.tsv");
    emitter_test!(emitter_f32, f32, rm_fluidnetwork_emitter_flow_f32, "../../tests/fixtures/values_f32.tsv");

    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmFluidnetworkErrorDetail>(), 208);
        assert_eq!([offset_of!(RmFluidnetworkErrorDetail, code), offset_of!(RmFluidnetworkErrorDetail, set), offset_of!(RmFluidnetworkErrorDetail, expected), offset_of!(RmFluidnetworkErrorDetail, found), offset_of!(RmFluidnetworkErrorDetail, index), offset_of!(RmFluidnetworkErrorDetail, expected_value), offset_of!(RmFluidnetworkErrorDetail, found_value), offset_of!(RmFluidnetworkErrorDetail, field), offset_of!(RmFluidnetworkErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
}
