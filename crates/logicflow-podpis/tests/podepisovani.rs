//! Zkoušky podepisování (jen s volbou `podepisovani`): to, co vytvoří náš kód, musí ověřit
//! náš ověřovací kód i samostatná knihovna `minisign-verify`.
//!
//! [en] Tests of signing (only with the `podepisovani` feature): what our code creates must be
//! verified by our verification code and by the standalone `minisign-verify` library.

#![cfg(feature = "podepisovani")]

use logicflow_podpis::podepisovani::{
    ZadostOCertifikat, podepsat, vydat_certifikat, vydat_odvolane, vytvorit_klic,
};
use logicflow_podpis::{
    Certifikat, Chyba, Datum, Odvolane, OdvolanyKlic, Role, VerejnyKlic, overit_podpis,
};

fn den(t: &str) -> Datum {
    Datum::z_textu(t).unwrap()
}

#[test]
fn vydany_certifikat_a_podpis_projdou_overenim() {
    let koren = vytvorit_klic(None).unwrap();
    let vydani = vytvorit_klic(None).unwrap();
    let koreny = [VerejnyKlic::z_textu(&koren.verejny).unwrap()];

    let text = vydat_certifikat(
        &ZadostOCertifikat {
            klic: &vydani.verejny,
            jmeno: "LogicFlow – klíč vydání",
            skola: None,
            email: None,
            role: Role::Vydani,
            platnost_od: den("2026-12-04"),
            platnost_do: den("2029-12-04"),
        },
        &koren.soukromy,
        None,
    )
    .unwrap();
    let cert = Certifikat::z_json(&text).unwrap();
    assert!(cert.ma_podpis());
    assert_eq!(cert.role, Role::Vydani);

    let data = br#"{"version":"0.5.0"}"#;
    let podpis = podepsat(
        data,
        &vydani.soukromy,
        None,
        "timestamp:1796342400 file:latest.json",
    )
    .unwrap();
    let ok = overit_podpis(
        data,
        &podpis,
        &cert,
        &koreny,
        &Odvolane::prazdne(),
        &[Role::Vydani],
        den("2026-12-05"),
    )
    .unwrap();
    assert_eq!(ok.role, Role::Vydani);
    assert_eq!(
        ok.duveryhodny_komentar,
        "timestamp:1796342400 file:latest.json"
    );

    // Podpis jde ověřit i samostatnou knihovnou (jako příkazem `minisign -V`).
    // [en] The signature can also be verified by the standalone library (like `minisign -V`).
    let klic = minisign_verify::PublicKey::from_base64(&vydani.verejny).unwrap();
    let sig = minisign_verify::Signature::decode(&podpis).unwrap();
    klic.verify(data, &sig, false).unwrap();
}

#[test]
fn certifikat_ucitele_s_jmenem_skolou_a_emailem() {
    let koren = vytvorit_klic(None).unwrap();
    let ucitel = vytvorit_klic(None).unwrap();
    let text = vydat_certifikat(
        &ZadostOCertifikat {
            klic: &ucitel.verejny,
            jmeno: "Mgr. Jan Novák",
            skola: Some("SŠSE Brno"),
            email: Some("novak@example.cz"),
            role: Role::Ucitel,
            platnost_od: den("2026-12-04"),
            platnost_do: den("2029-12-04"),
        },
        &koren.soukromy,
        None,
    )
    .unwrap();
    let cert = Certifikat::z_json(&text).unwrap();
    assert_eq!(cert.skola.as_deref(), Some("SŠSE Brno"));
    assert_eq!(cert.email.as_deref(), Some("novak@example.cz"));
    assert!(
        cert.overit(
            &[VerejnyKlic::z_textu(&koren.verejny).unwrap()],
            den("2027-01-01")
        )
        .is_ok()
    );
}

#[test]
fn vydane_odvolane_projde_overenim() {
    let koren = vytvorit_klic(None).unwrap();
    let koreny = [VerejnyKlic::z_textu(&koren.verejny).unwrap()];
    let zaznam = OdvolanyKlic {
        id: "0123456789ABCDEF".into(),
        datum: den("2027-02-01"),
        neplatne_od: None,
        duvod: "ztráta klíče".into(),
    };
    let text = vydat_odvolane(
        den("2027-02-01"),
        std::slice::from_ref(&zaznam),
        &koren.soukromy,
        None,
    )
    .unwrap();
    let seznam = Odvolane::z_json(&text, &koreny).unwrap();
    assert_eq!(seznam.najdi("0123456789abcdef"), Some(&zaznam));
    assert_eq!(seznam.najdi("FFFFFFFFFFFFFFFF"), None);
}

#[test]
fn spatne_vstupy() {
    let koren = vytvorit_klic(None).unwrap();
    assert!(matches!(
        podepsat(b"x", &koren.soukromy, None, "dva\nradky"),
        Err(Chyba::Podepisovani(_))
    ));
    assert!(matches!(
        podepsat(b"x", "nesmysl", None, "c"),
        Err(Chyba::Podepisovani(_))
    ));
    let obracene = ZadostOCertifikat {
        klic: &koren.verejny,
        jmeno: "A",
        skola: None,
        email: None,
        role: Role::Ucitel,
        platnost_od: den("2029-01-01"),
        platnost_do: den("2026-01-01"),
    };
    assert_eq!(
        vydat_certifikat(&obracene, &koren.soukromy, None).unwrap_err(),
        Chyba::NeplatnaPlatnost
    );
    let spatny_klic = ZadostOCertifikat {
        klic: "RWQ",
        platnost_od: den("2026-01-01"),
        platnost_do: den("2027-01-01"),
        ..obracene
    };
    assert_eq!(
        vydat_certifikat(&spatny_klic, &koren.soukromy, None).unwrap_err(),
        Chyba::NeplatnyKlic
    );
}

#[test]
fn klic_chraneny_heslem() {
    // Šifrování scryptem je pomalé, proto jediná zkouška s heslem.
    // [en] Scrypt encryption is slow, hence the single test with a password.
    let klic = vytvorit_klic(Some("tajné heslo 123")).unwrap();
    assert!(podepsat(b"x", &klic.soukromy, None, "c").is_err());
    assert!(podepsat(b"x", &klic.soukromy, Some("spatne heslo"), "c").is_err());
    let podpis = podepsat(b"x", &klic.soukromy, Some("tajné heslo 123"), "c").unwrap();
    let koreny = [VerejnyKlic::z_textu(&klic.verejny).unwrap()];
    assert_eq!(
        logicflow_podpis::overit_korenem(b"x", &podpis, &koreny).unwrap(),
        "c"
    );
}
