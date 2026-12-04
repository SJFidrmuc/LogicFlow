//! Vytváření klíčů, podepisování a vydávání certifikátů (volba `podepisovani`).
//!
//! Používá ho program LogicFlow Klíče a později edice Škola; v LogicFlow pro ověřování se
//! nepřekládá. Soukromé klíče jsou ve formátu Minisign chráněném heslem (scrypt).
//!
//! [en] Key generation, signing and issuing certificates (the `podepisovani` feature).
//!
//! Used by the LogicFlow Klíče program and later by the School edition; it is not compiled
//! into LogicFlow for verification. Private keys are in the Minisign format protected by a
//! password (scrypt).

use std::io::Cursor;

use minisign::{KeyPair, PublicKey, SecretKey, SecretKeyBox};
use serde_json::{Value, json};

use crate::certifikat::Role;
use crate::chyba::Chyba;
use crate::datum::Datum;
use crate::kanonicky::{POLE_PODPISU, bez_podpisu, kanonicky};
use crate::klic::VerejnyKlic;
use crate::odvolani::OdvolanyKlic;
use crate::{DRUH_CERTIFIKATU, DRUH_ODVOLANYCH, FORMAT};

fn chyba(e: impl std::fmt::Display) -> Chyba {
    Chyba::Podepisovani(e.to_string())
}

/// Nově vytvořený pár klíčů.
///
/// [en] A newly created key pair.
pub struct NovyKlic {
    /// Veřejný klíč (řádek `RWQ…`).
    ///
    /// [en] The public key (the `RWQ…` line).
    pub verejny: String,
    /// Soukromý klíč jako text souboru Minisign (zašifrovaný heslem, bylo-li zadáno).
    ///
    /// [en] The private key as the text of a Minisign file (encrypted with the password, if
    /// one was given).
    pub soukromy: String,
}

/// Vytvoří pár klíčů Ed25519. S heslem se soukromý klíč zašifruje (scrypt, dlouho trvá – při
/// vytváření i při každém použití asi sekundu); bez hesla jen pro zkoušky.
///
/// [en] Creates an Ed25519 key pair. With a password the private key is encrypted (scrypt,
/// which takes long – about a second when creating and on every use); without a password
/// only for tests.
pub fn vytvorit_klic(heslo: Option<&str>) -> Result<NovyKlic, Chyba> {
    let par = match heslo {
        Some(h) => KeyPair::generate_encrypted_keypair(Some(h.to_string())),
        None => KeyPair::generate_unencrypted_keypair(),
    }
    .map_err(chyba)?;
    let soukromy = par
        .sk
        .to_box(Some("LogicFlow – soukromý klíč / private key"))
        .map_err(chyba)?;
    Ok(NovyKlic {
        verejny: par.pk.to_base64(),
        soukromy: soukromy.into_string(),
    })
}

/// Načte soukromý klíč z textu a podle potřeby ho odemkne heslem.
///
/// [en] Reads a private key from text and unlocks it with the password if needed.
fn nacti_soukromy(text: &str, heslo: Option<&str>) -> Result<(SecretKey, PublicKey), Chyba> {
    let schranka = SecretKeyBox::from_string(text).map_err(chyba)?;
    let klic = match heslo {
        Some(h) => schranka.into_secret_key(Some(h.to_string())),
        None => schranka.into_unencrypted_secret_key(),
    }
    .map_err(chyba)?;
    let verejny = PublicKey::from_secret_key(&klic).map_err(chyba)?;
    Ok((klic, verejny))
}

/// Podepíše data soukromým klíčem; vrátí text podpisu Minisign (jeho podpis se dá ověřit
/// i příkazem `minisign -V`). Důvěryhodný komentář je podepsaný spolu s daty; nesmí mít
/// konec řádku.
///
/// [en] Signs data with a private key; returns the Minisign signature text (it can also be
/// verified with `minisign -V`). The trusted comment is signed together with the data; it
/// must not contain a line break.
pub fn podepsat(
    data: &[u8],
    soukromy: &str,
    heslo: Option<&str>,
    duveryhodny_komentar: &str,
) -> Result<String, Chyba> {
    if duveryhodny_komentar.contains(['\n', '\r']) {
        return Err(chyba("trusted comment contains a line break"));
    }
    let (klic, verejny) = nacti_soukromy(soukromy, heslo)?;
    let podpis = minisign::sign(
        Some(&verejny),
        &klic,
        Cursor::new(data),
        Some(duveryhodny_komentar),
        None,
    )
    .map_err(chyba)?;
    Ok(podpis.into_string())
}

