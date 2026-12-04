//! Zkoušky podpisů a certifikátů s klíči vytvořenými nezávislou knihovnou `minisign`.
//!
//! [en] Tests of signatures and certificates with keys made by the independent `minisign`
//! library.

use std::io::Cursor;

use logicflow_podpis::{
    Algoritmus, Certifikat, Chyba, Datum, Odvolane, Role, VerejnyKlic, datum_podpisu,
    overit_korenem, overit_podpis,
};
use minisign::{KeyPair, SecretKey};
use serde_json::{Value, json};

/// Klíč pro zkoušky: soukromá část a veřejný klíč v textu.
///
/// [en] A key for tests: the private part and the public key as text.
struct Klic {
    soukromy: SecretKey,
    verejny: minisign::PublicKey,
}

impl Klic {
    fn novy() -> Self {
        let par = KeyPair::generate_unencrypted_keypair().unwrap();
        Self {
            soukromy: par.sk,
            verejny: par.pk,
        }
    }

    fn text(&self) -> String {
        self.verejny.to_base64()
    }

    fn overovaci(&self) -> VerejnyKlic {
        VerejnyKlic::z_textu(&self.text()).unwrap()
    }

    /// Podpis Minisign (s předem hašovaným obsahem, jako ze standardního `minisign -S`).
    ///
    /// [en] A Minisign signature (with prehashed content, as from the standard `minisign -S`).
    fn podepsat(&self, data: &[u8], komentar: &str) -> String {
        minisign::sign(
            Some(&self.verejny),
            &self.soukromy,
            Cursor::new(data),
            Some(komentar),
            None,
        )
        .unwrap()
        .into_string()
    }
}

fn den(t: &str) -> Datum {
    Datum::z_textu(t).unwrap()
}

/// Vydá certifikát `klic` s kořenovým klíčem `koren` ručně (bez našeho podepisování).
///
/// [en] Issues a certificate for `klic` with the root key `koren` by hand (without our
/// signing code).
fn certifikat(koren: &Klic, klic: &Klic, role: &str, od: &str, do_: &str) -> String {
    let mut dok = json!({
        "format": 1, "type": "logicflow-certificate",
        "id": klic.overovaci().id(), "klic": klic.text(),
        "jmeno": "Mgr. Jan Novák", "skola": "SŠSE Brno", "email": "novak@example.cz",
        "role": role, "platnost_od": od, "platnost_do": do_,
    });
    let bajty = logicflow_podpis::kanonicky(&dok).unwrap();
    dok["podpis"] = Value::String(koren.podepsat(bajty.as_bytes(), "certifikat"));
    serde_json::to_string_pretty(&dok).unwrap()
}

#[test]
fn cely_rezetec_duvery() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let koreny = [koren.overovaci()];
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let data = b"obsah knihovny";
    let podpis = ucitel.podepsat(data, "timestamp:1796342400 file:knihovna.lflib");

    let ok = overit_podpis(
        data,
        &podpis,
        &cert,
        &koreny,
        &Odvolane::prazdne(),
        &[Role::Ucitel],
        den("2026-12-04"),
    )
    .unwrap();
    assert_eq!(ok.jmeno, "Mgr. Jan Novák");
    assert_eq!(ok.skola.as_deref(), Some("SŠSE Brno"));
    assert_eq!(ok.role, Role::Ucitel);
    assert_eq!(ok.id_klice, ucitel.overovaci().id());
    assert_eq!(ok.otisk, ucitel.overovaci().otisk());
    assert_eq!(
        datum_podpisu(&ok.duveryhodny_komentar),
        Some(den("2026-12-04"))
    );
}

#[test]
fn zmenena_data_neprojdou() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let podpis = ucitel.podepsat(b"puvodni", "x");
    let vysledek = overit_podpis(
        b"zmenene",
        &podpis,
        &cert,
        &[koren.overovaci()],
        &Odvolane::prazdne(),
        &[Role::Ucitel],
        den("2026-12-04"),
    );
    assert_eq!(vysledek.unwrap_err(), Chyba::NesediPodpis);
}

