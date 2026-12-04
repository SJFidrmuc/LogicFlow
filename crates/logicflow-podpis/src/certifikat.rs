use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::algoritmus::Algoritmus;
use crate::chyba::Chyba;
use crate::datum::Datum;
use crate::kanonicky::{POLE_PODPISU, bez_podpisu, kanonicky};
use crate::klic::VerejnyKlic;
use crate::{DRUH_CERTIFIKATU, FORMAT};

/// K čemu smí klíč s certifikátem sloužit.
///
/// [en] What a key with a certificate may be used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// Klíč vydání (podepisuje `latest.json`, `SHA256SUMS` a knihovny z GitHubu).
    ///
    /// [en] The release key (signs `latest.json`, `SHA256SUMS` and the libraries from GitHub).
    #[serde(rename = "vydani")]
    Vydani,
    /// Klíč online knihovny obvodů (podepisuje schválené obvody).
    ///
    /// [en] The key of the online circuit library (signs approved circuits).
    #[serde(rename = "knihovna-obvodu")]
    KnihovnaObvodu,
    /// Klíč učitele (podepisuje školní knihovny a zadání).
    ///
    /// [en] A teacher key (signs school libraries and assignments).
    #[serde(rename = "ucitel")]
    Ucitel,
}

impl Role {
    /// Hodnota v souboru.
    ///
    /// [en] The value in the file.
    pub fn klic(self) -> &'static str {
        match self {
            Self::Vydani => "vydani",
            Self::KnihovnaObvodu => "knihovna-obvodu",
            Self::Ucitel => "ucitel",
        }
    }
}

/// Certifikát `.lfcert`: potvrzení kořenového klíče, že veřejný klíč patří danému vydavateli,
/// po určenou dobu a v dané roli. Podpis kořene je v poli `podpis` a vztahuje se na kanonický
/// zápis zbytku dokumentu, takže se zachovají i pole z novějších verzí.
///
/// Z textu se čte funkcí [`Certifikat::z_json`], která **nic neověřuje**; důvěryhodný je až
/// výsledek [`Certifikat::overit`].
///
/// [en] A `.lfcert` certificate: the root key's confirmation that a public key belongs to a
/// given publisher for a given period and in a given role. The root signature is in the
/// `podpis` field and covers the canonical form of the rest of the document, so fields from
/// newer versions are covered too.
///
/// It is read from text by [`Certifikat::z_json`], which **verifies nothing**; only the
/// result of [`Certifikat::overit`] is trustworthy.
#[derive(Clone, Debug, PartialEq)]
pub struct Certifikat {
    /// Verze formátu.
    ///
    /// [en] Format version.
    pub format: u32,
    /// ID klíče (viz [`VerejnyKlic::id`]).
    ///
    /// [en] Key ID (see [`VerejnyKlic::id`]).
    pub id: String,
    /// Algoritmus klíče (pole `algoritmus`; když chybí, je to Ed25519).
    ///
    /// [en] The key algorithm (the `algoritmus` field; Ed25519 when missing).
    pub algoritmus: Algoritmus,
    /// Veřejný klíč (řádek `RWQ…`).
    ///
    /// [en] The public key (the `RWQ…` line).
    pub klic: String,
    /// Jméno vydavatele (u učitele s titulem).
    ///
    /// [en] Publisher name (with title for a teacher).
    pub jmeno: String,
    /// Škola nebo organizace.
    ///
    /// [en] School or organisation.
    pub skola: Option<String>,
    /// E-mail (u učitele se souhlasem se zveřejněním).
    ///
    /// [en] E-mail (for a teacher, with consent to publication).
    pub email: Option<String>,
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
    /// Podpis kořenového klíče (text Minisign).
    ///
    /// [en] The root key signature (Minisign text).
    pub podpis: String,
    /// Celý dokument tak, jak byl načten (základ podpisu).
    ///
    /// [en] The whole document as it was read (basis of the signature).
    data: Value,
}

/// Pole certifikátu, jak je v souboru; neznámá pole serde přeskočí.
///
/// [en] The fields of a certificate as in the file; serde skips unknown fields.
#[derive(Deserialize)]
struct SouborCertifikatu {
    format: u32,
    #[serde(rename = "type")]
    druh: String,
    id: String,
    #[serde(default)]
    algoritmus: Option<String>,
    klic: String,
    jmeno: String,
    #[serde(default)]
    skola: Option<String>,
    #[serde(default)]
    email: Option<String>,
    role: Role,
    platnost_od: Datum,
    platnost_do: Datum,
    podpis: String,
}

