use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::chyba::Chyba;
use crate::datum::Datum;
use crate::kanonicky::{bez_podpisu, kanonicky};
use crate::klic::VerejnyKlic;
use crate::{DRUH_ODVOLANYCH, FORMAT};

/// Jeden odvolaný klíč.
///
/// [en] One revoked key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OdvolanyKlic {
    /// ID klíče (viz [`VerejnyKlic::id`]).
    ///
    /// [en] Key ID (see [`VerejnyKlic::id`]).
    pub id: String,
    /// Kdy byl klíč odvolán.
    ///
    /// [en] When the key was revoked.
    pub datum: Datum,
    /// Důvod (veřejný, bez osobních údajů).
    ///
    /// [en] The reason (public, without personal data).
    pub duvod: String,
}

/// Seznam odvolaných klíčů (`klice/odvolane.json`), podepsaný kořenovým klíčem.
///
/// Objekt se dá vytvořit jen z **ověřeného** textu ([`Odvolane::z_json`]) nebo jako prázdný
/// ([`Odvolane::prazdne`]), takže se nedá omylem použít neověřený seznam. Odvolaný klíč je
/// neplatný **vždy**, i pro podpisy z doby před odvoláním (uniklý klíč by si mohl datum
/// podpisu zpětně nastavit). Program si má pamatovat nejnovější seznam (`aktualizovano`) a
/// starší nepřijmout, aby útočník nemohl vrátit odvolání.
///
/// [en] The list of revoked keys (`klice/odvolane.json`), signed by the root key.
///
/// The object can only be made from a **verified** text ([`Odvolane::z_json`]) or as an empty
/// one ([`Odvolane::prazdne`]), so an unverified list cannot be used by mistake. A revoked key
/// is invalid **always**, even for signatures from before the revocation (a leaked key could
/// set the signing date backwards). The program should remember the newest list
/// (`aktualizovano`) and not accept an older one, so that an attacker cannot undo a revocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Odvolane {
    aktualizovano: Option<Datum>,
    klice: Vec<OdvolanyKlic>,
}

/// Seznam, jak je v souboru.
///
/// [en] The list as in the file.
#[derive(Deserialize)]
struct SouborOdvolanych {
    format: u32,
    #[serde(rename = "type")]
    druh: String,
    aktualizovano: Datum,
    #[serde(default)]
    klice: Vec<OdvolanyKlic>,
    podpis: String,
}

impl Odvolane {
    /// Prázdný seznam (nic není odvolané) – například při prvním spuštění bez sítě.
    ///
    /// [en] An empty list (nothing revoked) – for example at the first start without network.
    pub fn prazdne() -> Self {
        Self {
            aktualizovano: None,
            klice: Vec::new(),
        }
    }

    /// Přečte seznam z textu a **ověří** podpis kořenového klíče. Nepodepsaný nebo změněný
    /// seznam se odmítne.
    ///
    /// [en] Reads the list from text and **verifies** the root key signature. An unsigned or
    /// changed list is rejected.
    pub fn z_json(text: &str, koreny: &[VerejnyKlic]) -> Result<Self, Chyba> {
        let data: Value = serde_json::from_str(text).map_err(|e| Chyba::Json(e.to_string()))?;
        let soubor: SouborOdvolanych =
            serde_json::from_value(data.clone()).map_err(|e| Chyba::Json(e.to_string()))?;
        if soubor.druh != DRUH_ODVOLANYCH {
            return Err(Chyba::SpatnyDruh);
        }
        if soubor.format > FORMAT {
            return Err(Chyba::NovejsiFormat {
                nalezeno: soubor.format,
                podporovano: FORMAT,
            });
        }
        let bajty = kanonicky(&bez_podpisu(&data))?.into_bytes();
        crate::overeni::overit_nekterym(&bajty, &soubor.podpis, koreny)?;
        Ok(Self {
            aktualizovano: Some(soubor.aktualizovano),
            klice: soubor.klice,
        })
    }

    /// Den, ke kterému je seznam aktuální (`None` u prázdného).
    ///
    /// [en] The day the list is current at (`None` for an empty one).
    pub fn aktualizovano(&self) -> Option<Datum> {
        self.aktualizovano
    }

    /// Je tento seznam novější než druhý? (Prázdný je nejstarší.)
    ///
    /// [en] Is this list newer than the other? (An empty one is the oldest.)
    pub fn je_novejsi_nez(&self, jiny: &Self) -> bool {
        self.aktualizovano > jiny.aktualizovano
    }

    /// Všechny odvolané klíče.
    ///
    /// [en] All revoked keys.
    pub fn klice(&self) -> &[OdvolanyKlic] {
        &self.klice
    }

    /// Záznam o odvolání klíče s daným ID, je-li odvolaný.
    ///
    /// [en] The revocation record of the key with the given ID, if it is revoked.
    pub fn najdi(&self, id: &str) -> Option<&OdvolanyKlic> {
        self.klice.iter().find(|k| k.id.eq_ignore_ascii_case(id))
    }
}
