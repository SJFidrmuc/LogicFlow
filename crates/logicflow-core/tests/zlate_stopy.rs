//! Zlaté stopy simulace – pojistka při změnách vnitřní reprezentace hodnot (etapa E2 verze 0.5).
//!
//! Test pro všechny obvody z knihoven (`docs/knihovny/*.lflib`), obvody nápovědy
//! (`docs/napoveda/obvody/*.logicflow`) a několik ručně sestavených zvláštních případů (zkrat
//! napájení, oscilátor, nepřipojené vstupy) přehraje pevnou posloupnost změn zdrojů (přepínače,
//! tlačítka, konstanty, hodiny) a po každém kroku simulace spočítá otisk: čas simulace, počet
//! provedených událostí, hodnoty všech vodičů podle čísla vodiče, příznak oscilace a zkratu
//! napájení. Otisky se porovnají s hodnotami zjištěnými na kódu před změnou reprezentace
//! (`main` `6be152a`). Zachytí se tak i to, co pravdivostní tabulky nevidí: časování, krátké
//! zákmity, počty událostí a rozpoznání oscilace.
//!
//! Nové otisky (po úmyslné změně chování) vypíše `cargo test -p logicflow-core --test
//! zlate_stopy -- --ignored --nocapture`.
//!
//! [en] Golden traces of the simulation – a safety net for changes to the internal value
//! representation (stage E2 of version 0.5).
//!
//! The test replays a fixed sequence of source changes (switches, buttons, constants, clocks) on
//! every circuit of the libraries (`docs/knihovny/*.lflib`), the help circuits
//! (`docs/napoveda/obvody/*.logicflow`) and a few hand-built special cases (power short,
//! oscillator, unconnected inputs), and after every simulation step computes a fingerprint:
//! simulation time, number of events executed, the values of all wires ordered by wire number,
//! the oscillation flag and the power-short flag. The fingerprints are compared with values
//! obtained on the code before the representation change (`main` `6be152a`). This also catches
//! what truth tables do not see: timing, short glitches, event counts and oscillation detection.
//!
//! New fingerprints (after an intentional behaviour change) are printed by `cargo test -p
//! logicflow-core --test zlate_stopy -- --ignored --nocapture`.

use logicflow_core::library::Library;
use logicflow_core::{
    Circuit, CompId, ComponentKind, GateKind, LogicValue, Point, ProjectFile, Simulator,
    SubcircuitDef,
};
use sestavovac::Sestavovac;

// Sestavovač schémat sdílený s ostatními testy; tady se použije jen část. / [en] The schematic
// builder shared with the other tests; only part of it is used here.
#[allow(dead_code)]
mod sestavovac;

/// Obvody nápovědy (název, text souboru).
///
/// [en] Help circuits (name, file text).
const NAPOVEDA: [(&str, &str); 6] = [
    (
        "klopne-obvody",
        include_str!("../../../docs/napoveda/obvody/klopne-obvody.logicflow"),
    ),
    (
        "led",
        include_str!("../../../docs/napoveda/obvody/led.logicflow"),
    ),
    (
        "napajeni",
        include_str!("../../../docs/napoveda/obvody/napajeni.logicflow"),
    ),
    (
        "prvni-obvod",
        include_str!("../../../docs/napoveda/obvody/prvni-obvod.logicflow"),
    ),
    (
        "vodice",
        include_str!("../../../docs/napoveda/obvody/vodice.logicflow"),
    ),
    (
        "znacky",
        include_str!("../../../docs/napoveda/obvody/znacky.logicflow"),
    ),
];

/// Knihovny (název, text souboru).
///
/// [en] Libraries (name, file text).
const KNIHOVNY: [(&str, &str); 3] = [
    (
        "cislicova-technika",
        include_str!("../../../docs/knihovny/cislicova-technika.lflib"),
    ),
    (
        "funkcni-bloky",
        include_str!("../../../docs/knihovny/funkcni-bloky.lflib"),
    ),
    ("vzor", include_str!("../../../docs/knihovny/vzor.lflib")),
];

/// Kolik kol změn zdrojů se přehraje.
///
/// [en] How many rounds of source changes are replayed.
const KOL: usize = 12;

