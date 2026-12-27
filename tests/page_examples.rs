//! The examples of `docs/matlab.md` and `docs/excel.md` are replayed through the Rust core.
//! The MATLAB and Excel bindings call the same core in `f64`; the two pages show its values.
//! Set `RICEMATH_PAGE_PRINT=1` and run with `--nocapture` to print the example lines of the pages.

use ricemath_fluid_network::model::{self, Tank};
use ricemath_fluid_network::{darcy, demand, headloss, manning, minor, pump, tank};

/// One example: function name, MATLAB arguments and Excel arguments.
const SPECS: &[(&str, &str, &str)] = &[
    ("emitter_flow", "0.5, 0.5, 20", "0.5,0.5,20"),
    (
        "pressure_demand",
        "0.02, 0, 20, 15, 0.5",
        "0.02,0,20,15,0.5",
    ),
    ("reynolds", "0.1, 0.2, 0.000001", "0.1,0.2,0.000001"),
    ("darcy_friction_factor", "100000, 0.001", "100000,0.001"),
    (
        "darcy_weisbach_loss",
        "0.05, 100, 0.2, 0.0001, 0.000001",
        "0.05,100,0.2,0.0001,0.000001",
    ),
    ("colebrook_friction_factor", "100000, 0.001", "100000,0.001"),
    ("churchill_friction_factor", "100000, 0.001", "100000,0.001"),
    ("haaland_friction_factor", "100000, 0.001", "100000,0.001"),
    ("hazen_williams_resistance", "100, 0.2, 130", "100,0.2,130"),
    (
        "hazen_williams_loss",
        "0.1, 100, 0.2, 130",
        "0.1,100,0.2,130",
    ),
    ("work_len", "10, 12", "10,12"),
    (
        "manning_loss",
        "0.05, 100, 0.2, 0.013",
        "0.05,100,0.2,0.013",
    ),
    ("minor_loss", "0.05, 0.2, 2", "0.05,0.2,2"),
    ("pump_curve_one_point", "0.05, 50", "0.05,50"),
    (
        "pump_curve_three_points",
        "[0, 60; 0.05, 50; 0.1, 30]",
        "{0,60;0.05,50;0.1,30}",
    ),
    ("pump_gain", "[60, 1000, 2], 1, 0.05", "{60,1000,2},1,0.05"),
    (
        "pump_flow_at_head",
        "[60, 1000, 2], 1, 55",
        "{60,1000,2},1,55",
    ),
    ("tank_area", "TANK", "{0,1,0,5,2}"),
    ("tank_volume", "TANK, 2", "{0,1,0,5,2},2"),
    ("tank_step", "TANK, 1, 0.01, 60", "{0,1,0,5,2},1,0.01,60"),
    ("tank_fill_time", "TANK, 1, 0.01", "{0,1,0,5,2},1,0.01"),
    (
        "pattern_factor",
        "[1, 2, 0.5], 3600, 3600",
        "{1,2,0.5},3600,3600",
    ),
];

/// The MATLAB text of the tank struct.
const TANK: &str =
    "struct('elevation', 0, 'init_level', 1, 'min_level', 0, 'max_level', 5, 'diameter', 2)";

/// Give the numbers of an argument text, in order. Names are skipped.
fn numbers(text: &str) -> Vec<f64> {
    let mut found = Vec::new();
    let mut word = String::new();
    let mut in_name = false;
    for ch in text.chars().chain(core::iter::once(' ')) {
        let part = ch.is_ascii_digit() || ch == '.' || (!word.is_empty() && "eE+-".contains(ch));
        if !in_name && (part || (word.is_empty() && ch == '-')) {
            word.push(ch);
        } else {
            if !word.is_empty() {
                found.push(word.parse::<f64>().unwrap_or(f64::NAN));
                word.clear();
            }
            in_name = ch.is_ascii_alphabetic() || (in_name && (ch == '_' || ch.is_ascii_digit()));
        }
    }
    found
}

