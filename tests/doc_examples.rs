//! Given repository documentation, verify examples, the public function index and search metadata.

use ricemath_fluid_network::{Error, hazen_williams_loss};

// README example begins
fn main() -> Result<(), Error> {
    // Test inputs: flow in m^3/s, length and inner diameter in m; C is dimensionless.
    let [head_loss, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
    let [reverse_loss, reverse_slope] = hazen_williams_loss(-0.1_f64, 1000.0, 0.3, 130.0)?;
    assert!(head_loss > 0.0); // m of water
    assert!(slope > 0.0); // m / (m^3/s)
    assert_eq!(reverse_loss.to_bits(), (-head_loss).to_bits());
    assert_eq!(reverse_slope.to_bits(), slope.to_bits());
    Ok(())
}
// README example ends

#[test]
fn given_readme_when_example_runs_then_loss_and_reverse_flow_agree() -> Result<(), Error> {
    main()?;
    let source = include_str!("doc_examples.rs");
    let example = source.split_once("// README example begins\n").unwrap().1;
    let example = example.split_once("// README example ends").unwrap().0;
    let readme = include_str!("../README.md");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(
        blocks.len(),
        2,
        "each Rust block must have an executable test"
    );
    let block = blocks.first().unwrap().split_once("```").unwrap().0;
    let expected =
        format!("use ricemath_fluid_network::{{Error, hazen_williams_loss}};\n\n{example}");
    assert_eq!(block, expected);
    Ok(())
}

#[test]
fn given_root_exports_when_reading_index_then_every_function_has_units() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split_once(';').unwrap().0;
        let names = declaration.split_once("::").unwrap().1;
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
                let needle = format!("[`{name}`]");
                let row = readme.lines().find(|line| line.contains(&needle)).unwrap();
                assert!(row.starts_with('|') && row.ends_with('|'), "{name}");
                assert!(row.split('|').count() >= 5, "{name} needs units and method");
            }
        }
    }
    assert_eq!(
        readme
            .lines()
            .filter(|line| line.starts_with("## "))
            .count(),
        11
    );
}

fn value<'a>(text: &'a str, key: &str) -> &'a str {
    let prefix = format!("{key} = ");
    text.lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .unwrap()
}

fn strings(value: &str) -> Vec<&str> {
    value.split('"').skip(1).step_by(2).collect()
}

#[test]
fn given_package_when_searching_then_metadata_is_bounded_and_discoverable() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (text, limit) in [(cargo, 200), (metadata, 350)] {
        let description = strings(value(text, "description"));
        let description = description.first().unwrap();
        assert!(!description.is_empty() && description.chars().count() <= limit);
    }
    for (text, key, max) in [(cargo, "keywords", 5), (metadata, "topics", 20)] {
        let entries = strings(value(text, key));
        assert!(!entries.is_empty() && entries.len() <= max);
        for entry in entries {
            assert!(
                entry
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            );
        }
    }
    let categories = strings(value(cargo, "categories"));
    assert_ne!(categories.len(), 0);
    for category in categories {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let phrases = strings(value(metadata, "search_phrases"));
    assert!((10..=20).contains(&phrases.len()));
    assert!(phrases.iter().all(|phrase| !phrase.trim().is_empty()));
}

mod network_example {
    // README network example begins
    use ricemath_fluid_network::{
        Error, FixedHead, Junction, Law, Network, Options, Pipe, gga_solve, pipe_loss,
    };

    fn main() -> Result<(), Error> {
        let junctions = [
            Junction {
                elevation: 0.0_f64,
                demand: 0.01,
            },
            Junction {
                elevation: 0.0,
                demand: 0.02,
            },
        ];
        let reservoirs = [FixedHead { head: 50.0 }];
        let pipe = Pipe {
            start: 2,
            end: 0,
            length: 100.0,
            diameter: 0.3,
            roughness: 130.0,
            minor_loss: 0.0,
            open: true,
        };
        let pipes = [
            pipe,
            Pipe {
                start: 0,
                end: 1,
                ..pipe
            },
        ];
        let network = Network {
            junctions: &junctions,
            fixed: &reservoirs,
            pipes: &pipes,
        };
        // work_len(2, 2) = 2 * (2 + 1) + 2 * 2 = 10.
        let mut work = [0.0; 10];
        let (mut heads, mut flows) = ([0.0; 2], [0.0; 2]);
        gga_solve(
            &network,
            |k, q| pipe_loss(Law::HazenWilliams, &pipes[k], q),
            &Options::standard(),
            &mut work,
            &mut heads,
            &mut flows,
        )?;
        assert!((flows[0] - 0.03).abs() < 1e-12);
        assert!((flows[1] - 0.02).abs() < 1e-12);
        let [loss, _] = pipe_loss(Law::HazenWilliams, &pipes[0], flows[0])?;
        assert!((heads[0] - (50.0 - loss)).abs() < 1e-10);
        Ok(())
    }
    // README network example ends