/// Nejvíc kroků simulace na jedno kolo (omezení pro oscilující obvody).
///
/// [en] Maximum number of simulation steps per round (limit for oscillating circuits).
const KROKU_NA_KOLO: usize = 40;

/// Jednoduchý FNV-1a otisk (bez závislostí, výsledek nezávisí na verzi Rustu).
///
/// [en] Simple FNV-1a fingerprint (no dependencies, the result does not depend on the Rust version).
struct Otisk(u64);

impl Otisk {
    /// Počáteční hodnota.
    ///
    /// [en] Initial value.
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    /// Přidá bajt.
    ///
    /// [en] Adds a byte.
    fn bajt(&mut self, b: u8) {
        self.0 ^= u64::from(b);
        self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
    }

    /// Přidá 64bitové číslo.
    ///
    /// [en] Adds a 64-bit number.
    fn cislo(&mut self, n: u64) {
        for b in n.to_le_bytes() {
            self.bajt(b);
        }
    }
}

/// Pevné „náhodné“ posloupnosti (lineární kongruenční generátor, bez závislosti na `rand`).
///
/// [en] Fixed "random" sequences (linear congruential generator, no dependency on `rand`).
struct Generator(u64);

impl Generator {
    /// Další bit.
    ///
    /// [en] Next bit.
    fn bit(&mut self) -> bool {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) & 1 == 1
    }
}

/// Přehraje změny zdrojů na obvodu a vrátí otisk celého průběhu.
///
/// [en] Replays source changes on a circuit and returns the fingerprint of the whole course.
fn stopa(circuit: &Circuit, defs: &[SubcircuitDef]) -> u64 {
    let mut sim = Simulator::with_subcircuits(circuit, defs, None);
    let mut otisk = Otisk::new();
    let mut zdroje: Vec<CompId> = circuit
        .components
        .iter()
        .filter(|c| {
            matches!(
                c.kind,
                ComponentKind::Switch { .. }
                    | ComponentKind::Button
                    | ComponentKind::Clock { .. }
                    | ComponentKind::Constant { .. }
            )
        })
        .map(|c| c.id)
        .collect();
    zdroje.sort_by_key(|id| id.0);
    let mut wires: Vec<_> = circuit.wires.iter().map(|w| w.id).collect();
    wires.sort_by_key(|id| id.0);
    let mut gen_ = Generator(0x5eed_1234_abcd_0001);

    let zaznam = |sim: &Simulator, otisk: &mut Otisk, udalosti: usize| {
        otisk.cislo(sim.time());
        otisk.cislo(udalosti as u64);
        for w in &wires {
            otisk.bajt(sim.wire_value(*w).symbol() as u8);
        }
        otisk.bajt(u8::from(sim.is_oscillating()));
        otisk.bajt(u8::from(sim.has_power_short()));
    };

    // Počáteční ustálení.
    // [en] Initial settling.
    let mut udalosti = 0;
    for _ in 0..KROKU_NA_KOLO {
        let n = sim.step();
        if n == 0 {
            break;
        }
        udalosti += n;
        zaznam(&sim, &mut otisk, n);
    }
    zaznam(&sim, &mut otisk, udalosti);

    for kolo in 0..KOL {
        // Ve všech kolech se změní několik zdrojů; každé třetí kolo se použije `run` s malým
        // rozpočtem (oscilace), jinak krokování po jedné události.
        // [en] Several sources change in every round; every third round uses `run` with a small
        // budget (oscillation), otherwise stepping one event at a time.
        for (i, id) in zdroje.iter().enumerate() {
            if gen_.bit() || (kolo + i) % 3 == 0 {
                let v = LogicValue::from_bool(gen_.bit());
                sim.set_source(*id, v);
            }
        }
        if kolo % 3 == 2 {
            let ok = sim.run(KROKU_NA_KOLO);
            otisk.bajt(u8::from(ok));
            zaznam(&sim, &mut otisk, 0);
        } else {
            for _ in 0..KROKU_NA_KOLO {
                let n = sim.step();
                if n == 0 {
                    break;
                }
                zaznam(&sim, &mut otisk, n);
            }
            zaznam(&sim, &mut otisk, 0);
        }
    }
    otisk.0
}

