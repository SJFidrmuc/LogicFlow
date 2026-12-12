//! Sběrnicové vstupy a výstupy (etapa E4, 2. PR verze 0.5): vstup s číslem, hex klávesnice,
//! hex displej se sběrnicí, logická sonda a zápis do souboru.
//!
//! [en] Bus inputs and outputs (stage E4, 2nd PR of version 0.5): number input, hex keypad, hex
//! display with a bus, logic probe and the file format.

use logicflow_core::{
    Circuit, CompId, ComponentKind, PinSide, Point, ProjectFile, Signal, Simulator, WireId,
};

/// Pomocník pro sestavování zkušebních obvodů: součástky se rozmísťují daleko od sebe, aby se
/// jejich vývody omylem nespojily.
///
/// [en] Helper for building test circuits: components are placed far apart so their pins do not
/// connect by accident.
struct Stavba {
    obvod: Circuit,
    dalsi: i32,
    vodicu: i32,
}

impl Stavba {
    fn new() -> Self {
        Self {
            obvod: Circuit::default(),
            dalsi: 0,
            vodicu: 0,
        }
    }

    /// Každá součástka má vlastní sloupec i řádek, takže se vodiče nemíchají.
    ///
    /// [en] Every component has its own column and row, so wires do not mix.
    fn pridat(&mut self, kind: ComponentKind) -> CompId {
        self.dalsi += 40;
        self.obvod.add_component(
            kind,
            Point {
                x: self.dalsi,
                y: self.dalsi,
            },
        )
    }

    /// Spojí dva body třemi úsečkami s vlastním svislým pruhem; vrací poslední vodič.
    ///
    /// [en] Joins two points with three segments with a vertical lane of its own; returns the
    /// last wire.
    fn spoj_body(&mut self, a: Point, b: Point) -> WireId {
        self.vodicu += 1;
        let x = a.x + 2 * self.vodicu;
        let rohy = [a, Point { x, y: a.y }, Point { x, y: b.y }, b];
        let mut posledni = None;
        for dvojice in rohy.windows(2) {
            if dvojice[0] != dvojice[1] {
                posledni = self.obvod.add_wire(dvojice[0], dvojice[1]).or(posledni);
            }
        }
        posledni.expect("vodič se přidá")
    }

    fn spoj(&mut self, od: CompId, vystup: usize, do_: CompId, vstup: usize) -> WireId {
        let a = self.najit(od).output_pins()[vystup];
        let b = self.najit(do_).input_pins()[vstup];
        self.spoj_body(a, b)
    }

    fn najit(&self, id: CompId) -> &logicflow_core::Component {
        self.obvod
            .components
            .iter()
            .find(|c| c.id == id)
            .expect("součástka existuje")
    }
}

#[test]
fn vstup_s_cislem_dava_sbernici_a_sonda_ji_cte() {
    let mut s = Stavba::new();
    let vstup = s.pridat(ComponentKind::NumberInput {
        width: 8,
        value: 0xA5,
    });
    let sonda = s.pridat(ComponentKind::Probe { width: 8 });
    let vodic = s.spoj(vstup, 0, sonda, 0);
    let mut sim = Simulator::new(&s.obvod, None);
    assert!(sim.run(1000));
    assert!(!sim.has_width_conflict());
    assert_eq!(sim.wire_width(vodic), 8);
    assert_eq!(sim.wire_signal(vodic).to_value(), Some(0xA5));
    assert_eq!(sim.inputs_signal(sonda)[0].hex(), "A5");
    // Nové číslo; bity nad šířkou se zahodí. [en] New number; bits above the width are dropped.
    sim.set_source_signal(vstup, Signal::from_value(8, 0x1_3C));
    assert!(sim.run(1000));
    assert_eq!(sim.inputs_signal(sonda)[0].to_value(), Some(0x3C));
}

#[test]
fn hex_displej_se_sbernici_ukazuje_cislice_a_neurcene_bity() {
    let mut s = Stavba::new();
    let vstup = s.pridat(ComponentKind::NumberInput {
        width: 12,
        value: 0xABC,
    });
    let displej = s.pridat(ComponentKind::HexDisplayBus {
        width: 12,
        pins: PinSide::Left,
    });
    s.spoj(vstup, 0, displej, 0);
    let mut sim = Simulator::new(&s.obvod, None);
    assert!(sim.run(1000));
    assert_eq!(sim.inputs_signal(displej)[0].hex(), "ABC");
    // Nezapojený displej čte samé Z. [en] An unconnected display reads all Z.
    let mut s = Stavba::new();
    let displej = s.pridat(ComponentKind::HexDisplayBus {
        width: 8,
        pins: PinSide::Top,
    });
    let mut sim = Simulator::new(&s.obvod, None);
    assert!(sim.run(1000));
    assert_eq!(sim.inputs_signal(displej)[0].hex(), "ZZ");
}