    #[test]
    fn given_readme_when_network_runs_then_flows_and_heads_agree() -> Result<(), Error> {
        main()?;
        let source = include_str!("doc_examples.rs");
        let example = source
            .split_once("// README network example begins\n")
            .unwrap()
            .1;
        let example = example
            .split_once("// README network example ends")
            .unwrap()
            .0;
        // rustfmt indents the module contents by four spaces.
        let example = example
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let readme = include_str!("../README.md");
        let block = readme
            .split("```rust\n")
            .nth(2)
            .unwrap()
            .split_once("```")
            .unwrap()
            .0;
        assert_eq!(block.trim_end(), example.trim_end());
        Ok(())
    }
}

#[test]
fn hazen_williams_head_loss_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{hazen_williams_loss, hazen_williams_resistance};
    // Synthetic inputs: q = 0.1 m^3/s, length = 1000 m, diameter = 0.3 m, C = 130.
    let [h, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
    let r = hazen_williams_resistance(1000.0_f64, 0.3, 130.0)?;
    println!("loss = {h} m; dh/dq = {slope} m/(m^3/s); resistance = {r}");
    assert!(h > 0.0 && slope > 0.0 && r > 0.0);
    Ok(())
}

#[test]
fn darcy_weisbach_head_loss_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{darcy_friction_factor, darcy_weisbach_loss, reynolds};
    // Synthetic inputs: q in m^3/s; length, diameter, absolute roughness in m.
    let (q, length, diameter, roughness, viscosity) = (0.01_f64, 100.0, 0.2, 0.0001, 1e-6);
    let re = reynolds(q, diameter, viscosity)?; // Kinematic viscosity in m^2/s.
    let f = darcy_friction_factor(re, roughness / diameter)?;
    let [h, slope] = darcy_weisbach_loss(q, length, diameter, roughness, viscosity)?;
    println!("Re = {re}; Darcy f = {f}; loss = {h} m; dh/dq = {slope} m/(m^3/s)");
    assert!(re > 0.0 && f > 0.0 && h > 0.0 && slope > 0.0);
    Ok(())
}

#[test]
fn manning_full_pipe_head_loss_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::manning_loss;
    // Synthetic inputs: q = 0.1 m^3/s, length = 100 m, diameter = 0.3 m.
    let [h, slope] = manning_loss(0.1_f64, 100.0, 0.3, 0.013)?; // n in s/m^(1/3).
    println!("loss = {h} m; dh/dq = {slope} m/(m^3/s)");
    assert!(h > 0.0 && slope > 0.0);
    Ok(())
}

#[test]
fn minor_loss_from_coefficient_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::minor_loss;
    // Synthetic inputs: q = 0.1 m^3/s, diameter = 0.3 m, dimensionless K = 2.
    let [h, slope] = minor_loss(0.1_f64, 0.3, 2.0)?;
    println!("fitting loss = {h} m; dh/dq = {slope} m/(m^3/s)");
    assert!(h > 0.0 && slope > 0.0);
    Ok(())
}

#[test]
fn pump_curve_and_head_gain_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{pump_curve_one_point, pump_curve_three_points, pump_gain};
    // Synthetic points [flow in m^3/s, head in m]; speed is a dimensionless ratio.
    let curve = pump_curve_one_point(1.0_f64, 3.0)?;
    let fitted = pump_curve_three_points([[0.0_f64, 4.0], [1.0, 3.0], [2.0, 0.0]])?;
    let [head, slope] = pump_gain(fitted, 1.0, 1.0)?;
    println!("one-point curve = {curve:?}; fitted curve = {fitted:?}");
    println!("gain = {head} m; dh/dq = {slope} m/(m^3/s)");
    assert_eq!(head.to_bits(), 3.0_f64.to_bits());
    assert!(slope < 0.0);
    Ok(())
}

#[test]
fn given_guides_when_reading_rust_blocks_then_each_matches_a_running_test() {
    let source = include_str!("doc_examples.rs");
    for (page, test) in [
        (
            "hazen-williams-head-loss",
            "hazen_williams_head_loss_block_1",
        ),
        (
            "darcy-weisbach-head-loss",
            "darcy_weisbach_head_loss_block_1",
        ),
        (
            "manning-full-pipe-head-loss",
            "manning_full_pipe_head_loss_block_1",
        ),
        (
            "minor-loss-from-coefficient",
            "minor_loss_from_coefficient_block_1",
        ),
        (
            "pump-curve-and-head-gain",
            "pump_curve_and_head_gain_block_1",
        ),
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap();
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "{page}: each Rust block needs a test");
        let block = blocks[0].split_once("```").unwrap().0;
        let body = block.split_once("{\n").unwrap().1;
        let signature = format!("fn {test}() -> Result<(), Error> {{\n");
        let tested = source.split_once(&signature).unwrap().1;
        let tested = tested.split_once("\n}\n").unwrap().0;
        assert_eq!(
            body.trim_end(),
            format!("{tested}\n}}").trim_end(),
            "{page}"
        );
    }
}
