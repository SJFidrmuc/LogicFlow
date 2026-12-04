use crate::certifikat::{Certifikat, OvereneCertifikat, Role};
use crate::chyba::Chyba;
use crate::datum::Datum;
use crate::klic::VerejnyKlic;
use crate::odvolani::Odvolane;

/// Co se o podpisu zjistilo, když se ověřil.
///
/// [en] What was found out about a signature once it was verified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overeno {
    /// Jméno z certifikátu.
    ///
    /// [en] The name from the certificate.
    pub jmeno: String,
    /// Škola nebo organizace z certifikátu.
    ///
    /// [en] The school or organisation from the certificate.
    pub skola: Option<String>,
    /// Role klíče, který podepsal.
    ///
    /// [en] The role of the key that signed.
    pub role: Role,
    /// ID klíče, který podepsal.
    ///
    /// [en] The ID of the key that signed.
    pub id_klice: String,
    /// Otisk klíče, který podepsal.
    ///
    /// [en] The fingerprint of the key that signed.
    pub otisk: String,
    /// Důvěryhodný komentář z podpisu (podepsaný spolu s daty), např. `timestamp:…`.
    ///
    /// [en] The trusted comment from the signature (signed together with the data), e.g.
    /// `timestamp:…`.
    pub duveryhodny_komentar: String,
}

/// Ověří, že **některý z kořenových klíčů** podepsal data (certifikát, seznam odvolaných).
///
/// [en] Verifies that **one of the root keys** signed the data (a certificate, the
/// revocation list).
pub(crate) fn overit_nekterym(
    data: &[u8],
    podpis: &str,
    koreny: &[VerejnyKlic],
) -> Result<(), Chyba> {
    let podpis =
        minisign_verify::Signature::decode(podpis).map_err(|_| Chyba::NeplatnyTvarPodpisu)?;
    let mut nalezen_kandidat = false;
    for koren in koreny {
        match koren.overovac.verify(data, &podpis, false) {
            Ok(()) => return Ok(()),
            // Jiné ID klíče: podpis patří jinému kořenu, zkusí se další.
            // [en] A different key ID: the signature belongs to another root, try the next.
            Err(minisign_verify::Error::UnexpectedKeyId) => {}
            Err(_) => nalezen_kandidat = true,
        }
    }
    Err(if nalezen_kandidat {
        Chyba::NesediPodpis
    } else {
        Chyba::NeznamyKoren
    })
}

/// Ověří podpis souboru přímo **kořenovým klíčem** (bez certifikátu), například soubor
/// podepsaný ručně v programu LogicFlow Klíče.
///
/// [en] Verifies a file signature directly with a **root key** (without a certificate), for
/// example a file signed by hand in the LogicFlow Klíče program.
pub fn overit_korenem(data: &[u8], podpis: &str, koreny: &[VerejnyKlic]) -> Result<String, Chyba> {
    overit_nekterym(data, podpis, koreny)?;
    let parsed =
        minisign_verify::Signature::decode(podpis).map_err(|_| Chyba::NeplatnyTvarPodpisu)?;
    Ok(parsed.trusted_comment().to_string())
}

/// Ověří podpis souboru klíčem z certifikátu.
///
/// Postup: certifikát musí podepsat důvěryhodný kořen a v den `kdy` platit, jeho klíč nesmí
/// být v den `kdy` odvolaný (viz [`crate::OdvolanyKlic::neplatne_od`]), role musí být mezi `povolene_role` a podpis dat musí sedět.
/// `kdy` je den, k němuž se platnost posuzuje: dnešek pro novinky (aktualizace), u starších
/// podpisů den podpisu (viz [`datum_podpisu`]).
///
/// [en] Verifies a file signature with the key from a certificate.
///
/// Procedure: the certificate must be signed by a trusted root and valid on day `kdy`, its key
/// must not be revoked on day `kdy` (see [`crate::OdvolanyKlic::neplatne_od`]), the role must be among `povolene_role` and the
/// signature of the data must match. `kdy` is the day validity is judged at: today for news
/// (updates), for older signatures the day of the signature (see [`datum_podpisu`]).
pub fn overit_podpis(
    data: &[u8],
    podpis: &str,
    certifikat: &Certifikat,
    koreny: &[VerejnyKlic],
    odvolane: &Odvolane,
    povolene_role: &[Role],
    kdy: Datum,
) -> Result<Overeno, Chyba> {
    let overene: OvereneCertifikat = certifikat.overit(koreny, kdy)?;
    if let Some(zaznam) = odvolane.najdi(&overene.klic().id())
        && kdy >= zaznam.neplatne_od()
    {
        return Err(Chyba::Odvolan {
            duvod: zaznam.duvod.clone(),
        });
    }
    if !povolene_role.contains(&overene.certifikat().role) {
        return Err(Chyba::NepovolenaRole(overene.certifikat().role));
    }
    let parsed =
        minisign_verify::Signature::decode(podpis).map_err(|_| Chyba::NeplatnyTvarPodpisu)?;
    overene
        .klic()
        .overovac
        .verify(data, &parsed, false)
        .map_err(|e| match e {
            minisign_verify::Error::InvalidEncoding
            | minisign_verify::Error::UnsupportedAlgorithm
            | minisign_verify::Error::UnexpectedAlgorithm => Chyba::NeplatnyTvarPodpisu,
            _ => Chyba::NesediPodpis,
        })?;
    let c = overene.certifikat();
    Ok(Overeno {
        jmeno: c.jmeno.clone(),
        skola: c.skola.clone(),
        role: c.role,
        id_klice: overene.klic().id(),
        otisk: overene.klic().otisk(),
        duveryhodny_komentar: parsed.trusted_comment().to_string(),
    })
}

/// Den podpisu z `timestamp:<sekundy>` v důvěryhodném komentáři, který Minisign vytváří
/// sám. Je to tvrzení podepisujícího (útočník s uniklým klíčem by ho zfalšoval), proto se
/// při prozrazení klíče se `neplatne_od` nastavuje na nejdřívější možný den úniku.
///
/// [en] The day of the signature from the `timestamp:<seconds>` in the trusted comment, which
/// Minisign creates by itself. It is the signer's claim (an attacker with a leaked key could
/// fake it), which is why `neplatne_od` is set to the earliest possible day of the leak
/// when a key is compromised.
pub fn datum_podpisu(duveryhodny_komentar: &str) -> Option<Datum> {
    let zbytek = duveryhodny_komentar
        .split_whitespace()
        .find_map(|c| c.strip_prefix("timestamp:"))?;
    Datum::z_unixu(zbytek.parse().ok()?)
}
