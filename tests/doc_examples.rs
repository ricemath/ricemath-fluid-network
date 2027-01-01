//! Given repository documentation, verify examples, the public function index and search metadata.

use core::cell::RefCell;
use ricemath_fluid_network::Error;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// In this file, `println!` keeps the printed text so that a test can compare it with the README.
macro_rules! println {
    ($($arg:tt)*) => {
        OUT.with(|out| {
            let mut out = out.borrow_mut();
            out.push_str(&format!($($arg)*));
            out.push('\n');
        })
    };
}

mod quick_result {
    use super::OUT;
    // example quick_result begins
    use ricemath_fluid_network::{Error, hazen_williams_loss};

    fn main() -> Result<(), Error> {
        // Flow in m^3/s, length and inner diameter in m, C without unit.
        let [head_loss, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
        println!("head loss = {head_loss:.3} m");
        println!("slope = {slope:.1} m per m^3/s");
        Ok(())
    }
    // example quick_result ends

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod quick_error {
    use super::OUT;
    // example quick_error begins
    use ricemath_fluid_network::{Error, hazen_williams_loss};

    fn main() {
        // The diameter is negative, so the call gives an error.
        let result: Result<[f64; 2], Error> = hazen_williams_loss(0.1, 1000.0, -0.3, 130.0);
        match result {
            Ok([head_loss, _]) => println!("head loss = {head_loss:.3} m"),
            Err(error) => println!("error: {error}"),
        }
    }
    // example quick_error ends

    pub(crate) fn run() {
        main();
    }
}

fn example_hazen_williams_resistance() -> Result<(), Error> {
    // example hazen_williams_resistance begins
    use ricemath_fluid_network::hazen_williams_resistance;

    let r = hazen_williams_resistance(1000.0_f64, 0.3, 130.0)?;
    println!("r = {r:.1}");
    // example hazen_williams_resistance ends
    Ok(())
}

fn example_hazen_williams_loss() -> Result<(), Error> {
    // example hazen_williams_loss begins
    use ricemath_fluid_network::hazen_williams_loss;

    let [h, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
    println!("h = {h:.3} m, slope = {slope:.1}");
    // example hazen_williams_loss ends
    Ok(())
}

fn example_reynolds() -> Result<(), Error> {
    // example reynolds begins
    use ricemath_fluid_network::reynolds;

    let re = reynolds(0.05_f64, 0.2, 1.0e-6)?;
    println!("Re = {re:.0}");
    // example reynolds ends
    Ok(())
}

fn example_darcy_friction_factor() -> Result<(), Error> {
    // example darcy_friction_factor begins
    use ricemath_fluid_network::darcy_friction_factor;

    let f = darcy_friction_factor(100_000.0_f64, 0.001)?;
    println!("f = {f:.4}");
    // example darcy_friction_factor ends
    Ok(())
}

fn example_darcy_weisbach_loss() -> Result<(), Error> {
    // example darcy_weisbach_loss begins
    use ricemath_fluid_network::darcy_weisbach_loss;

    let [h, slope] = darcy_weisbach_loss(0.05_f64, 100.0, 0.2, 0.0001, 1.0e-6)?;
    println!("h = {h:.3} m, slope = {slope:.1}");
    // example darcy_weisbach_loss ends
    Ok(())
}

fn example_manning_loss() -> Result<(), Error> {
    // example manning_loss begins
    use ricemath_fluid_network::manning_loss;

    let [h, slope] = manning_loss(0.05_f64, 100.0, 0.2, 0.013)?;
    println!("h = {h:.3} m, slope = {slope:.1}");
    // example manning_loss ends
    Ok(())
}

fn example_minor_loss() -> Result<(), Error> {
    // example minor_loss begins
    use ricemath_fluid_network::minor_loss;

    let [h, slope] = minor_loss(0.05_f64, 0.2, 0.5)?;
    println!("h = {h:.4} m, slope = {slope:.2}");
    // example minor_loss ends
    Ok(())
}

fn example_pipe_loss() -> Result<(), Error> {
    // example pipe_loss begins
    use ricemath_fluid_network::{Law, Pipe, pipe_loss};

    let pipe = Pipe {
        start: 0,
        end: 1,
        length: 100.0_f64,
        diameter: 0.2,
        roughness: 130.0,
        minor_loss: 1.0,
        open: true,
    };
    let [h, slope] = pipe_loss(Law::HazenWilliams, &pipe, 0.05)?;
    println!("h = {h:.3} m, slope = {slope:.1}");
    // example pipe_loss ends
    Ok(())
}

fn example_pump_curve_one_point() -> Result<(), Error> {
    // example pump_curve_one_point begins
    use ricemath_fluid_network::pump_curve_one_point;

    let [h0, r, c] = pump_curve_one_point(0.05_f64, 30.0)?;
    println!("h0 = {h0:.1} m, r = {r:.0}, c = {c}");
    // example pump_curve_one_point ends
    Ok(())
}

fn example_pump_curve_three_points() -> Result<(), Error> {
    // example pump_curve_three_points begins
    use ricemath_fluid_network::pump_curve_three_points;

    let points = [[0.0_f64, 40.0], [0.05, 32.0], [0.1, 15.0]];
    let [h0, r, c] = pump_curve_three_points(points)?;
    println!("h0 = {h0:.1} m, r = {r:.1}, c = {c:.3}");
    // example pump_curve_three_points ends
    Ok(())
}

fn example_pump_gain() -> Result<(), Error> {
    // example pump_gain begins
    use ricemath_fluid_network::{pump_curve_one_point, pump_gain};

    let curve = pump_curve_one_point(0.05_f64, 30.0)?;
    let [h, slope] = pump_gain(curve, 1.0, 0.03)?;
    println!("gain = {h:.2} m, slope = {slope:.1}");
    // example pump_gain ends
    Ok(())
}

fn example_emitter_flow() -> Result<(), Error> {
    // example emitter_flow begins
    use ricemath_fluid_network::emitter_flow;

    let [q, slope] = emitter_flow(0.001_f64, 0.5, 20.0)?;
    println!("q = {q:.5} m^3/s, slope = {slope:.6}");
    // example emitter_flow ends
    Ok(())
}

fn example_pressure_demand() -> Result<(), Error> {
    // example pressure_demand begins
    use ricemath_fluid_network::pressure_demand;

    let [q, slope] = pressure_demand(0.01_f64, 0.0, 20.0, 12.0, 0.5)?;
    println!("q = {q:.5} m^3/s, slope = {slope:.6}");
    // example pressure_demand ends
    Ok(())
}

fn example_tank_area() -> Result<(), Error> {
    // example tank_area begins
    use ricemath_fluid_network::{Tank, tank_area};

    let tank = Tank {
        elevation: 30.0_f64,
        init_level: 2.0,
        min_level: 0.5,
        max_level: 5.0,
        diameter: 10.0,
    };
    let area = tank_area(&tank)?;
    println!("area = {area:.2} m^2");
    // example tank_area ends
    Ok(())
}

fn example_tank_volume() -> Result<(), Error> {
    // example tank_volume begins
    use ricemath_fluid_network::{Tank, tank_volume};

    let tank = Tank {
        elevation: 30.0_f64,
        init_level: 2.0,
        min_level: 0.5,
        max_level: 5.0,
        diameter: 10.0,
    };
    let volume = tank_volume(&tank, 2.0)?;
    println!("volume = {volume:.2} m^3");
    // example tank_volume ends
    Ok(())
}

fn example_tank_step() -> Result<(), Error> {
    // example tank_step begins
    use ricemath_fluid_network::{Tank, tank_step};

    let tank = Tank {
        elevation: 30.0_f64,
        init_level: 2.0,
        min_level: 0.5,
        max_level: 5.0,
        diameter: 10.0,
    };
    let level = tank_step(&tank, 2.0, 0.01, 3600.0)?;
    println!("level = {level:.4} m");
    // example tank_step ends
    Ok(())
}

fn example_pattern_factor() -> Result<(), Error> {
    // example pattern_factor begins
    use ricemath_fluid_network::pattern_factor;

    let factors = [0.6_f64, 1.0, 1.4];
    let factor = pattern_factor(&factors, 3600.0, 5400.0)?;
    println!("factor = {factor}");
    // example pattern_factor ends
    Ok(())
}

fn example_gga_solve() -> Result<(), Error> {
    // example gga_solve begins
    use ricemath_fluid_network::{
        FixedHead, Junction, Law, Network, Options, Pipe, gga_solve, pipe_loss, work_len,
    };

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
    let mut work = vec![0.0; work_len(2, 2)];
    let (mut heads, mut flows) = ([0.0; 2], [0.0; 2]);
    let stats = gga_solve(
        &network,
        |k, q| pipe_loss(Law::HazenWilliams, &pipes[k], q),
        &Options::standard(),
        &mut work,
        &mut heads,
        &mut flows,
    )?;
    println!("heads = [{:.4}, {:.4}] m", heads[0], heads[1]);
    println!("flows = [{:.4}, {:.4}] m^3/s", flows[0], flows[1]);
    println!("rounds = {}", stats.iterations);
    // example gga_solve ends
    Ok(())
}

fn example_eps_run() -> Result<(), Error> {
    // example eps_run begins
    use ricemath_fluid_network::{
        EpsBuffers, EpsModel, EpsResults, FixedHead, Junction, Law, Options, Pipe, Tank, eps_run,
        work_len,
    };

    let junctions = [Junction {
        elevation: 0.0_f64,
        demand: 0.01,
    }];
    let tanks = [Tank {
        elevation: 30.0,
        init_level: 2.0,
        min_level: 0.5,
        max_level: 5.0,
        diameter: 10.0,
    }];
    let pipes = [Pipe {
        start: 1,
        end: 0,
        length: 100.0,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 0.0,
        open: true,
    }];
    let model = EpsModel {
        junctions: &junctions,
        reservoirs: &[],
        tanks: &tanks,
        pipes: &pipes,
        law: Law::HazenWilliams,
        pattern: &[1.0, 2.0],
        pattern_step: 60.0,
        hydraulic_step: 60.0,
        steps: 2,
    };
    let mut work = vec![0.0; work_len(1, 1)];
    let mut scratch = junctions;
    let mut fixed = [FixedHead { head: 0.0 }; 1];
    let (mut heads, mut flows, mut levels) = ([0.0; 2], [0.0; 2], [0.0; 3]);
    eps_run(
        &model,
        &Options::standard(),
        EpsBuffers {
            work: &mut work,
            junctions: &mut scratch,
            fixed: &mut fixed,
        },
        EpsResults {
            heads: &mut heads,
            flows: &mut flows,
            levels: &mut levels,
        },
    )?;
    println!("flows = [{:.5}, {:.5}] m^3/s", flows[0], flows[1]);
    println!(
        "levels = [{:.4}, {:.4}, {:.4}] m",
        levels[0], levels[1], levels[2]
    );
    // example eps_run ends
    Ok(())
}

fn example_inp_counts() -> Result<(), Error> {
    // example inp_counts begins
    use ricemath_fluid_network::inp_counts;

    let text = "[JUNCTIONS]
     J1 10 0.5
     J2 8 0.25
    [RESERVOIRS]
     R1 50
    [PIPES]
     P1 R1 J1 500 300 120
     P2 J1 J2 400 200 120
    [OPTIONS]
     Units LPS
     Headloss H-W
    [END]
    ";
    let counts = inp_counts(text)?;
    println!(
        "{} junctions, {} reservoirs, {} tanks, {} pipes",
        counts.junctions, counts.reservoirs, counts.tanks, counts.pipes
    );
    // example inp_counts ends
    Ok(())
}

fn example_inp_read() -> Result<(), Error> {
    // example inp_read begins
    use ricemath_fluid_network::{FixedHead, InpTables, Junction, Pipe, inp_counts, inp_read};

    let text = "[JUNCTIONS]
     J1 10 0.5
     J2 8 0.25
    [RESERVOIRS]
     R1 50
    [PIPES]
     P1 R1 J1 500 300 120
     P2 J1 J2 400 200 120
    [OPTIONS]
     Units LPS
     Headloss H-W
    [END]
    ";
    let counts = inp_counts(text)?;
    let mut junctions = vec![
        Junction {
            elevation: 0.0_f64,
            demand: 0.0
        };
        counts.junctions
    ];
    let mut reservoirs = vec![FixedHead { head: 0.0 }; counts.reservoirs];
    let mut pipes = vec![
        Pipe {
            start: 0,
            end: 0,
            length: 1.0,
            diameter: 1.0,
            roughness: 1.0,
            minor_loss: 0.0,
            open: true,
        };
        counts.pipes
    ];
    let mut tables = InpTables {
        junction_ids: &mut vec![""; counts.junctions],
        junctions: &mut junctions,
        reservoir_ids: &mut vec![""; counts.reservoirs],
        reservoirs: &mut reservoirs,
        tank_ids: &mut [],
        tanks: &mut [],
        pipe_ids: &mut vec![""; counts.pipes],
        pipes: &mut pipes,
    };
    let options = inp_read(text, &mut tables)?;
    println!(
        "units = {:?}, headloss = {:?}",
        options.units, options.headloss
    );
    println!(
        "{} has demand {} (file flow unit)",
        tables.junction_ids[0], tables.junctions[0].demand
    );
    println!(
        "{} runs from node {} to node {}",
        tables.pipe_ids[0], tables.pipes[0].start, tables.pipes[0].end
    );
    // example inp_read ends
    Ok(())
}

fn example_flow_unit_factor() {
    // example flow_unit_factor begins
    use ricemath_fluid_network::{FlowUnits, flow_unit_factor};

    let factor = flow_unit_factor::<f64>(FlowUnits::Lps);
    println!("1 L/s = {factor} m^3/s");
    // example flow_unit_factor ends
}

fn example_work_len() {
    // example work_len begins
    use ricemath_fluid_network::work_len;

    println!("work values = {}", work_len(2, 2));
    // example work_len ends
}

fn example_check_slices() {
    // example check_slices begins
    use ricemath_fluid_network::{FixedHead, Junction, Network, Pipe, check_slices};

    let junctions = [Junction {
        elevation: 0.0_f64,
        demand: 0.01,
    }];
    let reservoirs = [FixedHead { head: 50.0 }];
    let pipes = [Pipe {
        start: 1,
        end: 0,
        length: 100.0,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 0.0,
        open: true,
    }];
    let network = Network {
        junctions: &junctions,
        fixed: &reservoirs,
        pipes: &pipes,
    };
    let (work, heads, flows) = ([0.0; 4], [0.0; 1], [0.0; 2]);
    match check_slices(&network, &work, &heads, &flows) {
        Ok(()) => println!("sizes are right"),
        Err(error) => println!("error: {error}"),
    }
    // example check_slices ends
}

type Example = (&'static str, fn() -> Result<(), Error>);

const EXAMPLES: &[Example] = &[
    ("quick_result", quick_result::run),
    ("quick_error", || {
        quick_error::run();
        Ok(())
    }),
    (
        "hazen_williams_resistance",
        example_hazen_williams_resistance,
    ),
    ("hazen_williams_loss", example_hazen_williams_loss),
    ("reynolds", example_reynolds),
    ("darcy_friction_factor", example_darcy_friction_factor),
    ("darcy_weisbach_loss", example_darcy_weisbach_loss),
    ("manning_loss", example_manning_loss),
    ("minor_loss", example_minor_loss),
    ("pipe_loss", example_pipe_loss),
    ("pump_curve_one_point", example_pump_curve_one_point),
    ("pump_curve_three_points", example_pump_curve_three_points),
    ("pump_gain", example_pump_gain),
    ("emitter_flow", example_emitter_flow),
    ("pressure_demand", example_pressure_demand),
    ("tank_area", example_tank_area),
    ("tank_volume", example_tank_volume),
    ("tank_step", example_tank_step),
    ("pattern_factor", example_pattern_factor),
    ("gga_solve", example_gga_solve),
    ("eps_run", example_eps_run),
    ("inp_counts", example_inp_counts),
    ("inp_read", example_inp_read),
    ("flow_unit_factor", || {
        example_flow_unit_factor();
        Ok(())
    }),
    ("work_len", || {
        example_work_len();
        Ok(())
    }),
    ("check_slices", || {
        example_check_slices();
        Ok(())
    }),
];

/// Gives the code of one example, without the indent of the test file.
fn example_code(name: &str) -> String {
    let source = include_str!("doc_examples.rs");
    let begin = format!("// example {name} begins\n");
    let end = format!("// example {name} ends");
    let code = source
        .split_once(&begin)
        .unwrap()
        .1
        .split_once(&end)
        .unwrap()
        .0;
    let code = code.rsplit_once('\n').unwrap().0;
    let lines: Vec<_> = code
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect();
    lines.join("\n") + "\n"
}

/// Runs one example and gives the text that it printed.
fn example_output(run: fn() -> Result<(), Error>) -> String {
    OUT.with(|out| out.borrow_mut().clear());
    run().unwrap();
    OUT.with(|out| out.borrow().clone())
}

// The README breaks long Rust lines at 72 characters; the test source keeps rustfmt layout.
// Both layouts hold the same tokens, so compare without white space and trailing commas.
fn squeeze(code: &str) -> String {
    let flat: String = code.split_whitespace().collect();
    flat.replace(",)", ")").replace(",}", "}")
}

#[test]
fn given_readme_rust_blocks_when_measured_then_no_line_is_longer_than_72() {
    let readme = include_str!("../README.md");
    let mut in_rust = false;
    for line in readme.lines() {
        if line.starts_with("```") {
            in_rust = line == "```rust";
        } else if in_rust {
            assert!(line.chars().count() <= 72, "{line}");
        }
    }
}

#[test]
fn given_readme_when_listing_tables_then_none_has_four_columns() {
    let readme = include_str!("../README.md");
    for line in readme.lines().filter(|line| line.starts_with('|')) {
        assert!(line.matches('|').count() <= 4, "{line}");
    }
}

#[test]
fn given_readme_examples_when_they_run_then_each_block_is_followed_by_its_printed_result() {
    let readme = include_str!("../README.md");
    for (name, run) in EXAMPLES {
        let tail = format!("```\n\n```text\n{}```\n", example_output(*run));
        let scope = if name.starts_with("quick_") {
            readme
        } else {
            let heading = format!("\n### `{name}`\n");
            let section = readme.split_once(&heading).unwrap().1;
            section.split("\n### ").next().unwrap()
        };
        let want = squeeze(&example_code(name));
        let found = scope.split("```rust\n").skip(1).any(|part| {
            part.split_once(&tail)
                .is_some_and(|(code, _)| squeeze(code) == want)
        });
        assert!(found, "README example {name}\n{want}");
    }
}

#[test]
fn given_worked_examples_when_they_run_then_rust_and_python_show_the_tested_result() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !path.parent().is_some_and(std::path::Path::exists) {
        eprintln!("documentation pages are absent in this unpacked crate");
        return;
    }
    let page = std::fs::read_to_string(path).unwrap();
    let examples: [Example; 3] = [
        ("hazen_williams_loss", example_hazen_williams_loss),
        ("pump_gain", example_pump_gain),
        ("pattern_factor", example_pattern_factor),
    ];
    let sections: Vec<_> = page.split("\n## ").skip(1).collect();
    assert!(
        sections.len() >= 3,
        "worked examples page needs three examples"
    );
    for (name, run) in examples {
        let section = sections
            .iter()
            .copied()
            .find(|section| section.contains("```rust\n") && section.contains(name))
            .unwrap_or_else(|| panic!("missing worked example for {name}"));
        let rust = section
            .split_once("```rust\n")
            .unwrap()
            .1
            .split_once("```\n")
            .unwrap()
            .0;
        let python = section
            .split_once("```python\n")
            .unwrap()
            .1
            .split_once("```\n")
            .unwrap()
            .0;
        let output = section
            .split_once("```text\n")
            .unwrap()
            .1
            .split_once("```\n")
            .unwrap()
            .0;
        assert!(python.contains(name), "Python example for {name}");
        assert_eq!(
            squeeze(rust),
            squeeze(&example_code(name)),
            "Rust example for {name}"
        );
        assert_eq!(output, example_output(run), "printed result for {name}");
    }
}

#[test]
fn given_readme_when_counting_printed_results_then_each_example_has_a_tested_copy() {
    let readme = include_str!("../README.md");
    let blocks = readme.matches("```\n\n```text\n").count();
    assert_eq!(blocks, EXAMPLES.len());
}

#[test]
fn given_root_exports_when_reading_index_then_every_function_has_units() {
    let readme = include_str!("../README.md");
    let functions = include_str!("../docs/pages/functions.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split_once(';').unwrap().0;
        let names = declaration.split_once("::").unwrap().1;
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            // the `_u` and `_propagate` forms are covered by the row of the plain function
            let uncertain_form = ["_u", "_propagate"].iter().any(|end| {
                name.strip_suffix(end)
                    .is_some_and(|base| readme.contains(&format!("[`{base}`](#{base})")))
            });
            if !uncertain_form && name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
                let needle = format!("[`{name}`](#{name})");
                let row = readme
                    .lines()
                    .chain(functions.lines())
                    .find(|line| line.contains(&needle))
                    .unwrap_or_else(|| panic!("{name} needs a function index entry"));
                assert!(row.starts_with("- "), "{name}");
                assert!(row.contains("; inputs "), "{name} needs units and method");
            }
        }
    }
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        assert!(readme.lines().any(|line| line == heading), "{heading}");
    }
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
    for page in [
        "hazen-williams-head-loss",
        "darcy-weisbach-head-loss",
        "manning-full-pipe-head-loss",
        "minor-loss-from-coefficient",
        "pump-curve-and-head-gain",
        "emitter-flow-and-pressure-demand",
        "tank-levels-and-demand-patterns",
        "select-pipe-head-loss-law",
        "solve-steady-state-network",
        "read-epanet-input-file",
        "run-extended-period-simulation",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap();
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "{page}: each Rust block needs a test");
        let block = blocks[0].split_once("```").unwrap().0;
        let body = block.split_once("{\n").unwrap().1;
        let test = page.replace('-', "_");
        let signature = format!("fn {test}_block_1() -> Result<(), Error> {{\n");
        let tested = source.split_once(&signature).unwrap().1;
        let tested = tested.split_once("\n}\n").unwrap().0;
        assert_eq!(
            body.trim_end(),
            format!("{tested}\n}}").trim_end(),
            "{page}"
        );
    }
}

