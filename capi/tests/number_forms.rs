//! The number forms of the C library: `_f32`, `_ratio` and `_i64` for each function of
//! docs/number-forms.tsv that the binding carries with no allocation by the library.
use ricemath_fluid_network_capi::{self as c, forms::RmRatio};

#[rustfmt::skip]
#[path = "number_forms/cases.rs"]
mod cases;
use cases::CASES;

const TWO_53_PLUS_1: i64 = 9_007_199_254_740_993;
const INVALID: i32 = 1;
const NO_VALUE: i32 = 4;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

/// The rows of the list: (function, f32 column, ratio column, example).
fn rows() -> Vec<(String, String, String, String)> {
    read("docs/number-forms.tsv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            match f.as_slice() {
                [_, name, _, single, _, ratio, _, _, example, ..] => Some((
                    (*name).into(),
                    (*single).into(),
                    (*ratio).into(),
                    (*example).into(),
                )),
                _ => None,
            }
        })
        .collect()
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// The exact ratio of a decimal text such as `0.01`, `1e-6` or `80.0_f64`.
fn decimal(text: &str) -> RmRatio {
    let text = text.trim().trim_end_matches("_f64");
    let (mantissa, exponent) = text
        .split_once('e')
        .map_or((text, 0), |(m, e)| (m, e.parse().unwrap_or(0)));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut num: i128 = format!("{whole}{fraction}").parse().unwrap_or(0);
    let mut den: i128 = 10_i128.pow(u32::try_from(fraction.len()).unwrap_or(0));
    if exponent >= 0 {
        num *= 10_i128.pow(u32::try_from(exponent).unwrap_or(0));
    } else {
        den *= 10_i128.pow(u32::try_from(-exponent).unwrap_or(0));
    }
    let g = gcd(num, den).max(1);
    RmRatio {
        num: i64::try_from(num / g).unwrap_or(0),
        den: i64::try_from(den / g).unwrap_or(1),
    }
}

fn example(name: &str) -> Vec<String> {
    let text = rows()
        .into_iter()
        .find(|r| r.0 == name)
        .map(|r| r.3)
        .unwrap_or_default();
    text.split(',').map(|s| s.trim().to_string()).collect()
}

/// The `f64` of an integer, rounded one time.
fn real(n: i64) -> f64 {
    n.to_string().parse().unwrap_or(f64::NAN)
}

fn value(r: RmRatio) -> f64 {
    real(r.num) / real(r.den)
}

fn near(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance * a.abs().max(b.abs()).max(1e-300) + 1e-300
}

fn kind(code: i32) -> i32 {
    c::rm_fluidnetwork_error_kind(code)
}

const NONE: RmRatio = RmRatio { num: -7, den: -7 };

#[test]
fn ratio_form_agrees_with_the_plain_function() {
    let mut exact = 0;
    for case in &CASES {
        let ratios: Vec<RmRatio> = example(case.name).iter().map(|t| decimal(t)).collect();
        let plain_in: Vec<f64> = example(case.name)
            .iter()
            .map(|t| t.trim_end_matches("_f64").parse().unwrap())
            .collect();
        let mut expected = vec![0.0; case.outputs];
        assert_eq!((case.plain)(&plain_in, &mut expected), 0, "{}", case.name);
        let mut got = vec![NONE; case.outputs];
        let status = (case.ratio)(&ratios, &mut got);
        if status == 0 {
            exact += 1;
            for (g, e) in got.iter().zip(&expected) {
                assert!(
                    g.den > 0 && near(value(*g), *e, 1e-12),
                    "{}: {g:?} {e}",
                    case.name
                );
            }
        } else {
            assert_eq!(
                kind(status),
                NO_VALUE,
                "{}: a result that does not fit is an error",
                case.name
            );
            assert!(
                got.iter().all(|g| *g == NONE),
                "{}: the output changes only on success",
                case.name
            );
        }
    }
    assert!(exact >= 5, "too few exact results: {exact}");
}

#[test]
fn integer_form_agrees_with_the_plain_function() {
    for case in &CASES {
        let ints: Vec<i64> = example(case.name)
            .iter()
            .map(|t| (decimal(t).num / decimal(t).den).max(1))
            .collect();
        let floats: Vec<f64> = ints.iter().map(|i| real(*i)).collect();
        let mut expected = vec![0.0; case.outputs];
        let plain = (case.plain)(&floats, &mut expected);
        let mut got = vec![NONE; case.outputs];
        let status = (case.integer)(&ints, &mut got);
        if plain == 0 && status == 0 {
            for (g, e) in got.iter().zip(&expected) {
                assert!(near(value(*g), *e, 1e-12), "{}: {g:?} {e}", case.name);
            }
        } else if plain == 0 {
            assert_eq!(kind(status), NO_VALUE, "{}", case.name);
        } else {
            assert_ne!(
                status, 0,
                "{}: the plain function refuses these integers",
                case.name
            );
        }
    }
}