impl Certifikat {
    /// Přečte certifikát z textu JSON; kontroluje jen tvar (druh, verzi formátu, pole), ne
    /// podpis ani platnost.
    ///
    /// [en] Reads a certificate from JSON text; it checks only the shape (kind, format
    /// version, fields), not the signature or validity.
    pub fn z_json(text: &str) -> Result<Self, Chyba> {
        let data: Value = serde_json::from_str(text).map_err(|e| Chyba::Json(e.to_string()))?;
        let soubor: SouborCertifikatu =
            serde_json::from_value(data.clone()).map_err(|e| Chyba::Json(e.to_string()))?;
        if soubor.druh != DRUH_CERTIFIKATU {
            return Err(Chyba::SpatnyDruh);
        }
        if soubor.format > FORMAT {
            return Err(Chyba::NovejsiFormat {
                nalezeno: soubor.format,
                podporovano: FORMAT,
            });
        }
        let algoritmus = match &soubor.algoritmus {
            Some(a) => Algoritmus::z_textu(a)?,
            None => Algoritmus::default(),
        };
        Ok(Self {
            format: soubor.format,
            id: soubor.id,
            algoritmus,
            klic: soubor.klic,
            jmeno: soubor.jmeno,
            skola: soubor.skola,
            email: soubor.email,
            role: soubor.role,
            platnost_od: soubor.platnost_od,
            platnost_do: soubor.platnost_do,
            podpis: soubor.podpis,
            data,
        })
    }

    /// Veřejný klíč z certifikátu; ověřuje, že pole `id` odpovídá klíči.
    ///
    /// [en] The public key from the certificate; checks that the `id` field matches the key.
    pub fn verejny_klic(&self) -> Result<VerejnyKlic, Chyba> {
        let klic = VerejnyKlic::z_textu(&self.klic)?;
        if klic.algoritmus() != self.algoritmus {
            return Err(Chyba::NeplatnyKlic);
        }
        if klic.id() != self.id.to_uppercase() {
            return Err(Chyba::NesouhlasiId);
        }
        Ok(klic)
    }

    /// Bajty, které podepisuje kořenový klíč: kanonický zápis dokumentu bez pole `podpis`.
    ///
    /// [en] The bytes the root key signs: the canonical form of the document without the
    /// `podpis` field.
    pub fn podepisovana_data(&self) -> Result<Vec<u8>, Chyba> {
        Ok(kanonicky(&bez_podpisu(&self.data))?.into_bytes())
    }

    /// Ověří certifikát: platná délka platnosti, ID odpovídá klíči, v den `kdy` platí
    /// a podepsal ho některý z důvěryhodných kořenových klíčů.
    ///
    /// Odvolání se neposuzuje tady, ale ve [`crate::overit_podpis`], který má seznam odvolaných.
    ///
    /// [en] Verifies the certificate: the validity period is sound, the ID matches the key, it
    /// is valid on day `kdy` and one of the trusted root keys signed it.
    ///
    /// Revocation is not judged here but in [`crate::overit_podpis`], which has the revocation
    /// list.
    pub fn overit(&self, koreny: &[VerejnyKlic], kdy: Datum) -> Result<OvereneCertifikat, Chyba> {
        let klic = self.verejny_klic()?;
        if self.platnost_od > self.platnost_do {
            return Err(Chyba::NeplatnaPlatnost);
        }
        if kdy < self.platnost_od {
            return Err(Chyba::JesteNeplati {
                od: self.platnost_od,
            });
        }
        if kdy > self.platnost_do {
            return Err(Chyba::Vyprsel {
                do_: self.platnost_do,
            });
        }
        let data = self.podepisovana_data()?;
        crate::overeni::overit_nekterym(&data, &self.podpis, koreny)?;
        Ok(OvereneCertifikat {
            certifikat: self.clone(),
            klic,
        })
    }

    /// Je v dokumentu pole `podpis`? (Jinak by šlo o nepodepsaný návrh.)
    ///
    /// [en] Does the document have a `podpis` field? (Otherwise it would be an unsigned draft.)
    pub fn ma_podpis(&self) -> bool {
        self.data.get(POLE_PODPISU).is_some()
    }
}

/// Certifikát, který prošel [`Certifikat::overit`]: podepsal ho důvěryhodný kořen a v dané den
/// platí. Jen z něj se dá ověřit podpis souboru.
///
/// [en] A certificate that passed [`Certifikat::overit`]: a trusted root signed it and it is
/// valid on the given day. Only a file signature can be verified from it.
#[derive(Clone, Debug)]
pub struct OvereneCertifikat {
    certifikat: Certifikat,
    klic: VerejnyKlic,
}

impl OvereneCertifikat {
    /// Ověřený certifikát.
    ///
    /// [en] The verified certificate.
    pub fn certifikat(&self) -> &Certifikat {
        &self.certifikat
    }

    /// Jeho veřejný klíč.
    ///
    /// [en] Its public key.
    pub fn klic(&self) -> &VerejnyKlic {
        &self.klic
    }
}