#[test]
fn given_readme_and_guides_when_following_links_then_local_targets_exist() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![root.join("README.md")];
    paths.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path()),
    );
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split_once(')').unwrap().0;
            let base = "https://github.com/ricemath/ricemath-fluid-network/blob/main/";
            let from_root = target.starts_with(base);
            let target = target.strip_prefix(base).unwrap_or(target);
            if target.starts_with('#')
                || target.starts_with("https://justanyone.com")
                || target.ends_with("ricemath-fluid-network/issues")
            {
                continue;
            }
            assert!(
                !target.contains("://"),
                "external link in {}",
                path.display()
            );
            let file = target.split('#').next().unwrap();
            let dir = if from_root {
                root
            } else {
                path.parent().unwrap()
            };
            let resolved = dir.join(file);
            assert!(resolved.exists(), "{}: {target}", path.display());
            assert!(resolved.canonicalize().unwrap().starts_with(root));
        }
    }
}

#[test]
fn given_task_groups_when_reading_guide_index_then_every_page_is_discoverable() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name != "index.md" {
            assert!(index.contains(&format!("]({name})")), "{name}");
        }
    }
    for function in [
        "emitter_flow",
        "pressure_demand",
        "tank_area",
        "tank_volume",
        "tank_step",
        "pattern_factor",
        "pipe_loss",
        "gga_solve",
        "eps_run",
        "inp_counts",
        "inp_read",
        "flow_unit_factor",
    ] {
        assert!(index.contains(function), "missing task group: {function}");
    }
}

