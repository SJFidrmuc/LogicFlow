//! Šířka vývodů a sítí (etapa E3, 1. PR verze 0.5): šířka sítě se odvozuje z vývodů, nesouhlas se
//! hlásí a taková síť je v simulaci samé X. Dokud nejsou sběrnicové součástky, mají všechny
//! vývody šířku 1; širší vývody se tu zkoušejí vlastním určením šířek.
//!
//! [en] Pin and net widths (stage E3, 1st PR of version 0.5): the net width is derived from the
//! pins, a disagreement is reported and such a net is all X in the simulation. Until the bus
//! components exist every pin has width 1; wider pins are tried here with a custom width rule.

use logicflow_core::library::Library;
use logicflow_core::{
    Circuit, Component, ComponentKind, GateKind, LogicValue, Netlist, Point, ProjectFile, Signal,
    Simulator, WireId,
};

/// Vstupy a výstupy všech součástek v nezměněném obvodu mají šířku 1.
///
/// [en] Inputs and outputs of every component in an unchanged circuit have width 1.
const OBVODY: [&str; 3] = [
    include_str!("../../../docs/napoveda/obvody/klopne-obvody.logicflow"),
    include_str!("../../../docs/napoveda/obvody/prvni-obvod.logicflow"),
    include_str!("../../../docs/napoveda/obvody/vodice.logicflow"),
];

/// Přepínač má výstup o šířce 4, ostatní vývody zůstávají 1.
///
/// [en] The switch has a 4-bit output, other pins stay 1.
fn prepinac_4(c: &Component) -> (Vec<u8>, Vec<u8>) {
    let (ins, outs) = c.kind.pin_widths();
    match c.kind {
        ComponentKind::Switch { .. } => (ins, vec![4; outs.len()]),
        _ => (ins, outs),
    }
}

/// Přepínač má výstup 4 bity a LED vstup 4 bity.
///
/// [en] The switch has a 4-bit output and the LED a 4-bit input.
fn prepinac_a_led_4(c: &Component) -> (Vec<u8>, Vec<u8>) {
    let (ins, outs) = prepinac_4(c);
    match c.kind {
        ComponentKind::Led { .. } => (vec![4; ins.len()], outs),
        _ => (ins, outs),
    }
}

/// Přepínač → vodič → LED; vrací obvod a vodič.
///
/// [en] Switch → wire → LED; returns the circuit and the wire.
fn prepinac_a_led() -> (Circuit, WireId, logicflow_core::CompId) {
    let mut c = Circuit::default();
    let sw = c.add_component(ComponentKind::Switch { on: false }, Point { x: 0, y: 0 });
    let led = c.add_component(ComponentKind::LED, Point { x: 10, y: 0 });
    let from = c.components[0].output_pin().expect("přepínač má výstup");
    let to = c.components[1].input_pins()[0];
    let w = c.add_wire(from, to).expect("vodič se přidá");
    let _ = sw;
    (c, w, led)
}

#[test]
fn bezne_obvody_maji_vsude_sirku_1() {
    for text in OBVODY {
        let (circuit, _) = ProjectFile::from_json(text).expect("obvod se načte");
        let nl = Netlist::build(&circuit);
        assert!(nl.net_width.iter().all(|&w| w == 1));
        assert!(nl.width_conflicts.is_empty());
        let sim = Simulator::new(&circuit, None);
        assert!(!sim.has_width_conflict());
        for w in &circuit.wires {
            assert_eq!(sim.wire_width(w.id), 1);
            assert!(!sim.wire_width_conflict(w.id));
        }
    }
    let lib = Library::from_json(include_str!(
        "../../../docs/knihovny/cislicova-technika.lflib"
    ))
    .expect("knihovna se načte");
    let defs = lib.defs();
    for item in &lib.items {
        let sim = Simulator::with_subcircuits(&item.circuit, &defs, None);
        assert!(!sim.has_width_conflict(), "{}", item.uid);
    }
}

#[test]
fn sirka_site_se_odvodi_z_vyvodu() {
    let (c, w, led) = prepinac_a_led();
    let nl = Netlist::build_with(&c, prepinac_a_led_4);
    let net = nl.wire_net[&w];
    assert_eq!(nl.net_width[net], 4);
    assert!(nl.width_conflicts.is_empty());

    let mut sim = Simulator::with_pin_widths(&c, &[], None, prepinac_a_led_4);
    assert_eq!(sim.wire_width(w), 4);
    assert!(!sim.wire_width_conflict(w));
    sim.run(100);
    assert_eq!(sim.wire_signal(w), Signal::all(4, LogicValue::Zero));
    // Zdroj o šířce 1 se do širšího výstupu rozšíří na všechny bity.
    // [en] A one-bit source is broadcast to all bits of a wider output.
    let sw = c.components[0].id;
    sim.set_source(sw, LogicValue::One);
    sim.run(100);
    assert_eq!(sim.wire_signal(w), Signal::all(4, LogicValue::One));
    // Skalární rozhraní čte širší síť jako X.
    // [en] The scalar interface reads a wider net as X.
    assert_eq!(sim.wire_value(w), LogicValue::X);
    let _ = led;
}

#[test]
fn nesouhlas_sirek_je_chyba_a_sit_je_x() {
    let (c, w, _) = prepinac_a_led();
    let nl = Netlist::build_with(&c, prepinac_4);
    let net = nl.wire_net[&w];
    assert_eq!(nl.width_conflicts, vec![net]);
    assert_eq!(nl.net_width[net], 4, "platí větší šířka");

    let mut sim = Simulator::with_pin_widths(&c, &[], None, prepinac_4);
    assert!(sim.has_width_conflict());
    assert!(sim.wire_width_conflict(w));
    sim.set_source(c.components[0].id, LogicValue::One);
    sim.run(100);
    assert_eq!(sim.wire_signal(w), Signal::all(4, LogicValue::X));
}

#[test]
fn obvod_bez_nesouhlasu_pocita_jako_driv() {
    // Hradlo NOT s přepínačem a LED: zapojení bez nesouhlasu dává správné hodnoty.
    // [en] A NOT gate with a switch and an LED: a wiring without a disagreement gives correct values.
    let mut c = Circuit::default();
    c.add_component(ComponentKind::Switch { on: true }, Point { x: 0, y: 0 });
    c.add_component(ComponentKind::gate(GateKind::Not), Point { x: 8, y: 0 });
    let led = c.add_component(ComponentKind::LED, Point { x: 16, y: 0 });
    let w1 = c
        .add_wire(
            c.components[0].output_pins()[0],
            c.components[1].input_pins()[0],
        )
        .expect("vodič");
    let w2 = c
        .add_wire(
            c.components[1].output_pins()[0],
            c.components[2].input_pins()[0],
        )
        .expect("vodič");
    let mut sim = Simulator::new(&c, None);
    sim.run(100);
    assert!(!sim.has_width_conflict());
    assert_eq!(sim.wire_value(w1), LogicValue::One);
    assert_eq!(sim.wire_value(w2), LogicValue::Zero);
    let _ = led;
}