/// Všechny obvody, na kterých se stopa zjišťuje: (název, obvod, podobvody).
///
/// [en] All circuits the trace is taken on: (name, circuit, subcircuits).
fn obvody() -> Vec<(String, Circuit, Vec<SubcircuitDef>)> {
    let mut v = Vec::new();
    for (nazev, text) in NAPOVEDA {
        let (circuit, defs) = ProjectFile::from_json(text).expect("obvod nápovědy se načte");
        v.push((format!("napoveda/{nazev}"), circuit, defs));
    }
    for (nazev, text) in KNIHOVNY {
        let lib = Library::from_json(text).expect("knihovna se načte");
        let defs = lib.defs();
        for item in &lib.items {
            v.push((
                format!("{nazev}/{}", item.uid),
                item.circuit.clone(),
                defs.clone(),
            ));
        }
    }
    v.extend(zvlastni());
    v
}

/// Ručně sestavené zvláštní případy: nepřipojené vstupy, zkrat napájení, oscilátory a západka.
///
/// [en] Hand-built special cases: unconnected inputs, power short, oscillators and a latch.
fn zvlastni() -> Vec<(String, Circuit, Vec<SubcircuitDef>)> {
    let mut out: Vec<(String, Circuit, Vec<SubcircuitDef>)> = Vec::new();

    // Hradla s nepřipojenými vstupy (X / Z) a zdroje bez zátěže.
    // [en] Gates with unconnected inputs (X / Z) and loadless sources.
    let mut c = Circuit::default();
    for (i, g) in [
        GateKind::And,
        GateKind::Or,
        GateKind::Nand,
        GateKind::Xor,
        GateKind::Not,
    ]
    .into_iter()
    .enumerate()
    {
        c.add_component(
            ComponentKind::gate(g),
            Point {
                x: 10 * i as i32,
                y: 0,
            },
        );
    }
    out.push(("zvlastni/nepripojene".to_string(), c, Vec::new()));

    // Zkrat napájení: VCC a GND spojené jedním vodičem.
    // [en] Power short: VCC and GND joined by one wire.
    let mut c = Circuit::default();
    let vcc = c.add_component(ComponentKind::Vcc, Point { x: 0, y: 0 });
    let gnd = c.add_component(ComponentKind::Gnd, Point { x: 0, y: 4 });
    let a = c
        .components
        .iter()
        .find(|k| k.id == vcc)
        .and_then(|k| k.output_pin())
        .expect("VCC má vývod");
    let b = c
        .components
        .iter()
        .find(|k| k.id == gnd)
        .and_then(|k| k.output_pin())
        .expect("GND má vývod");
    c.add_wire(a, b).expect("vodič se přidá");
    out.push(("zvlastni/zkrat-napajeni".to_string(), c, Vec::new()));

    // Oscilátor: hradlo NOT zapojené samo na sebe (kmitá s každým taktem).
    // [en] Oscillator: a NOT gate wired to itself (toggles every tick).
    let mut s = Sestavovac::new();
    let p = s.hradlo_bez(1, GateKind::Not, 1);
    let y = s.vystupy(p)[0];
    s.spoj(p, 0, y);
    s.vystup("Y", y);
    out.push(("zvlastni/oscilator-1".to_string(), s.sestav(), Vec::new()));

    // Kruhový oscilátor ze tří hradel NOT.
    // [en] Ring oscillator of three NOT gates.
    let mut s = Sestavovac::new();
    let p1 = s.hradlo_bez(1, GateKind::Not, 1);
    let p2 = s.hradlo_bez(2, GateKind::Not, 1);
    let p3 = s.hradlo_bez(3, GateKind::Not, 1);
    let (y1, y2, y3) = (s.vystupy(p1)[0], s.vystupy(p2)[0], s.vystupy(p3)[0]);
    s.spoj(p2, 0, y1);
    s.spoj(p3, 0, y2);
    s.spoj(p1, 0, y3);
    s.vystup("Y", y3);
    out.push(("zvlastni/oscilator-3".to_string(), s.sestav(), Vec::new()));

    // Oscilátor řízený vstupem (NAND se zpětnou vazbou): kmitá jen při E = 1.
    // [en] Input-controlled oscillator (NAND with feedback): oscillates only when E = 1.
    let mut s = Sestavovac::new();
    let e = s.vstup("E");
    let p = s.hradlo_bez(1, GateKind::Nand, 2);
    let y = s.vystupy(p)[0];
    s.spoj(p, 0, e);
    s.spoj(p, 1, y);
    s.vystup("Y", y);
    out.push((
        "zvlastni/oscilator-rizeny".to_string(),
        s.sestav(),
        Vec::new(),
    ));

    // Západka SR ze dvou hradel NOR (souběžné uvolnění vstupů = závod).
    // [en] SR latch of two NOR gates (simultaneous release of the inputs = a race).
    let mut s = Sestavovac::new();
    let (set, reset) = (s.vstup("S"), s.vstup("R"));
    let q = s.hradlo_bez(1, GateKind::Nor, 2);
    let nq = s.hradlo_bez(1, GateKind::Nor, 2);
    let (yq, ynq) = (s.vystupy(q)[0], s.vystupy(nq)[0]);
    s.spoj(q, 0, reset);
    s.spoj(q, 1, ynq);
    s.spoj(nq, 0, set);
    s.spoj(nq, 1, yq);
    s.vystup("Q", yq);
    s.vystup("NQ", ynq);
    out.push(("zvlastni/zapadka-sr".to_string(), s.sestav(), Vec::new()));
    out
}