#[test]
fn hex_klavesnice_dava_kod_posledni_klavesy_a_priznak_stisku() {
    let mut s = Stavba::new();
    let kl = s.pridat(ComponentKind::HexKeypad { key: 0 });
    let sonda_y = s.pridat(ComponentKind::Probe { width: 4 });
    let sonda_k = s.pridat(ComponentKind::Probe { width: 1 });
    s.spoj(kl, 0, sonda_y, 0);
    s.spoj(kl, 1, sonda_k, 0);
    let mut sim = Simulator::new(&s.obvod, None);
    assert!(sim.run(1000));
    assert!(!sim.has_width_conflict());
    assert_eq!(sim.inputs_signal(sonda_y)[0].to_value(), Some(0));
    assert_eq!(sim.inputs_signal(sonda_k)[0].to_value(), Some(0));
    // Stisk klávesy B: Y = 0xB, K = 1. [en] Press of key B: Y = 0xB, K = 1.
    sim.set_source_signal(kl, Signal::from_value(5, 0xB | 0x10));
    assert!(sim.run(1000));
    assert_eq!(sim.inputs_signal(sonda_y)[0].to_value(), Some(0xB));
    assert_eq!(sim.inputs_signal(sonda_k)[0].to_value(), Some(1));
    // Po uvolnění zůstane kód, příznak zhasne. [en] After release the code stays, the flag goes off.
    sim.set_source_signal(kl, Signal::from_value(5, 0xB));
    assert!(sim.run(1000));
    assert_eq!(sim.inputs_signal(sonda_y)[0].to_value(), Some(0xB));
    assert_eq!(sim.inputs_signal(sonda_k)[0].to_value(), Some(0));
}

#[test]
fn sonda_jine_sirky_nez_vstup_je_chyba_sirek() {
    let mut s = Stavba::new();
    let vstup = s.pridat(ComponentKind::NumberInput { width: 8, value: 1 });
    let sonda = s.pridat(ComponentKind::Probe { width: 4 });
    let vodic = s.spoj(vstup, 0, sonda, 0);
    let mut sim = Simulator::new(&s.obvod, None);
    assert!(sim.run(1000));
    assert!(sim.wire_width_conflict(vodic));
    assert_eq!(sim.inputs_signal(sonda)[0].to_value(), None);
}

#[test]
fn neplatne_sirky_novych_soucastek_nezpusobi_pad() {
    for sirka in [0u8, 65, 200, 255] {
        let mut s = Stavba::new();
        let vstup = s.pridat(ComponentKind::NumberInput {
            width: sirka,
            value: u64::MAX,
        });
        let sonda = s.pridat(ComponentKind::Probe { width: sirka });
        let displej = s.pridat(ComponentKind::HexDisplayBus {
            width: sirka,
            pins: PinSide::Right,
        });
        s.spoj(vstup, 0, sonda, 0);
        let _ = displej;
        let mut sim = Simulator::new(&s.obvod, None);
        assert!(sim.run(1000));
    }
}

#[test]
fn soubor_uklada_nove_vstupy_a_vystupy() {
    let mut s = Stavba::new();
    s.pridat(ComponentKind::NumberInput {
        width: 16,
        value: 0xBEEF,
    });
    s.pridat(ComponentKind::HexKeypad { key: 9 });
    s.pridat(ComponentKind::HexDisplayBus {
        width: 12,
        pins: PinSide::Bottom,
    });
    s.pridat(ComponentKind::Probe { width: 32 });
    let json = ProjectFile::to_json(&s.obvod, &[]);
    for typ in ["number_input", "hex_keypad", "hex_display_bus", "probe"] {
        assert!(json.contains(&format!("\"type\": \"{typ}\"")), "{typ}");
    }
    let (zpet, _) = ProjectFile::from_json(&json).expect("soubor se načte");
    let kinds: Vec<_> = zpet.components.iter().map(|c| c.kind).collect();
    let puvodni: Vec<_> = s.obvod.components.iter().map(|c| c.kind).collect();
    assert_eq!(kinds, puvodni);
}