#[test]
fn zmeneny_duveryhodny_komentar_neprojde() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let podpis = ucitel.podepsat(b"data", "timestamp:1796342400");
    let podvrzeny = podpis.replace("timestamp:1796342400", "timestamp:1000000000");
    assert_ne!(podpis, podvrzeny);
    let vysledek = overit_podpis(
        b"data",
        &podvrzeny,
        &cert,
        &[koren.overovaci()],
        &Odvolane::prazdne(),
        &[Role::Ucitel],
        den("2026-12-04"),
    );
    assert_eq!(vysledek.unwrap_err(), Chyba::NesediPodpis);
}

#[test]
fn podpis_jinym_klicem_neprojde() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let utocnik = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let podpis = utocnik.podepsat(b"data", "x");
    assert!(
        overit_podpis(
            b"data",
            &podpis,
            &cert,
            &[koren.overovaci()],
            &Odvolane::prazdne(),
            &[Role::Ucitel],
            den("2026-12-04")
        )
        .is_err()
    );
}

#[test]
fn certifikat_nepodepsany_korenem_neprojde() {
    let koren = Klic::novy();
    let falesny_koren = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &falesny_koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let podpis = ucitel.podepsat(b"data", "x");
    let vysledek = overit_podpis(
        b"data",
        &podpis,
        &cert,
        &[koren.overovaci()],
        &Odvolane::prazdne(),
        &[Role::Ucitel],
        den("2026-12-04"),
    );
    assert_eq!(vysledek.unwrap_err(), Chyba::NeznamyKoren);
}

#[test]
fn zalozni_koren_stejne_dobry() {
    let koren = Klic::novy();
    let zalozni = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &zalozni,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let podpis = ucitel.podepsat(b"data", "x");
    let koreny = [koren.overovaci(), zalozni.overovaci()];
    assert!(
        overit_podpis(
            b"data",
            &podpis,
            &cert,
            &koreny,
            &Odvolane::prazdne(),
            &[Role::Ucitel],
            den("2026-12-04")
        )
        .is_ok()
    );
}

#[test]
fn zmena_pole_v_certifikatu_zneplatni_podpis_korene() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let text = certifikat(&koren, &ucitel, "ucitel", "2026-12-01", "2029-12-01");
    for (z, na) in [
        ("Mgr. Jan Novák", "Mgr. Petr Svoboda"),
        ("2029-12-01", "2039-12-01"),
        ("\"ucitel\"", "\"vydani\""),
    ] {
        let cert = Certifikat::z_json(&text.replace(z, na)).unwrap();
        let podpis = ucitel.podepsat(b"data", "x");
        let vysledek = overit_podpis(
            b"data",
            &podpis,
            &cert,
            &[koren.overovaci()],
            &Odvolane::prazdne(),
            &[Role::Ucitel, Role::Vydani],
            den("2026-12-04"),
        );
        assert_eq!(vysledek.unwrap_err(), Chyba::NesediPodpis, "{z}");
    }
}

#[test]
fn neznama_pole_z_novejsi_verze_jsou_pokryta_podpisem() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let mut dok = json!({
        "format": 1, "type": "logicflow-certificate",
        "id": ucitel.overovaci().id(), "klic": ucitel.text(), "jmeno": "A", "role": "ucitel",
        "platnost_od": "2026-12-01", "platnost_do": "2029-12-01", "novinka": {"x": [1, 2]},
    });
    let bajty = logicflow_podpis::kanonicky(&dok).unwrap();
    dok["podpis"] = Value::String(koren.podepsat(bajty.as_bytes(), "c"));
    let cert = Certifikat::z_json(&dok.to_string()).unwrap();
    assert!(cert.overit(&[koren.overovaci()], den("2026-12-04")).is_ok());
    // Odstranění neznámého pole podpis poruší.
    // [en] Removing the unknown field breaks the signature.
    dok.as_object_mut().unwrap().remove("novinka");
    let cert = Certifikat::z_json(&dok.to_string()).unwrap();
    assert_eq!(
        cert.overit(&[koren.overovaci()], den("2026-12-04"))
            .unwrap_err(),
        Chyba::NesediPodpis
    );
}