/// Otisky zjištěné na kódu před změnou reprezentace (`main` `6be152a`).
///
/// [en] Fingerprints obtained on the code before the representation change (`main` `6be152a`).
const OCEKAVANE: &[(&str, u64)] = &[
    ("napoveda/klopne-obvody", 0x84045cc41d86e7ad),
    ("napoveda/led", 0xd8e113a5c664f85d),
    ("napoveda/napajeni", 0xbc28dc7e233449db),
    ("napoveda/prvni-obvod", 0x05fd1400c1fb7064),
    ("napoveda/vodice", 0x1a84eb7948f4ab2e),
    ("napoveda/znacky", 0xf0f3995466fc1151),
    (
        "cislicova-technika/54faa239-6297-4d53-a08d-f4304e74bd16",
        0x31a55760841a63a8,
    ),
    (
        "cislicova-technika/1fa1d145-dd94-4edf-8414-e5d2104403ff",
        0xa448f264d3933243,
    ),
    (
        "cislicova-technika/368aab1e-bcc6-4e3f-a363-96d26003b3a1",
        0x28fd255a5cdd25fd,
    ),
    (
        "cislicova-technika/cd439513-b7dc-442a-8970-0775fa4dc44f",
        0xd6c8563c51a2d63b,
    ),
    (
        "cislicova-technika/99d4da6d-d6b0-45bc-b9e0-72e0749fd75b",
        0x31a55760841a63a8,
    ),
    (
        "cislicova-technika/e96fe3fd-2a2c-46a8-813e-2a00675ef62a",
        0xc59efb0ee57581cb,
    ),
    (
        "cislicova-technika/38d166ab-b260-48a5-b108-8856e34d6e88",
        0xcc788b2ee608b58f,
    ),
    (
        "cislicova-technika/c32bd571-71c9-4411-94e7-746106d815ce",
        0xc2ea59312e3a22b6,
    ),
    (
        "cislicova-technika/5c1e521f-d9a9-4ca2-a8e4-4e4395e92056",
        0x689ba5e2fa352457,
    ),
    (
        "cislicova-technika/d512488f-d0bf-4586-b250-87e38d2bc980",
        0x15d4745946412f9b,
    ),
    (
        "cislicova-technika/725e47f5-1e0f-4fda-a3fd-098a58424c85",
        0xd2f5eeaf4843e682,
    ),
    (
        "cislicova-technika/78a8dee8-3996-44c4-a241-72ac7cf6ccc8",
        0x407160f96074cfc7,
    ),
    (
        "cislicova-technika/5d670fec-36b0-47d4-922f-6dca0398ef2f",
        0x32070aca23e18b43,
    ),
    (
        "cislicova-technika/1da2ff22-7f24-476d-9550-6c29fee1c622",
        0xa341322e1c1e10ca,
    ),
    (
        "cislicova-technika/c2e7be2b-bbe6-4df2-b752-9f441db9acf5",
        0xd4686310e0567aab,
    ),
    (
        "cislicova-technika/04e6b19c-b70d-4e56-b1fa-3be69bf1aaee",
        0x332906e56f5320e5,
    ),
    (
        "cislicova-technika/5afe3deb-e03b-445b-9b3e-28f2c893113e",
        0x589b9fdff426bb1c,
    ),
    (
        "cislicova-technika/6d18d9c0-5678-4fe3-8754-cf345c481684",
        0xdea71e3238a6120d,
    ),
    (
        "cislicova-technika/421820ab-286a-47b3-b52d-169a33bc7385",
        0x6e7768a2f5e58091,
    ),
    (
        "cislicova-technika/76477a84-5097-41e9-aa2f-a2f852a21185",
        0xb3d37609b1445f31,
    ),
    (
        "cislicova-technika/36362f91-dfe5-4108-b79c-cfbc5220e9fa",
        0xd131827b1f02e5b6,
    ),
    (
        "cislicova-technika/d7530ccb-f4be-456f-a642-f83fe19cde16",
        0xa6a814a2122b6515,
    ),
    (
        "cislicova-technika/26ef336f-0810-41ba-bd69-9c153e1f1219",
        0x6f667b0d5ebfd39a,
    ),
    (
        "cislicova-technika/81a2b144-b7af-4a21-9918-e0f7bb483196",
        0xaa84e032860ea9f7,
    ),
    (
        "cislicova-technika/83f6b87d-dcde-4d65-b227-6be1d9352499",
        0x5ccbe6779cbae53b,
    ),
    (
        "cislicova-technika/56992124-6ad5-4f23-b346-155e619880fc",
        0x622b245120b31476,
    ),
    (
        "cislicova-technika/9d62bb08-de3d-465f-93d0-780778ea56c8",
        0xd28a55a7764011e8,
    ),
    (
        "cislicova-technika/9c8a6ed8-19b6-43c2-8dc4-514c06cf2ca1",
        0x5438328da82a8483,
    ),
    (
        "cislicova-technika/2a3b8a37-7bc1-4791-b5ab-ecc06259fc29",
        0x90caaae4595011fb,
    ),
    (
        "cislicova-technika/f6c47598-7bba-480d-a21e-4dcf87e66cb4",
        0x9786eebe177b13bf,
    ),
    (
        "cislicova-technika/622b9a50-b32c-40dc-9997-1e679198914d",
        0x33069aa4e11d7b50,
    ),
    (
        "cislicova-technika/ff0d3dca-3e5b-4f0a-9206-7ea6add9f4ba",
        0xb816bbcd15d42fdd,
    ),
    (
        "cislicova-technika/6b88169d-604a-44c5-ada8-0a29ed772234",
        0xce201ff101bd334a,
    ),
    (
        "cislicova-technika/9097ceb1-ead8-4aad-a890-d9642c2a36ff",
        0x09cb8c0e30c369e3,
    ),
    (
        "cislicova-technika/12525482-6598-4c65-9796-66ad71ac1dbd",
        0x84e342bad8260e50,
    ),
    (
        "cislicova-technika/2ca55177-224c-4e20-9642-421a553a8480",
        0xf403a2f892a2d449,
    ),
    (
        "funkcni-bloky/2fb61d2d-120f-4578-bc83-37cb2672d765",
        0xc1b679ec459aefa3,
    ),
    (
        "funkcni-bloky/cf087cb5-9698-4cd9-afb6-7c375249e241",
        0xcca2b14829724539,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea01010000",
        0x7b132af59eda39ee,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea01020000",
        0x91a017e65b3c14cb,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea01030000",
        0xee6b850510c13e96,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea02010000",
        0xd91af0c7b12060cb,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea02020000",
        0x68c2397ea9c35e20,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea02030000",
        0x40033d12e93bdd25,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea03020000",
        0xcfa81f2930c35d1c,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea03030000",
        0x1905d6bcb5e25659,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea04010000",
        0x981c30981c46b6d6,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea04020000",
        0x11d140f9ef0943cc,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea04030000",
        0x5590ff355e2d6d0b,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea04040000",
        0x68aa160db510ebc4,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea05010000",
        0xe20b09b49d80e6ff,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea05020000",
        0x378fbf9d9621be58,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea05030000",
        0xcbcde60bb13c66eb,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea05040000",
        0x766d9f3db9148b9e,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea06000000",
        0xd90b7610e31949d6,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07020000",
        0x56be7c86c3476cd3,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07020100",
        0x61de0336dfeaa5db,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07030000",
        0x2b0a74156714ec08,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07030100",
        0x4e766b6cbc2d393b,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07040000",
        0x7868d79d576f5295,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07040100",
        0xcbdc848f968a7bfc,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07050000",
        0xa67292139420e976,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07050100",
        0xb6f8e4b1e84f721e,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07060000",
        0x16ba5c363d8f208b,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07060100",
        0xd3f4997d9ab8bbc9,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07070000",
        0x4e8ffe67363b304c,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07070100",
        0xf7909dcf09cb3073,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07080000",
        0x481734740361fdad,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea07080100",
        0x0d58173c54373502,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea08020000",
        0xd546fa98e25607b1,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea08030000",
        0x39aacca38955c8b4,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea08040000",
        0x050bacbcfaad858e,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea08050000",
        0x8869c8f1398add71,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea08060000",
        0x14cf6fed65b68c10,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea08070000",
        0x28fdbb55915e2912,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea08080000",
        0x37843e9f4ede15c9,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea09020000",
        0x8c50638d5f06e5fc,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea09030000",
        0xd248720110647bf5,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea09040000",
        0x508a04dfe86726b2,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea09050000",
        0xe5e8e8df18e2073f,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea09060000",
        0xdd535624da278868,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea09070000",
        0xabc50c3fbcb85797,
    ),
    (
        "funkcni-bloky/a6144984-2be9-41c5-bd02-86ea09080000",
        0x0e5d887b06ac12d9,
    ),
    (
        "vzor/ce146411-078a-4bdc-8ad0-5b80bbab6fa4",
        0x80f3e4279bdeb66f,
    ),
    (
        "vzor/5f0c2a1e-8d3b-4e6a-9c71-2b4d8e0f6a13",
        0x7121aecc96c1114e,
    ),
    ("zvlastni/nepripojene", 0xf0f3995466fc1151),
    ("zvlastni/zkrat-napajeni", 0x2b3330ba3063e5ab),
    ("zvlastni/oscilator-1", 0xcb2b4bf0dd337009),
    ("zvlastni/oscilator-3", 0x001f896359d58a99),
    ("zvlastni/oscilator-rizeny", 0xfbbcfbc76e7ee959),
    ("zvlastni/zapadka-sr", 0x03dcbc02f73444c4),
];

