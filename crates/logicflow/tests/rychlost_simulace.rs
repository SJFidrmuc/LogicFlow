//! Měření rychlosti simulace (etapa E2 verze 0.5) – informativní, ve výchozím běhu testů se
//! nespouští. Spuštění: `cargo test --release -p logicflow --test rychlost_simulace -- --ignored
//! --nocapture`. Vypíše medián z několika běhů v nanosekundách na jednu provedenou událost.
//! Slouží k porovnání před/po změně vnitřní reprezentace hodnot (práh: víc než 15 % pomalejší
//! = optimalizovat). Obvody: všechny položky knihoven, deterministické změny zdrojů.
//!
//! [en] Simulation speed measurement (stage E2 of version 0.5) – informative, not run in the
//! default test run. Run: `cargo test --release -p logicflow --test rychlost_simulace --
//! --ignored --nocapture`. Prints the median of several runs in nanoseconds per executed event.
//! Used to compare before/after the change of the internal value representation (threshold:
//! more than 15 % slower = optimise). Circuits: all library items, deterministic source changes.

use logicflow_core::library::Library;
use logicflow_core::{Circuit, ComponentKind, LogicValue, Simulator, SubcircuitDef};
use web_time::Instant;

const KNIHOVNY: [&str; 3] = [
    include_str!("../../../docs/knihovny/cislicova-technika.lflib"),
    include_str!("../../../docs/knihovny/funkcni-bloky.lflib"),
    include_str!("../../../docs/knihovny/vzor.lflib"),
];

/// Jedno měření: vrátí (počet událostí, nanosekundy).
///
/// [en] One measurement: returns (number of events, nanoseconds).
fn beh(obvody: &[(Circuit, Vec<SubcircuitDef>)]) -> (u64, u128) {
    let mut udalosti = 0u64;
    let start = Instant::now();
    for (c, defs) in obvody {
        let mut sim = Simulator::with_subcircuits(c, defs, None);
        let zdroje: Vec<_> = c
            .components
            .iter()
            .filter(|k| {
                matches!(
                    k.kind,
                    ComponentKind::Switch { .. }
                        | ComponentKind::Button
                        | ComponentKind::Clock { .. }
                )
            })
            .map(|k| k.id)
            .collect();
        let mut g = 0x5eed_u64;
        for _ in 0..300 {
            for id in &zdroje {
                g = g
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                if (g >> 33) & 1 == 1 {
                    sim.set_source(*id, LogicValue::from_bool((g >> 40) & 1 == 1));
                }
            }
            for _ in 0..64 {
                let n = sim.step();
                if n == 0 {
                    break;
                }
                udalosti += n as u64;
            }
        }
    }
    (udalosti, start.elapsed().as_nanos())
}

#[test]
#[ignore = "měření rychlosti / speed measurement"]
fn rychlost_simulace() {
    let mut obvody = Vec::new();
    for text in KNIHOVNY {
        let lib = Library::from_json(text).expect("knihovna se načte");
        let defs = lib.defs();
        for item in &lib.items {
            obvody.push((item.circuit.clone(), defs.clone()));
        }
    }
    // Zahřátí. / [en] Warm-up.
    beh(&obvody);
    let mut vzorky: Vec<f64> = (0..9)
        .map(|_| {
            let (n, ns) = beh(&obvody);
            ns as f64 / n as f64
        })
        .collect();
    vzorky.sort_by(|a, b| a.total_cmp(b));
    let (n, _) = beh(&obvody);
    println!(
        "RYCHLOST: medián {:.1} ns/událost (min {:.1}, max {:.1}), {} událostí na běh",
        vzorky[4], vzorky[0], vzorky[8], n
    );
}