#[test]
fn platnost_certifikatu() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let koreny = [koren.overovaci()];
    assert!(cert.overit(&koreny, den("2026-12-01")).is_ok());
    assert!(cert.overit(&koreny, den("2029-12-01")).is_ok());
    assert_eq!(
        cert.overit(&koreny, den("2026-11-30")).unwrap_err(),
        Chyba::JesteNeplati {
            od: den("2026-12-01")
        }
    );
    assert_eq!(
        cert.overit(&koreny, den("2029-12-02")).unwrap_err(),
        Chyba::Vyprsel {
            do_: den("2029-12-01")
        }
    );
    let obracena = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2029-12-01",
        "2026-12-01",
    ))
    .unwrap();
    assert_eq!(
        obracena.overit(&koreny, den("2027-01-01")).unwrap_err(),
        Chyba::NeplatnaPlatnost
    );
}

#[test]
fn stary_podpis_se_posuzuje_k_datu_podpisu() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let podpis = ucitel.podepsat(b"data", "timestamp:1796342400");
    let koreny = [koren.overovaci()];
    // Dnes (2030) už certifikát neplatí, ale podpis z 2026-12-04 ano.
    // [en] Today (2030) the certificate no longer applies, but the signature from 2026-12-04
    // does.
    assert!(
        overit_podpis(
            b"data",
            &podpis,
            &cert,
            &koreny,
            &Odvolane::prazdne(),
            &[Role::Ucitel],
            den("2030-01-01")
        )
        .is_err()
    );
    assert!(
        overit_podpis(
            b"data",
            &podpis,
            &cert,
            &koreny,
            &Odvolane::prazdne(),
            &[Role::Ucitel],
            den("2026-12-04")
        )
        .is_ok()
    );
}

#[test]
fn role_se_kontroluje() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let podpis = ucitel.podepsat(b"latest.json", "x");
    let vysledek = overit_podpis(
        b"latest.json",
        &podpis,
        &cert,
        &[koren.overovaci()],
        &Odvolane::prazdne(),
        &[Role::Vydani],
        den("2026-12-04"),
    );
    assert_eq!(vysledek.unwrap_err(), Chyba::NepovolenaRole(Role::Ucitel));
}

/// Seznam odvolaných klíčů podepsaný `koren` ručně.
///
/// [en] A revocation list signed by `koren` by hand.
fn seznam(koren: &Klic, klice: Value, aktualizovano: &str) -> String {
    let mut dok = json!({"format": 1, "type": "logicflow-revocations", "aktualizovano": aktualizovano, "klice": klice});
    let bajty = logicflow_podpis::kanonicky(&dok).unwrap();
    dok["podpis"] = Value::String(koren.podepsat(bajty.as_bytes(), "odvolane"));
    dok.to_string()
}

#[test]
fn odvolani_plati_od_data_podpisy_pred_nim_zustavaji() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let koreny = [koren.overovaci()];
    let odvolane = Odvolane::z_json(&seznam(&koren, json!([{"id": ucitel.overovaci().id(), "datum": "2027-02-01", "duvod": "ztráta klíče"}]), "2027-02-01"), &koreny).unwrap();
    let podpis = ucitel.podepsat(b"data", "timestamp:1796342400");
    let overit = |kdy: &str| {
        overit_podpis(
            b"data",
            &podpis,
            &cert,
            &koreny,
            &odvolane,
            &[Role::Ucitel],
            den(kdy),
        )
    };
    // Podpis z doby před odvoláním (datum podpisu 2026-12-04) platí…
    // [en] A signature from before the revocation (signing date 2026-12-04) is valid…
    assert!(overit("2026-12-04").is_ok());
    assert!(overit("2027-01-31").is_ok());
    // …ale od dne odvolání už ne, tedy ani novinka ověřovaná dnes.
    // [en] …but not from the revocation day on, so not news verified today either.
    assert_eq!(
        overit("2027-02-01").unwrap_err(),
        Chyba::Odvolan {
            duvod: "ztráta klíče".into()
        }
    );
    assert_eq!(
        overit("2028-01-01").unwrap_err(),
        Chyba::Odvolan {
            duvod: "ztráta klíče".into()
        }
    );
    assert_eq!(odvolane.aktualizovano(), Some(den("2027-02-01")));
    assert_eq!(odvolane.klice().len(), 1);
}