/// Co se certifikuje.
///
/// [en] What is being certified.
pub struct ZadostOCertifikat<'a> {
    /// Veřejný klíč žadatele (řádek `RWQ…`).
    ///
    /// [en] The applicant's public key (the `RWQ…` line).
    pub klic: &'a str,
    /// Jméno, jak se má zobrazovat u podpisu.
    ///
    /// [en] The name as it should be shown by a signature.
    pub jmeno: &'a str,
    /// Škola nebo organizace.
    ///
    /// [en] School or organisation.
    pub skola: Option<&'a str>,
    /// E-mail (jen se souhlasem se zveřejněním).
    ///
    /// [en] E-mail (only with consent to publication).
    pub email: Option<&'a str>,
    /// Role klíče.
    ///
    /// [en] Role of the key.
    pub role: Role,
    /// První den platnosti.
    ///
    /// [en] First day of validity.
    pub platnost_od: Datum,
    /// Poslední den platnosti.
    ///
    /// [en] Last day of validity.
    pub platnost_do: Datum,
}

/// Vloží do dokumentu pole `podpis` – podpis kanonického zápisu dokumentu bez něj.
///
/// [en] Puts the `podpis` field into the document – the signature of the canonical form of
/// the document without it.
fn podepsat_dokument(
    mut dokument: Value,
    koren: &str,
    heslo: Option<&str>,
    komentar: &str,
) -> Result<String, Chyba> {
    let bajty = kanonicky(&bez_podpisu(&dokument))?;
    let podpis = podepsat(bajty.as_bytes(), koren, heslo, komentar)?;
    if let Value::Object(mapa) = &mut dokument {
        mapa.insert(POLE_PODPISU.to_string(), Value::String(podpis));
    }
    let mut text = serde_json::to_string_pretty(&dokument).map_err(chyba)?;
    text.push('\n');
    Ok(text)
}

/// Vydá certifikát `.lfcert` podepsaný kořenovým klíčem; vrátí text JSON k uložení.
///
/// [en] Issues a `.lfcert` certificate signed by the root key; returns the JSON text to save.
pub fn vydat_certifikat(
    zadost: &ZadostOCertifikat<'_>,
    koren: &str,
    heslo: Option<&str>,
) -> Result<String, Chyba> {
    let klic = VerejnyKlic::z_textu(zadost.klic)?;
    if zadost.platnost_od > zadost.platnost_do {
        return Err(Chyba::NeplatnaPlatnost);
    }
    let mut dokument = json!({
        "format": FORMAT,
        "type": DRUH_CERTIFIKATU,
        "id": klic.id(),
        "algoritmus": klic.algoritmus().klic(),
        "klic": klic.text(),
        "jmeno": zadost.jmeno,
        "role": zadost.role.klic(),
        "platnost_od": zadost.platnost_od.to_string(),
        "platnost_do": zadost.platnost_do.to_string(),
    });
    if let Value::Object(mapa) = &mut dokument {
        if let Some(skola) = zadost.skola {
            mapa.insert("skola".into(), skola.into());
        }
        if let Some(email) = zadost.email {
            mapa.insert("email".into(), email.into());
        }
    }
    let komentar = format!(
        "LogicFlow certifikát {} ({})",
        klic.id(),
        zadost.role.klic()
    );
    podepsat_dokument(dokument, koren, heslo, &komentar)
}

/// Vydá seznam odvolaných klíčů podepsaný kořenovým klíčem; vrátí text JSON k uložení.
///
/// [en] Issues the revocation list signed by the root key; returns the JSON text to save.
pub fn vydat_odvolane(
    aktualizovano: Datum,
    klice: &[OdvolanyKlic],
    koren: &str,
    heslo: Option<&str>,
) -> Result<String, Chyba> {
    let dokument = json!({
        "format": FORMAT,
        "type": DRUH_ODVOLANYCH,
        "aktualizovano": aktualizovano.to_string(),
        "klice": klice,
    });
    let komentar = format!("LogicFlow odvolané klíče {aktualizovano}");
    podepsat_dokument(dokument, koren, heslo, &komentar)
}