/// Call the core with the numbers of an example.
fn compute(name: &str, a: &[f64]) -> Vec<f64> {
    let t = Tank {
        elevation: a.first().copied().unwrap_or(0.0),
        init_level: a.get(1).copied().unwrap_or(0.0),
        min_level: a.get(2).copied().unwrap_or(0.0),
        max_level: a.get(3).copied().unwrap_or(0.0),
        diameter: a.get(4).copied().unwrap_or(0.0),
    };
    let rest = a.get(5..).unwrap_or(&[]);
    let r = |i: usize| rest.get(i).copied().unwrap_or(f64::NAN);
    let x = |i: usize| a.get(i).copied().unwrap_or(f64::NAN);
    let curve = [x(0), x(1), x(2)];
    let result: Result<Vec<f64>, ricemath_fluid_network::Error> = match name {
        "emitter_flow" => demand::emitter_flow(x(0), x(1), x(2)).map(|v| v.to_vec()),
        "pressure_demand" => {
            demand::pressure_demand(x(0), x(1), x(2), x(3), x(4)).map(|v| v.to_vec())
        }
        "reynolds" => darcy::reynolds(x(0), x(1), x(2)).map(|v| vec![v]),
        "darcy_friction_factor" => darcy::darcy_friction_factor(x(0), x(1)).map(|v| vec![v]),
        "darcy_weisbach_loss" => {
            darcy::darcy_weisbach_loss(x(0), x(1), x(2), x(3), x(4)).map(|v| v.to_vec())
        }
        "colebrook_friction_factor" => {
            darcy::colebrook_friction_factor(x(0), x(1)).map(|v| v.to_vec())
        }
        "churchill_friction_factor" => {
            darcy::churchill_friction_factor(x(0), x(1)).map(|v| vec![v])
        }
        "haaland_friction_factor" => darcy::haaland_friction_factor(x(0), x(1)).map(|v| vec![v]),
        "hazen_williams_resistance" => {
            headloss::hazen_williams_resistance(x(0), x(1), x(2)).map(|v| vec![v])
        }
        "hazen_williams_loss" => {
            headloss::hazen_williams_loss(x(0), x(1), x(2), x(3)).map(|v| v.to_vec())
        }
        "manning_loss" => manning::manning_loss(x(0), x(1), x(2), x(3)).map(|v| v.to_vec()),
        "minor_loss" => minor::minor_loss(x(0), x(1), x(2)).map(|v| v.to_vec()),
        "pump_curve_one_point" => pump::pump_curve_one_point(x(0), x(1)).map(|v| v.to_vec()),
        "pump_curve_three_points" => {
            pump::pump_curve_three_points([[x(0), x(1)], [x(2), x(3)], [x(4), x(5)]])
                .map(|v| v.to_vec())
        }
        "pump_gain" => pump::pump_gain(curve, x(3), x(4)).map(|v| v.to_vec()),
        "pump_flow_at_head" => pump::pump_flow_at_head(curve, x(3), x(4)).map(|v| v.to_vec()),
        "tank_area" => tank::tank_area(&t).map(|v| vec![v]),
        "tank_volume" => tank::tank_volume(&t, r(0)).map(|v| vec![v]),
        "tank_step" => tank::tank_step(&t, r(0), r(1), r(2)).map(|v| vec![v]),
        "tank_fill_time" => tank::tank_fill_time(&t, r(0), r(1)).map(|v| vec![v]),
        "pattern_factor" => {
            let n = a.len().saturating_sub(2);
            tank::pattern_factor(&a[..n], x(n), x(n + 1)).map(|v| vec![v])
        }
        "work_len" => {
            let count = |v: f64| format!("{v}").parse::<usize>().unwrap_or(0);
            Ok(vec![
                model::work_len(count(x(0)), count(x(1)))
                    .to_string()
                    .parse()
                    .unwrap_or(f64::NAN),
            ])
        }
        _ => Ok(Vec::new()),
    };
    assert!(result.is_ok(), "example of {name} fails");
    result.unwrap_or_default()
}

/// The decimal exponent of a number after rounding to 12 digits.
fn exponent(v: f64) -> i32 {
    let text = format!("{v:.11e}");
    text.rsplit('e')
        .next()
        .and_then(|e| e.parse().ok())
        .unwrap_or(0)
}