#[test]
fn zlate_stopy_se_nemeni() {
    let mut chyby = Vec::new();
    let vsechny = obvody();
    assert!(
        vsechny.len() > 20,
        "nalezeno málo obvodů: {}",
        vsechny.len()
    );
    for (nazev, circuit, defs) in &vsechny {
        let o = stopa(circuit, defs);
        match OCEKAVANE.iter().find(|(n, _)| n == nazev) {
            Some((_, e)) if *e == o => {}
            Some((_, e)) => chyby.push(format!("{nazev}: očekáváno {e:#018x}, zjištěno {o:#018x}")),
            None => chyby.push(format!("{nazev}: chybí očekávaný otisk ({o:#018x})")),
        }
    }
    assert!(chyby.is_empty(), "stopy se liší:\n{}", chyby.join("\n"));
    assert_eq!(OCEKAVANE.len(), vsechny.len(), "počet obvodů se změnil");
}

/// Vypíše tabulku očekávaných otisků ve tvaru pro vložení do `OCEKAVANE`.
///
/// [en] Prints the table of expected fingerprints in the form to paste into `OCEKAVANE`.
#[test]
#[ignore = "pomocný výpis otisků / helper that prints the fingerprints"]
fn vypsat_otisky() {
    for (nazev, circuit, defs) in &obvody() {
        println!("    (\"{nazev}\", {:#018x}),", stopa(circuit, defs));
    }
}
