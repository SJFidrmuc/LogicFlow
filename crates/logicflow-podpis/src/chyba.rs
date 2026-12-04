use std::fmt;

use crate::certifikat::Role;
use crate::datum::Datum;

/// Proč se nepodařilo podpis, certifikát nebo seznam načíst nebo ověřit.
///
/// [en] Why a signature, certificate or list could not be loaded or verified.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Chyba {
    /// Text není platný JSON nebo neodpovídá očekované struktuře.
    ///
    /// [en] The text is not valid JSON or does not match the expected structure.
    Json(String),
    /// JSON obsahuje číslo s desetinnou částí, které nemá jednoznačný kanonický zápis.
    ///
    /// [en] The JSON contains a number with a fractional part, which has no unambiguous
    /// canonical form.
    NepodporovanaHodnota,
    /// Soubor není certifikát, popřípadě seznam odvolaných klíčů (špatné pole `type`).
    ///
    /// [en] The file is not a certificate, or a revocation list (wrong `type` field).
    SpatnyDruh,
    /// Soubor je z novější verze formátu.
    ///
    /// [en] The file is in a newer format version.
    NovejsiFormat {
        /// Verze v souboru.
        ///
        /// [en] Version in the file.
        nalezeno: u32,
        /// Nejvyšší verze, kterou knihovna zná.
        ///
        /// [en] The highest version the library knows.
        podporovano: u32,
    },
    /// Veřejný klíč nemá platný tvar Minisign.
    ///
    /// [en] The public key is not a valid Minisign key.
    NeplatnyKlic,
    /// Certifikát používá algoritmus, který tato verze nezná (pole `algoritmus`).
    ///
    /// [en] The certificate uses an algorithm this version does not know (the `algoritmus`
    /// field).
    NepodporovanyAlgoritmus(String),
    /// Datum není platné (očekává se `RRRR-MM-DD`).
    ///
    /// [en] The date is not valid (`YYYY-MM-DD` expected).
    NeplatneDatum(String),
    /// Konec platnosti je před začátkem.
    ///
    /// [en] The end of validity is before the start.
    NeplatnaPlatnost,
    /// Pole `id` neodpovídá veřejnému klíči v certifikátu.
    ///
    /// [en] The `id` field does not match the public key in the certificate.
    NesouhlasiId,
    /// Podpis nemá platný tvar Minisign.
    ///
    /// [en] The signature is not a valid Minisign signature.
    NeplatnyTvarPodpisu,
    /// Podpis nesedí: data byla změněna, nebo je podepsal jiný klíč.
    ///
    /// [en] The signature does not match: the data was changed, or another key signed it.
    NesediPodpis,
    /// Žádný z důvěryhodných kořenových klíčů certifikát nepodepsal.
    ///
    /// [en] None of the trusted root keys signed the certificate.
    NeznamyKoren,
    /// Platnost certifikátu ještě nezačala.
    ///
    /// [en] The certificate is not valid yet.
    JesteNeplati {
        /// První den platnosti.
        ///
        /// [en] First day of validity.
        od: Datum,
    },
    /// Platnost certifikátu skončila.
    ///
    /// [en] The certificate has expired.
    Vyprsel {
        /// Poslední den platnosti.
        ///
        /// [en] Last day of validity.
        do_: Datum,
    },
    /// Klíč je na seznamu odvolaných.
    ///
    /// [en] The key is on the revocation list.
    Odvolan {
        /// Uvedený důvod.
        ///
        /// [en] The stated reason.
        duvod: String,
    },
    /// Role certifikátu se pro tento účel nesmí použít (například klíč učitele pro vydání).
    ///
    /// [en] The role of the certificate must not be used for this purpose (for example a
    /// teacher key for a release).
    NepovolenaRole(Role),
    /// Chyba při vytváření klíče nebo podpisu (jen s volbou `podepisovani`).
    ///
    /// [en] Error while creating a key or a signature (only with the `podepisovani` feature).
    Podepisovani(String),
}