#[test]
fn emitter_flow_and_pressure_demand_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{emitter_flow, pressure_demand};
    // Synthetic inputs: coefficient in (m^3/s)/m^exponent; pressure heads in m.
    let [flow, slope] = emitter_flow(0.001_f64, 0.5, 25.0)?;
    let [demand, _] = pressure_demand(0.01_f64, 0.0, 25.0, 25.0, 0.5)?;
    assert!(flow > 0.0 && slope > 0.0);
    assert_eq!(demand.to_bits(), 0.01_f64.to_bits());
    assert_eq!(emitter_flow(0.001_f64, 0.5, -1.0)?, [0.0; 2]);
    Ok(())
}

#[test]
fn tank_levels_and_demand_patterns_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{Tank, pattern_factor, tank_area, tank_step, tank_volume};
    // Synthetic dimensions in m, inflow in m^3/s and time in s.
    let tank = Tank {
        elevation: 30.0_f64,
        init_level: 2.0,
        min_level: 0.5,
        max_level: 5.0,
        diameter: 10.0,
    };
    let area = tank_area(&tank)?;
    let volume = tank_volume(&tank, tank.init_level)?;
    let level = tank_step(&tank, tank.init_level, 0.01, 60.0)?;
    assert!(area > 0.0 && volume > 0.0 && level > tank.init_level);
    assert_eq!(
        pattern_factor(&[1.0_f64, 2.0], 60.0, 120.0)?.to_bits(),
        1.0_f64.to_bits()
    );
    Ok(())
}

