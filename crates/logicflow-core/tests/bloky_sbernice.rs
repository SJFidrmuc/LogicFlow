//! Funkční bloky se sběrnicovými vývody (etapa E4, 3. PR verze 0.5): sběrnicová podoba bloku
//! se chová stejně jako bitová podoba.
//!
//! [en] Function blocks with bus pins (stage E4, 3rd PR of version 0.5): the bus form of a block
//! behaves the same as the bit form.

use logicflow_core::{
    BlockKind, Circuit, CompId, ComponentKind, Point, ProjectFile, Signal, Simulator, WireId,
};

/// Pomocník pro sestavování zkušebních obvodů: součástky se rozmísťují daleko od sebe, aby se
/// jejich vývody omylem nespojily.
///
/// [en] Helper for building test circuits: components are placed far apart so their pins do not
/// connect by accident.
struct Stavba {
    obvod: Circuit,
    dalsi: i32,
}

impl Stavba {
    fn new() -> Self {
        Self {
            obvod: Circuit::default(),
            dalsi: 0,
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

    fn najit(&self, id: CompId) -> &logicflow_core::Component {
        self.obvod
            .components
            .iter()
            .find(|c| c.id == id)
            .expect("součástka existuje")
    }
}

/// Jednoduchý deterministický generátor pseudonáhodných čísel (xorshift).
///
/// [en] A simple deterministic pseudo-random generator (xorshift).
fn nahoda(stav: &mut u64) -> u64 {
    *stav ^= *stav << 13;
    *stav ^= *stav >> 7;
    *stav ^= *stav << 17;
    *stav
}

/// Obvod: každý vstup dostane `NumberInput` a každý výstup `Probe`; blok je v bitové nebo
/// sběrnicové podobě. Vrací obvod, vstupy (id, šířka) a sondy (id).
///
/// [en] Circuit: every input gets a `NumberInput` and every output a `Probe`; the block is in
/// the bit or the bus form. Returns the circuit, the inputs (id, width) and the probes (id).
fn postav(blok: BlockKind, sbernice: bool) -> (Circuit, Vec<(CompId, u8)>, Vec<CompId>) {
    let mut s = Stavba::new();
    let (kind, vstupy, vystupy) = if sbernice {
        (
            ComponentKind::BlockBus { block: blok },
            blok.input_widths(),
            blok.output_widths(),
        )
    } else {
        (
            ComponentKind::Block { block: blok },
            vec![1; blok.input_names().len()],
            vec![1; blok.output_names().len()],
        )
    };
    // Blok uprostřed, zdroje vlevo a sondy vpravo, každá součástka v jiném řádku.
    // [en] The block in the middle, sources on the left and probes on the right, each
    // component in a row of its own.
    // Každý zdroj a sonda stojí přímo proti svému vývodu a spojuje je jeden rovný vodič,
    // takže se vodiče nekříží.
    // [en] Every source and probe stands right opposite its pin and one straight wire joins
    // them, so the wires do not cross.
    let b = s.obvod.add_component(kind, Point { x: 100, y: 100 });
    let vstupni = s.najit(b).input_pins();
    let vystupni = s.najit(b).output_pins();
    let mut zdroje = Vec::new();
    for (pin, w) in vstupni.iter().zip(&vstupy) {
        let n = s.obvod.add_component(
            ComponentKind::NumberInput {
                width: *w,
                value: 0,
            },
            Point {
                x: pin.x - 16,
                y: pin.y,
            },
        );
        let konec = s.najit(n).output_pins()[0];
        s.obvod.add_wire(konec, *pin).expect("vodič");
        zdroje.push((n, *w));
    }
    let mut sondy = Vec::new();
    for (pin, w) in vystupni.iter().zip(&vystupy) {
        let p = s.obvod.add_component(
            ComponentKind::Probe { width: *w },
            Point {
                x: pin.x + 14,
                y: pin.y,
            },
        );
        let zacatek = s.najit(p).input_pins()[0];
        s.obvod.add_wire(*pin, zacatek).expect("vodič");
        sondy.push(p);
    }
    (s.obvod, zdroje, sondy)
}

/// Sečte všechny výstupní bity sond do jednoho seznamu hodnot od nejnižšího bitu.
///
/// [en] Collects all output bits of the probes into one list of values, lowest bit first.
fn bity(sim: &Simulator, sondy: &[CompId]) -> Vec<String> {
    let mut v = Vec::new();
    for p in sondy {
        let s = sim.inputs_signal(*p)[0];
        v.extend((0..s.width()).map(|i| s.bit(i).symbol().to_string()));
    }
    v
}

#[test]
fn sbernicova_podoba_se_chova_jako_bitova() {
    let mut stav = 0x9E37_79B9_7F4A_7C15u64;
    for blok in BlockKind::variants() {
        let (ob_bit, z_bit, s_bit) = postav(blok, false);
        let (ob_bus, z_bus, s_bus) = postav(blok, true);
        let mut sim_bit = Simulator::new(&ob_bit, None);
        let mut sim_bus = Simulator::new(&ob_bus, None);
        // Pořadí bitů: skupiny sběrnicové podoby leží za sebou od nejnižšího bitu.
        // [en] Bit order: the groups of the bus form follow one another from the lowest bit.
        let sirky: Vec<u8> = z_bus.iter().map(|z| z.1).collect();
        for krok in 0..60 {
            let mut bit_index = 0usize;
            for (k, w) in sirky.iter().enumerate() {
                // Nulování (druh R) jen občas, aby se čítače a registry stihly měnit.
                // [en] Reset (the R kind) only now and then so counters and registers can change.
                let hodnota = nahoda(&mut stav) & ((1u64 << w) - 1);
                for i in 0..*w {
                    let bit = (hodnota >> i) & 1;
                    sim_bit.set_source_signal(z_bit[bit_index].0, Signal::from_value(1, bit));
                    bit_index += 1;
                }
                sim_bus.set_source_signal(z_bus[k].0, Signal::from_value(*w, hodnota));
            }
            assert!(sim_bit.run(10_000) && sim_bus.run(10_000), "{blok:?}");
            assert_eq!(
                bity(&sim_bit, &s_bit),
                bity(&sim_bus, &s_bus),
                "{blok:?} krok {krok}"
            );
        }
    }
}

#[test]
fn sbernicovy_blok_v_souboru_a_sirky_vyvodu() {
    let mut s = Stavba::new();
    let blok = BlockKind::Adder { bits: 4 };
    let id = s.pridat(ComponentKind::BlockBus { block: blok });
    assert_eq!(
        s.najit(id).kind.pin_widths(),
        (vec![4, 4, 1], vec![4, 1]),
        "sčítačka: A[4], B[4], CI → S[4], CO"
    );
    let json = ProjectFile::to_json(&s.obvod, &[]);
    assert!(json.contains("\"block_bus\""));
    let (zpet, _) = ProjectFile::from_json(&json).expect("čtení");
    assert_eq!(
        zpet.components[0].kind,
        ComponentKind::BlockBus { block: blok }
    );
}

#[test]
fn nesouhlas_sirky_na_sbernicovem_bloku_dava_x() {
    // Sčítačka A[4] napojená na 8bitový vstup: nesouhlas šířek, výstup samé X.
    // [en] Adder A[4] connected to an 8-bit input: a width mismatch, the output is all X.
    let mut s = Stavba::new();
    let blok = BlockKind::Adder { bits: 4 };
    let b = s.obvod.add_component(
        ComponentKind::BlockBus { block: blok },
        Point { x: 100, y: 100 },
    );
    let pin_a = s.najit(b).input_pins()[0];
    let pin_s = s.najit(b).output_pins()[0];
    let n = s.obvod.add_component(
        ComponentKind::NumberInput { width: 8, value: 5 },
        Point {
            x: pin_a.x - 16,
            y: pin_a.y,
        },
    );
    let p = s.obvod.add_component(
        ComponentKind::Probe { width: 4 },
        Point {
            x: pin_s.x + 14,
            y: pin_s.y,
        },
    );
    let konec = s.najit(n).output_pins()[0];
    let vodic: WireId = s.obvod.add_wire(konec, pin_a).expect("vodič");
    let zacatek = s.najit(p).input_pins()[0];
    s.obvod.add_wire(pin_s, zacatek).expect("vodič");
    let mut sim = Simulator::new(&s.obvod, None);
    assert!(sim.run(10_000));
    assert!(sim.wire_width_conflict(vodic));
    assert_eq!(sim.inputs_signal(p)[0].hex(), "X");
}
