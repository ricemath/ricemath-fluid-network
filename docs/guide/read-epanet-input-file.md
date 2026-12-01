# Read EPANET input records and convert flow units

Read the supported EPANET .inp sections into caller slices, keeping file units, and obtain a flow
conversion factor to m^3/s with flow_unit_factor.

## Count records, allocate tables and read values

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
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
```

## Supply text and tables in file units

| Input | Unit | Valid range |
|---|---|---|
| text | UTF-8 text | Supported subset; finite numbers representable in selected type |
| InpTables record and ID slices | File units; borrowed text IDs | Exactly the corresponding inp_counts lengths |
| FlowUnits | Enum | CFS, GPM, MGD, IMGD, AFD, LPS, LPM, MLD, CMH, CMD |

## Handle input and result errors

`Parse { line, reason }` reports malformed records, numbers, options or unknown nodes.
`InvalidInput` names tables for wrong slice lengths. Counting alone does not validate all fields.
The example propagates errors with `?`.

## Interpret measured accuracy

| Function | f64 | f32 |
|---|---:|---:|
| inp_counts | 0.000e0 | 0.000e0 |
| inp_read | 0.000e0 | 0.000e0 |
| flow_unit_factor | 7.133e-1 | 0.000e0 |

[Report](../validation-report.json) route O worst values measure error / (eps * scale + tiny), using
machine epsilon, fixture scale and smallest normal positive value. These are fixture measurements,
not relative errors or bounds for arbitrary inputs. See [validation
routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Supported sections are JUNCTIONS, RESERVOIRS, TANKS, PIPES and UNITS/HEADLOSS in OPTIONS; TITLE is
accepted. Other sections are skipped. Patterns, volume curves and extra fields are not applied.
Defaults are GPM and H-W. Convert dimensions and law-specific roughness separately before solving.
This is a subset reader, not a full simulator. No independent package comparison is recorded for
parsing. See [the spec](../../spec/inp.yaml) and [API documentation](../../src/inp.rs).

## Related

See [steady-state solving](solve-steady-state-network.md), or choose another task in the [guide
index](index.md).