#[test]
fn prozrazeny_klic_s_drivejsim_neplatne_od() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let cert = Certifikat::z_json(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    let koreny = [koren.overovaci()];
    // Odvoláno 2027-02-01, ale klíč mohl uniknout už 2026-12-10.
    // [en] Revoked on 2027-02-01, but the key may have leaked as early as 2026-12-10.
    let odvolane = Odvolane::z_json(&seznam(&koren, json!([{"id": ucitel.overovaci().id(), "datum": "2027-02-01", "neplatne_od": "2026-12-10", "duvod": "únik klíče"}]), "2027-02-01"), &koreny).unwrap();
    let podpis = ucitel.podepsat(b"data", "x");
    let overit = |kdy: &str| {
        overit_podpis(
            b"data",
            &podpis,
            &cert,
            &koreny,
            &odvolane,
            &[Role::Ucitel],
            den(kdy),
        )
    };
    assert!(overit("2026-12-09").is_ok());
    assert!(overit("2026-12-10").is_err());
    assert!(overit("2027-01-15").is_err());
    // Neplatné vše: neplatne_od = začátek platnosti certifikátu.
    // [en] Everything invalid: neplatne_od = start of the certificate's validity.
    let vse = Odvolane::z_json(&seznam(&koren, json!([{"id": ucitel.overovaci().id(), "datum": "2027-02-01", "neplatne_od": "2026-12-01", "duvod": "únik klíče"}]), "2027-02-01"), &koreny).unwrap();
    assert!(
        overit_podpis(
            b"data",
            &podpis,
            &cert,
            &koreny,
            &vse,
            &[Role::Ucitel],
            den("2026-12-01")
        )
        .is_err()
    );
}

#[test]
fn seznam_odvolanych_musi_byt_podepsany() {
    let koren = Klic::novy();
    let utocnik = Klic::novy();
    let koreny = [koren.overovaci()];
    let text = seznam(&utocnik, json!([]), "2027-02-01");
    assert_eq!(
        Odvolane::z_json(&text, &koreny).unwrap_err(),
        Chyba::NeznamyKoren
    );
    // Změněný obsah (vyřazení odvolaného klíče) podpis poruší.
    // [en] Changed content (removing a revoked key) breaks the signature.
    let dobry = seznam(
        &koren,
        json!([{"id": "0123456789ABCDEF", "datum": "2027-02-01", "duvod": "x"}]),
        "2027-02-01",
    );
    assert!(Odvolane::z_json(&dobry, &koreny).is_ok());
    let upraveny: Value = {
        let mut v: Value = serde_json::from_str(&dobry).unwrap();
        v["klice"] = json!([]);
        v
    };
    assert_eq!(
        Odvolane::z_json(&upraveny.to_string(), &koreny).unwrap_err(),
        Chyba::NesediPodpis
    );
}

#[test]
fn novejsi_seznam_poznat() {
    let koren = Klic::novy();
    let koreny = [koren.overovaci()];
    let stary = Odvolane::z_json(&seznam(&koren, json!([]), "2027-01-01"), &koreny).unwrap();
    let novy = Odvolane::z_json(&seznam(&koren, json!([]), "2027-02-01"), &koreny).unwrap();
    assert!(novy.je_novejsi_nez(&stary));
    assert!(!stary.je_novejsi_nez(&novy));
    assert!(stary.je_novejsi_nez(&Odvolane::prazdne()));
    assert!(!Odvolane::prazdne().je_novejsi_nez(&stary));
}