#[test]
fn f32_form_agrees_with_the_plain_function() {
    for case in &CASES {
        let plain_in: Vec<f64> = example(case.name)
            .iter()
            .map(|t| t.trim_end_matches("_f64").parse().unwrap())
            .collect();
        let single_in: Vec<f32> = example(case.name)
            .iter()
            .map(|t| t.trim_end_matches("_f64").parse().unwrap())
            .collect();
        let mut expected = vec![0.0; case.outputs];
        assert_eq!((case.plain)(&plain_in, &mut expected), 0, "{}", case.name);
        let mut got = vec![0.0_f32; case.outputs];
        assert_eq!((case.single)(&single_in, &mut got), 0, "{}", case.name);
        for (g, e) in got.iter().zip(&expected) {
            assert!(near(f64::from(*g), *e, 1e-2), "{}: {g} {e}", case.name);
        }
    }
}

#[test]
fn an_integer_above_2_pow_53_is_an_error() {
    for case in &CASES {
        let mut ints = vec![1_i64; example(case.name).len()];
        for position in 0..ints.len() {
            ints[position] = TWO_53_PLUS_1;
            let mut out = vec![NONE; case.outputs];
            let status = (case.integer)(&ints, &mut out);
            assert_eq!(
                kind(status),
                INVALID,
                "{} i64 argument {position}",
                case.name
            );
            assert!(out.iter().all(|g| *g == NONE), "{}", case.name);
            let mut ratios = vec![RmRatio { num: 1, den: 1 }; ints.len()];
            ratios[position] = RmRatio {
                num: TWO_53_PLUS_1,
                den: 1,
            };
            assert_eq!(
                kind((case.ratio)(&ratios, &mut out)),
                INVALID,
                "{} ratio argument {position}",
                case.name
            );
            ints[position] = 1;
        }
    }
}

#[test]
fn a_denominator_of_0_is_an_error() {
    for case in &CASES {
        let mut ratios: Vec<RmRatio> = example(case.name).iter().map(|t| decimal(t)).collect();
        let last = ratios.len() - 1;
        ratios[last].den = 0;
        let mut out = vec![NONE; case.outputs];
        let status = (case.ratio)(&ratios, &mut out);
        assert_eq!(kind(status), INVALID, "{}", case.name);
        assert!(out.iter().all(|g| *g == NONE), "{}", case.name);
    }
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    let big: f32 = "1e39".parse().unwrap();
    assert!(big.is_infinite());
    for case in &CASES {
        let mut out = vec![0.5_f32; case.outputs];
        let status = (case.single)(&vec![big; example(case.name).len()], &mut out);
        assert_ne!(status, 0, "{}", case.name);
        assert!(
            out.iter().all(|g| g.to_bits() == 0.5_f32.to_bits()),
            "{}",
            case.name
        );
    }
}

#[test]
fn the_largest_integer_that_f64_holds_is_not_refused() {
    for case in &CASES {
        let mut ints = vec![1_i64; example(case.name).len()];
        ints.iter_mut().take(1).for_each(|i| *i = 1 << 53);
        let floats: Vec<f64> = ints.iter().map(|i| real(*i)).collect();
        let mut expected = vec![0.0; case.outputs];
        let plain = (case.plain)(&floats, &mut expected);
        let mut out = vec![NONE; case.outputs];
        let status = (case.integer)(&ints, &mut out);
        assert!(
            status == plain || kind(status) == NO_VALUE,
            "{}: 2^53 is a number of f64",
            case.name
        );
    }
}

/// The coverage test: each form of the list is in the header, or the page says why not.
#[test]
fn each_form_of_the_list_is_there_or_the_page_says_why_not() {
    let header = read("capi/include/ricemath_fluidnetwork.h")
        + &read("capi/include/ricemath_fluidnetwork_forms.h");
    let page = read("docs/c-api.md");
    assert_eq!(page.matches("## Number types").count(), 1);
    let section = page
        .split("## Number types")
        .nth(1)
        .expect("the page has the section Number types");
    let section = section.split("\n## ").next().unwrap_or_default();
    let mut checked = 0;
    for (name, f32_form, ratio, _) in rows() {
        let has = |suffix: &str| header.contains(&format!("rm_fluidnetwork_{name}{suffix}("));
        if !has("") {
            continue;
        }
        checked += 1;
        if f32_form != "-" {
            assert!(has("_f32"), "{name}: the form _f32 is missing");
        }
        if ratio != "-" && !(has("_ratio") && has("_i64")) {
            assert!(
                section.contains(&format!("`{name}`")),
                "{name}: the page does not say why it has no _ratio and _i64"
            );
        }
    }
    assert!(checked > 20, "{checked}");
}