#[test]
fn select_pipe_head_loss_law_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{Law, Pipe, hazen_williams_loss, pipe_loss};
    // Synthetic pipe: length/diameter in m; C and fitting K dimensionless.
    let pipe = Pipe {
        start: 0,
        end: 1,
        length: 100.0_f64,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 2.0,
        open: true,
    };
    let [total, slope] = pipe_loss(Law::HazenWilliams, &pipe, 0.1)?;
    let [major, _] = hazen_williams_loss(0.1, pipe.length, pipe.diameter, pipe.roughness)?;
    assert!(total > major && slope > 0.0);
    Ok(())
}

#[test]
fn solve_steady_state_network_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{
        FixedHead, Junction, Law, Network, Options, Pipe, gga_solve, pipe_loss, work_len,
    };
    // Synthetic SI model: junction 0, reservoir 1, positive flow toward junction.
    let junctions = [Junction {
        elevation: 0.0_f64,
        demand: 0.01,
    }];
    let fixed = [FixedHead { head: 50.0 }];
    let pipes = [Pipe {
        start: 1,
        end: 0,
        length: 100.0,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 0.0,
        open: true,
    }];
    let net = Network {
        junctions: &junctions,
        fixed: &fixed,
        pipes: &pipes,
    };
    let mut work = vec![0.0; work_len(junctions.len(), pipes.len())];
    let (mut heads, mut flows) = ([0.0; 1], [0.0; 1]);
    gga_solve(
        &net,
        |k, q| pipe_loss(Law::HazenWilliams, &pipes[k], q),
        &Options::standard(),
        &mut work,
        &mut heads,
        &mut flows,
    )?;
    assert!((flows[0] - junctions[0].demand).abs() < 1e-12);
    assert!(heads[0] < fixed[0].head);
    Ok(())
}

