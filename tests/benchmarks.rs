//! Checks the measured table and the SIMD instructions.

use core::error::Error;

#[test]
fn given_benchmark_document_when_read_then_all_measurements_and_command_exist()
-> Result<(), Box<dyn Error>> {
    let doc = include_str!("../docs/benchmarks.md");
    assert!(
        doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch")
    );
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) | Loop/SIMD |"));
    for metadata in ["Processor family:", "Active kernel:", "Compiler:"] {
        assert!(doc.contains(metadata));
    }
    let mut expected = Vec::new();
    for function in ["`reynolds_batch`", "`minor_loss_batch`"] {
        for kind in ["f32", "f64"] {
            for count in ["64", "1000", "100000"] {
                expected.push(format!("{function}/{kind}/{count}"));
            }
        }
    }
    let mut actual = Vec::new();
    for row in doc
        .lines()
        .filter(|row| row.starts_with("| `") && row.contains("_batch`"))
    {
        let fields: Vec<_> = row.trim_matches('|').split('|').map(str::trim).collect();
        let [function, kind, count, scalar, batch, simd, gain] = fields.as_slice() else {
            return Err("measurement row must have seven columns".into());
        };
        actual.push(format!("{function}/{kind}/{count}"));
        let ratio = scalar.parse::<f64>()? / simd.parse::<f64>()?;
        assert!((gain.parse::<f64>()? - ratio).abs() < 0.001);
        for value in [scalar, batch, simd, gain] {
            let number: f64 = value.parse()?;
            assert!(number.is_finite() && number > 0.0);
        }
    }
    expected.sort();
    actual.sort();
    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn given_readme_when_read_then_simd_enablement_and_bits_are_explicit() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits"));
    assert!(readme.contains("docs/benchmarks.md"));
}