impl Chyba {
    /// Text chyby v jazyce rozhraní (`"cs"` nebo jiný kód, pak anglicky).
    ///
    /// [en] The error text in the interface language (`"cs"`, or any other code for English).
    pub fn text(&self, jazyk: &str) -> String {
        let cs = jazyk == "cs";
        match self {
            Self::Json(e) if cs => format!("Neplatný JSON: {e}"),
            Self::Json(e) => format!("Invalid JSON: {e}"),
            Self::NepodporovanaHodnota if cs => {
                "JSON obsahuje desetinné číslo, které se nedá podepsat.".into()
            }
            Self::NepodporovanaHodnota => {
                "The JSON contains a decimal number, which cannot be signed.".into()
            }
            Self::SpatnyDruh if cs => "Soubor není certifikát ani seznam odvolaných klíčů.".into(),
            Self::SpatnyDruh => "The file is not a certificate or a revocation list.".into(),
            Self::NovejsiFormat {
                nalezeno,
                podporovano,
            } if cs => format!(
                "Soubor je z novější verze formátu ({nalezeno}); tento program zná verzi {podporovano}."
            ),
            Self::NovejsiFormat {
                nalezeno,
                podporovano,
            } => format!(
                "The file is in a newer format version ({nalezeno}); this program knows version {podporovano}."
            ),
            Self::NeplatnyKlic if cs => "Veřejný klíč nemá platný tvar.".into(),
            Self::NeplatnyKlic => "The public key is not valid.".into(),
            Self::NepodporovanyAlgoritmus(a) if cs => {
                format!("Algoritmus „{a}“ tato verze nezná.")
            }
            Self::NepodporovanyAlgoritmus(a) => {
                format!("This version does not know the algorithm “{a}”.")
            }
            Self::NeplatneDatum(d) if cs => format!("Neplatné datum „{d}“."),
            Self::NeplatneDatum(d) => format!("Invalid date “{d}”."),
            Self::NeplatnaPlatnost if cs => "Konec platnosti je před začátkem.".into(),
            Self::NeplatnaPlatnost => "The end of validity is before the start.".into(),
            Self::NesouhlasiId if cs => "ID klíče neodpovídá klíči v certifikátu.".into(),
            Self::NesouhlasiId => "The key ID does not match the key in the certificate.".into(),
            Self::NeplatnyTvarPodpisu if cs => "Podpis nemá platný tvar.".into(),
            Self::NeplatnyTvarPodpisu => "The signature is not valid.".into(),
            Self::NesediPodpis if cs => {
                "Podpis nesedí – data byla změněna, nebo je podepsal jiný klíč.".into()
            }
            Self::NesediPodpis => {
                "The signature does not match – the data was changed or signed by another key."
                    .into()
            }
            Self::NeznamyKoren if cs => {
                "Certifikát nepodepsal žádný důvěryhodný kořenový klíč.".into()
            }
            Self::NeznamyKoren => "No trusted root key signed the certificate.".into(),
            Self::JesteNeplati { od } if cs => format!("Certifikát platí teprve od {od}."),
            Self::JesteNeplati { od } => format!("The certificate is valid only from {od}."),
            Self::Vyprsel { do_ } if cs => format!("Platnost certifikátu skončila {do_}."),
            Self::Vyprsel { do_ } => format!("The certificate expired on {do_}."),
            Self::Odvolan { duvod } if cs => format!("Klíč je odvolán: {duvod}"),
            Self::Odvolan { duvod } => format!("The key is revoked: {duvod}"),
            Self::NepovolenaRole(r) if cs => {
                format!("Klíč s rolí „{}“ se pro tento účel nesmí použít.", r.klic())
            }
            Self::NepovolenaRole(r) => {
                format!(
                    "A key with the role “{}” must not be used for this purpose.",
                    r.klic()
                )
            }
            Self::Podepisovani(e) if cs => format!("Chyba podepisování: {e}"),
            Self::Podepisovani(e) => format!("Signing error: {e}"),
        }
    }
}

impl fmt::Display for Chyba {
    /// Česky, stejně jako ostatní chyby; pro rozhraní slouží [`Chyba::text`].
    ///
    /// [en] In Czech, like other errors; the user interface uses [`Chyba::text`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text("cs"))
    }
}

impl std::error::Error for Chyba {}