#[test]
fn read_epanet_input_file_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{
        FixedHead, InpTables, Junction, Pipe, Tank, flow_unit_factor, inp_counts, inp_read,
    };
    // Use a generated repository input; replace text with your own file contents.
    let text = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/net_1.inp"
    ));
    let counts = inp_counts(text)?;
    let mut junctions = vec![
        Junction {
            elevation: 0.0_f64,
            demand: 0.0
        };
        counts.junctions
    ];
    let mut reservoirs = vec![FixedHead { head: 0.0 }; counts.reservoirs];
    let mut tanks = vec![
        Tank {
            elevation: 0.0,
            init_level: 0.0,
            min_level: 0.0,
            max_level: 0.0,
            diameter: 1.0
        };
        counts.tanks
    ];
    let mut pipes = vec![
        Pipe {
            start: 0,
            end: 1,
            length: 1.0,
            diameter: 1.0,
            roughness: 1.0,
            minor_loss: 0.0,
            open: true
        };
        counts.pipes
    ];
    let mut tables = InpTables {
        junction_ids: &mut vec![""; counts.junctions],
        junctions: &mut junctions,
        reservoir_ids: &mut vec![""; counts.reservoirs],
        reservoirs: &mut reservoirs,
        tank_ids: &mut vec![""; counts.tanks],
        tanks: &mut tanks,
        pipe_ids: &mut vec![""; counts.pipes],
        pipes: &mut pipes,
    };
    let options = inp_read(text, &mut tables)?;
    let factor = flow_unit_factor::<f64>(options.units);
    assert!(factor > 0.0);
    assert_eq!(tables.pipes.len(), counts.pipes);
    Ok(())
}