/// Format as the C format `%.12g` does, for exponents -4 to 11.
fn fmt_g(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let e = exponent(v);
    if !(-4..12).contains(&e) {
        let mantissa = format!("{:.11}", v / 10f64.powi(e));
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        let sign = if e < 0 { '-' } else { '+' };
        return format!("{mantissa}e{sign}{:02}", e.abs());
    }
    let digits = usize::try_from(11 - e).unwrap_or(0);
    let text = format!("{v:.digits$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

/// Format as `toPrecision(12)` of JavaScript does, for exponents -6 to 11.
fn fmt_p(v: f64) -> String {
    if v == 0.0 {
        return "0.00000000000".to_string();
    }
    let e = exponent(v);
    if !(-6..12).contains(&e) {
        let sign = if e < 0 { '-' } else { '+' };
        return format!("{:.11}e{sign}{}", v / 10f64.powi(e), e.abs());
    }
    let digits = usize::try_from(11 - e).unwrap_or(0);
    format!("{v:.digits$}")
}

/// The MATLAB output of an example: one value on each line.
fn matlab_output(name: &str, args: &str) -> String {
    let nums = numbers(&args.replace(TANK, TANK_NUMBERS));
    compute(name, &nums)
        .iter()
        .map(|v| fmt_g(*v))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The numbers of the tank struct, as text.
const TANK_NUMBERS: &str = "0, 1, 0, 5, 2";

/// The Excel output of an example: values in the spill columns are joined with `|`.
fn excel_output(name: &str, args: &str) -> String {
    compute(name, &numbers(args))
        .iter()
        .map(|v| fmt_p(*v))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The text of the MATLAB example of a function.
fn matlab_block(name: &str, args: &str) -> String {
    let args = args.replace("TANK", TANK);
    format!(
        "```matlab\nresult = ricemath.fluidnetwork.{name}({args});\nfprintf('%.12g\\n', result);\n```\n\n```text\n{}\n```\n",
        matlab_output(name, &args)
    )
}

/// The text of the Excel example of a function.
fn excel_line(name: &str, args: &str) -> String {
    format!(
        "=FLUIDNETWORK.{}({args}) => {}",
        name.to_uppercase(),
        excel_output(name, args)
    )
}

#[test]
fn print_example_lines() {
    let mut text = String::new();
    for (name, margs, eargs) in SPECS {
        let block = matlab_block(name, margs).replace('\n', "\u{1f}");
        text.push_str(&block_line(name, &block, eargs));
    }
    assert!(std::fs::write("target/page_examples.tsv", text).is_ok());
}

#[test]
fn matlab_page_examples_equal_the_core() {
    let page = std::fs::read_to_string("docs/matlab.md").unwrap_or_default();
    for (name, margs, _) in SPECS {
        let block = matlab_block(name, margs);
        assert!(
            page.contains(&block),
            "docs/matlab.md: the example of {name} differs"
        );
    }
}

#[test]
fn excel_page_examples_equal_the_core() {
    let page = std::fs::read_to_string("docs/excel.md").unwrap_or_default();
    for (name, _, eargs) in SPECS {
        let line = excel_line(name, eargs);
        assert!(
            page.contains(&line),
            "docs/excel.md: the example of {name} differs"
        );
    }
}

fn block_line(name: &str, block: &str, eargs: &str) -> String {
    format!("{name}\t{block}\t{}\n", excel_line(name, eargs))
}

mod language_page_wording {
    //! Language guides put build details in their final technical section.

    const PAGES: [&str; 6] = ["ada", "c-api", "excel-xll", "excel", "matlab", "perl"];

    fn read_page(name: &str) -> String {
        std::fs::read_to_string(format!("docs/{name}.md")).expect("read language guide")
    }

    #[test]
    fn given_language_pages_when_read_then_user_text_has_no_build_work() {
        let banned = [
            "the gate",
            "gate.sh",
            "gate green",
            "owner step",
            "owner check",
            "the owner",
            "owner decision",
            "later task",
            "later row",
            "(d54)",
            "(d55)",
        ];
        for name in PAGES {
            let page = read_page(name);
            let mut fenced = false;
            for line in page
                .lines()
                .take_while(|line| *line != "## Technical notes")
            {
                if line.trim_start().starts_with("```") {
                    fenced = !fenced;
                } else if !fenced {
                    let lower = line.to_lowercase();
                    for word in banned {
                        let found = lower.match_indices(word).any(|(index, _)| {
                            lower.get(index + word.len()..).is_some_and(|rest| {
                                !rest.starts_with(|ch: char| ch.is_ascii_alphabetic())
                            })
                        });
                        assert!(!found, "{name}: {line}");
                    }
                }
            }
        }
    }

    #[test]
    fn given_language_pages_when_headings_are_read_then_work_headings_are_nested() {
        for name in PAGES {
            let page = read_page(name);
            for line in page.lines() {
                assert!(
                    ![
                        "## Status",
                        "## Lint and tests",
                        "## Lint",
                        "## Tests",
                        "## Test"
                    ]
                    .contains(&line),
                    "{name}: {line}"
                );
                if line.starts_with('#') {
                    assert!(
                        !line.to_lowercase().contains("(owner steps)"),
                        "{name}: {line}"
                    );
                }
            }
        }
    }

    #[test]
    fn given_language_pages_when_sections_end_then_notes_and_footer_are_last() -> Result<(), String>
    {
        for name in PAGES {
            let page = read_page(name);
            assert_eq!(
                page.lines().rfind(|line| line.starts_with("## ")),
                Some("## Technical notes"),
                "{name}"
            );
            let (body, footer) = page
                .rsplit_once("\n---\n")
                .ok_or_else(|| format!("{name}: missing footer"))?;
            assert!(body.contains("\n## Technical notes\n"), "{name}");
            let (_, after) = footer
                .split_once("at your option.")
                .ok_or_else(|| format!("{name}: missing licence"))?;
            let after = after.trim();
            assert!(
                after.is_empty() || after == "<!-- user-page -->",
                "{name}: {after}"
            );
        }
        Ok(())
    }
}
