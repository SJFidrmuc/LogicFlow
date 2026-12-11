//! Sběrnicové součástky (etapa E3, 2. PR verze 0.5): rozdělovač, slučovač a třístavový budič,
//! kolize na sběrnici a zápis do souboru.
//!
//! [en] Bus components (stage E3, 2nd PR of version 0.5): splitter, merger and tri-state driver,
//! bus collisions and the file format.

use logicflow_core::{
    Circuit, CompId, ComponentKind, GroupLayout, LogicValue, Point, ProjectFile, Signal, Simulator,
    WireId,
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

fn hodnota(bit: bool) -> LogicValue {
    LogicValue::from_bool(bit)
}

#[test]
fn slucovac_a_rozdelovac_se_vraci_na_puvodni_hodnoty() {
    for vzorek in 0u8..16 {
        let mut s = Stavba::new();
        let sw: Vec<CompId> = (0..4)
            .map(|_| s.pridat(ComponentKind::Switch { on: false }))
            .collect();
        let slucovac = s.pridat(ComponentKind::Merger {
            groups: GroupLayout::uniform(4, 1).expect("rozdělení"),
        });
        let rozdelovac = s.pridat(ComponentKind::Splitter {
            groups: GroupLayout::from_widths(&[1, 3]).expect("rozdělení"),
        });
        for (k, &id) in sw.iter().enumerate() {
            s.spoj(id, 0, slucovac, k);
        }
        let sbernice = s.spoj(slucovac, 0, rozdelovac, 0);
        let mut sim = Simulator::new(&s.obvod, None);
        for (k, &id) in sw.iter().enumerate() {
            sim.set_source(id, hodnota(vzorek >> k & 1 == 1));
        }
        assert!(sim.run(1000));
        assert!(!sim.has_width_conflict());
        assert_eq!(sim.wire_width(sbernice), 4);
        let s4 = sim.wire_signal(sbernice);
        for k in 0..4u8 {
            assert_eq!(
                s4.bit(k),
                hodnota(vzorek >> k & 1 == 1),
                "vzorek {vzorek} bit {k}"
            );
        }
    }
}

#[test]
fn rozdelovac_dava_skupiny_od_nejnizsiho_bitu() {
    // 4 přepínače → slučovač [1,1,1,1] → sběrnice → rozdělovač [1,3]; výstupy se zapojí na
    // třístavové budiče širší 1 a 3 jen kvůli přístupu k vodičům.
    // [en] 4 switches → merger [1,1,1,1] → bus → splitter [1,3]; the outputs are wired to
    // tri-state drivers of width 1 and 3 only to get access to the wires.
    let mut s = Stavba::new();
    let sw: Vec<CompId> = (0..4)
        .map(|_| s.pridat(ComponentKind::Switch { on: false }))
        .collect();
    let slucovac = s.pridat(ComponentKind::Merger {
        groups: GroupLayout::uniform(4, 1).expect("rozdělení"),
    });
    let rozdelovac = s.pridat(ComponentKind::Splitter {
        groups: GroupLayout::from_widths(&[1, 3]).expect("rozdělení"),
    });
    let budic1 = s.pridat(ComponentKind::Tristate { width: 1 });
    let budic3 = s.pridat(ComponentKind::Tristate { width: 3 });
    for (k, &id) in sw.iter().enumerate() {
        s.spoj(id, 0, slucovac, k);
    }
    s.spoj(slucovac, 0, rozdelovac, 0);
    let w_bit0 = s.spoj(rozdelovac, 0, budic1, 0);
    let w_bity = s.spoj(rozdelovac, 1, budic3, 0);
    let mut sim = Simulator::new(&s.obvod, None);
    // Bity 0 a 2 zapnuté: 0101 → bit 0 = 1, bity 1–3 = 010 (od nejnižšího 0, 1, 0).
    // [en] Bits 0 and 2 set: 0101 gives bit 0 = 1 and bits 1–3 = 010 (from the lowest: 0, 1, 0).
    for (k, &id) in sw.iter().enumerate() {
        sim.set_source(id, hodnota(k == 0 || k == 2));
    }
    assert!(sim.run(1000));
    assert_eq!(sim.wire_signal(w_bit0), Signal::all(1, LogicValue::One));
    let skupina = sim.wire_signal(w_bity);
    assert_eq!(skupina.width(), 3);
    assert_eq!(skupina.bit(0), LogicValue::Zero);
    assert_eq!(skupina.bit(1), LogicValue::One);
    assert_eq!(skupina.bit(2), LogicValue::Zero);
}

#[test]
fn tristavovy_budic_predava_odpojuje_a_pri_neurcenem_en_dava_x() {
    let mut s = Stavba::new();
    let d = s.pridat(ComponentKind::Switch { on: false });
    let en = s.pridat(ComponentKind::Switch { on: false });
    let budic = s.pridat(ComponentKind::Tristate { width: 1 });
    let rozdelovac = s.pridat(ComponentKind::Splitter {
        groups: GroupLayout::from_widths(&[1]).expect("rozdělení"),
    });
    s.spoj(d, 0, budic, 0);
    s.spoj(en, 0, budic, 1);
    let y = s.spoj(budic, 0, rozdelovac, 0);
    let mut sim = Simulator::new(&s.obvod, None);
    for (data, enable, ocekavano) in [
        (LogicValue::One, LogicValue::One, LogicValue::One),
        (LogicValue::Zero, LogicValue::One, LogicValue::Zero),
        (LogicValue::One, LogicValue::Zero, LogicValue::Z),
        (LogicValue::One, LogicValue::X, LogicValue::X),
        (LogicValue::One, LogicValue::Z, LogicValue::X),
    ] {
        sim.set_source(d, data);
        sim.set_source(en, enable);
        assert!(sim.run(1000));
        assert_eq!(sim.wire_value(y), ocekavano, "D={data:?} EN={enable:?}");
    }
}

#[test]
fn dva_budice_na_jedne_sbernici_kolize_je_x() {
    // Dva čtyřbitové třístavové budiče na jedné síti; data z přepínačů přes slučovače.
    // [en] Two 4-bit tri-state drivers on one net; data from switches through mergers.
    let mut s = Stavba::new();
    let vyrob = |s: &mut Stavba| {
        let sw: Vec<CompId> = (0..4)
            .map(|_| s.pridat(ComponentKind::Switch { on: false }))
            .collect();
        let sl = s.pridat(ComponentKind::Merger {
            groups: GroupLayout::uniform(4, 1).expect("rozdělení"),
        });
        let en = s.pridat(ComponentKind::Switch { on: false });
        let b = s.pridat(ComponentKind::Tristate { width: 4 });
        for (k, &id) in sw.iter().enumerate() {
            s.spoj(id, 0, sl, k);
        }
        s.spoj(sl, 0, b, 0);
        s.spoj(en, 0, b, 1);
        (sw, en, b)
    };
    let (sw_a, en_a, b_a) = vyrob(&mut s);
    let (sw_b, en_b, b_b) = vyrob(&mut s);
    let cil = s.pridat(ComponentKind::Splitter {
        groups: GroupLayout::uniform(4, 1).expect("rozdělení"),
    });
    let w_a = s.spoj(b_a, 0, cil, 0);
    // Druhý budič napojíme na stejný vstup rozdělovače = stejná síť.
    // [en] The second driver goes to the same splitter input = the same net.
    let konec = s.najit(cil).input_pins()[0];
    let vyst_b = s.najit(b_b).output_pins()[0];
    s.spoj_body(vyst_b, konec);

    let mut sim = Simulator::new(&s.obvod, None);
    let nastav = |sim: &mut Simulator, sw: &[CompId], vzorek: u8| {
        for (k, &id) in sw.iter().enumerate() {
            sim.set_source(id, hodnota(vzorek >> k & 1 == 1));
        }
    };
    nastav(&mut sim, &sw_a, 0b0011);
    nastav(&mut sim, &sw_b, 0b0101);
    // Oba odpojené: Z.
    // [en] Both disconnected: Z.
    sim.set_source(en_a, LogicValue::Zero);
    sim.set_source(en_b, LogicValue::Zero);
    assert!(sim.run(1000));
    assert_eq!(sim.wire_signal(w_a), Signal::all(4, LogicValue::Z));
    assert!(!sim.wire_collision(w_a));
    // Jen A: jeho hodnota.
    // [en] Only A: its value.
    sim.set_source(en_a, LogicValue::One);
    assert!(sim.run(1000));
    let a = sim.wire_signal(w_a);
    assert_eq!(
        (0..4).map(|k| a.bit(k)).collect::<Vec<_>>(),
        vec![
            LogicValue::One,
            LogicValue::One,
            LogicValue::Zero,
            LogicValue::Zero
        ]
    );
    assert!(!sim.wire_collision(w_a));
    // Oba: shodné bity drží, rozdílné jsou X (0011 proti 0101 → bit 0 shoda 1, bity 1 a 2 rozdíl).
    // [en] Both: equal bits hold, differing bits are X (0011 against 0101: bit 0 agrees at 1, bits 1 and 2 differ).
    sim.set_source(en_b, LogicValue::One);
    assert!(sim.run(1000));
    let ab = sim.wire_signal(w_a);
    assert_eq!(ab.bit(0), LogicValue::One);
    assert_eq!(ab.bit(1), LogicValue::X);
    assert_eq!(ab.bit(2), LogicValue::X);
    assert_eq!(ab.bit(3), LogicValue::Zero);
    assert!(sim.wire_collision(w_a));
}

#[test]
fn nesouhlas_sirek_u_sbernicovych_soucastek_je_chyba() {
    // Rozdělovač s výstupem o šířce 3 zapojený na budič o šířce 4.
    // [en] A splitter with a 3-bit output wired to a 4-bit driver.
    let mut s = Stavba::new();
    let rozdelovac = s.pridat(ComponentKind::Splitter {
        groups: GroupLayout::from_widths(&[1, 3]).expect("rozdělení"),
    });
    let budic = s.pridat(ComponentKind::Tristate { width: 4 });
    let w = s.spoj(rozdelovac, 1, budic, 0);
    let sim = Simulator::new(&s.obvod, None);
    assert!(sim.has_width_conflict());
    assert!(sim.wire_width_conflict(w));
}

#[test]
fn neplatna_sirka_budice_nezpusobi_pad() {
    for width in [0u8, 65, 200, 255] {
        let mut s = Stavba::new();
        s.pridat(ComponentKind::Tristate { width });
        let mut sim = Simulator::new(&s.obvod, None);
        sim.run(100);
    }
}

#[test]
fn soubor_uklada_rozdeleni_jako_seznam_sirek() {
    let mut s = Stavba::new();
    s.pridat(ComponentKind::Splitter {
        groups: GroupLayout::from_widths(&[4, 4]).expect("rozdělení"),
    });
    s.pridat(ComponentKind::Merger {
        groups: GroupLayout::from_widths(&[1, 7]).expect("rozdělení"),
    });
    s.pridat(ComponentKind::Tristate { width: 8 });
    let json = ProjectFile::to_json(&s.obvod, &[]);
    assert!(json.contains("\"type\": \"splitter\""), "{json}");
    assert!(json.contains("\"type\": \"merger\""));
    assert!(json.contains("\"type\": \"tristate\""));
    let (zpet, _) = ProjectFile::from_json(&json).expect("soubor se načte");
    let kinds: Vec<_> = zpet.components.iter().map(|c| c.kind).collect();
    let puvodni: Vec<_> = s.obvod.components.iter().map(|c| c.kind).collect();
    assert_eq!(kinds, puvodni);
    // Neplatné rozdělení soubor odmítne.
    // [en] An invalid division makes the file rejected.
    let spatny = json.replacen("\"groups\": [", "\"groups\": [0, ", 1);
    assert!(ProjectFile::from_json(&spatny).is_err(), "nulová skupina");
}