#[test]
fn run_extended_period_simulation_block_1() -> Result<(), Error> {
    use ricemath_fluid_network::{
        EpsBuffers, EpsModel, EpsResults, FixedHead, Junction, Law, Options, Pipe, Tank, eps_run,
        work_len,
    };
    // Synthetic SI model: junction 0 and supplying tank 1; two hydraulic steps.
    let junctions = [Junction {
        elevation: 0.0_f64,
        demand: 0.01,
    }];
    let tanks = [Tank {
        elevation: 30.0,
        init_level: 2.0,
        min_level: 0.5,
        max_level: 5.0,
        diameter: 10.0,
    }];
    let pipes = [Pipe {
        start: 1,
        end: 0,
        length: 100.0,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 0.0,
        open: true,
    }];
    let model = EpsModel {
        junctions: &junctions,
        reservoirs: &[],
        tanks: &tanks,
        pipes: &pipes,
        law: Law::HazenWilliams,
        pattern: &[1.0, 2.0],
        pattern_step: 60.0,
        hydraulic_step: 60.0,
        steps: 2,
    };
    let mut work = vec![0.0; work_len(junctions.len(), pipes.len())];
    let mut scratch_junctions = junctions;
    let mut fixed = [FixedHead { head: 0.0 }; 1];
    let (mut heads, mut flows, mut levels) = ([0.0; 2], [0.0; 2], [0.0; 3]);
    eps_run(
        &model,
        &Options::standard(),
        EpsBuffers {
            work: &mut work,
            junctions: &mut scratch_junctions,
            fixed: &mut fixed,
        },
        EpsResults {
            heads: &mut heads,
            flows: &mut flows,
            levels: &mut levels,
        },
    )?;
    assert!(flows[1] > flows[0]);
    assert!(levels[2] < levels[1] && levels[1] < levels[0]);
    Ok(())
}