#[test]
fn novejsi_format_a_spatny_druh() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let text = certifikat(&koren, &ucitel, "ucitel", "2026-12-01", "2029-12-01");
    assert_eq!(
        Certifikat::z_json(&text.replace("\"format\": 1", "\"format\": 2")).unwrap_err(),
        Chyba::NovejsiFormat {
            nalezeno: 2,
            podporovano: 1
        }
    );
    assert_eq!(
        Certifikat::z_json(&text.replace("logicflow-certificate", "logicflow-library"))
            .unwrap_err(),
        Chyba::SpatnyDruh
    );
    assert!(matches!(Certifikat::z_json("{"), Err(Chyba::Json(_))));
    assert!(matches!(
        Certifikat::z_json("{\"format\":1}"),
        Err(Chyba::Json(_))
    ));
}

#[test]
fn id_musi_odpovidat_klici() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let jiny = Klic::novy();
    let mut dok: Value = serde_json::from_str(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();
    dok["id"] = Value::String(jiny.overovaci().id());
    let cert = Certifikat::z_json(&dok.to_string()).unwrap();
    assert_eq!(
        cert.overit(&[koren.overovaci()], den("2026-12-04"))
            .unwrap_err(),
        Chyba::NesouhlasiId
    );
}

#[test]
fn algoritmus_ve_certifikatu() {
    let koren = Klic::novy();
    let ucitel = Klic::novy();
    let koreny = [koren.overovaci()];
    let zaklad: Value = serde_json::from_str(&certifikat(
        &koren,
        &ucitel,
        "ucitel",
        "2026-12-01",
        "2029-12-01",
    ))
    .unwrap();

    // Bez pole `algoritmus` platí Ed25519.
    // [en] Without the `algoritmus` field, Ed25519 applies.
    let cert = Certifikat::z_json(&zaklad.to_string()).unwrap();
    assert_eq!(cert.algoritmus, Algoritmus::Ed25519);

    // Pole uvedené výslovně, nově podepsané kořenem, projde; změna bez nového podpisu ne.
    // [en] An explicit field, freshly signed by the root, passes; a change without a new
    // signature does not.
    let mut dok = zaklad.clone();
    dok["algoritmus"] = "ed25519".into();
    let bajty = logicflow_podpis::bez_podpisu(&dok);
    let bajty = logicflow_podpis::kanonicky(&bajty).unwrap();
    dok["podpis"] = Value::String(koren.podepsat(bajty.as_bytes(), "certifikat"));
    let cert = Certifikat::z_json(&dok.to_string()).unwrap();
    assert!(cert.overit(&koreny, den("2026-12-04")).is_ok());
    assert_eq!(
        cert.verejny_klic().unwrap().algoritmus(),
        Algoritmus::Ed25519
    );

    let mut zmeneny = zaklad.clone();
    zmeneny["algoritmus"] = "ed25519".into();
    let cert = Certifikat::z_json(&zmeneny.to_string()).unwrap();
    assert_eq!(
        cert.overit(&koreny, den("2026-12-04")).unwrap_err(),
        Chyba::NesediPodpis
    );

    // Neznámý algoritmus se odmítne hned při čtení.
    // [en] An unknown algorithm is rejected right on reading.
    let mut cizi = zaklad;
    cizi["algoritmus"] = "rsa-pss".into();
    assert_eq!(
        Certifikat::z_json(&cizi.to_string()).unwrap_err(),
        Chyba::NepodporovanyAlgoritmus("rsa-pss".into())
    );
}

#[test]
fn podpis_primo_korenem() {
    let koren = Klic::novy();
    let podpis = koren.podepsat(b"soubor", "timestamp:1796342400");
    let komentar = overit_korenem(b"soubor", &podpis, &[koren.overovaci()]).unwrap();
    assert_eq!(komentar, "timestamp:1796342400");
    assert_eq!(
        overit_korenem(b"jiny", &podpis, &[koren.overovaci()]).unwrap_err(),
        Chyba::NesediPodpis
    );
    assert_eq!(
        overit_korenem(b"soubor", &podpis, &[Klic::novy().overovaci()]).unwrap_err(),
        Chyba::NeznamyKoren
    );
    assert_eq!(
        overit_korenem(b"soubor", "nesmysl", &[koren.overovaci()]).unwrap_err(),
        Chyba::NeplatnyTvarPodpisu
    );
}
