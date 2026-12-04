use crate::chyba::Chyba;

/// Algoritmus podpisu klíče. Dnes jediný: Ed25519 ve formátu Minisign. Výčet je
/// `#[non_exhaustive]`, aby šel později rozšířit (například o RSA nebo certifikáty X.509
/// v samostatné aplikaci), aniž by se měnilo současné rozhraní.
///
/// V certifikátu je to pole `algoritmus`; když chybí, platí `ed25519`. Neznámý algoritmus se
/// odmítne ([`Chyba::NepodporovanyAlgoritmus`]), nikdy se nepředpokládá.
///
/// [en] The signature algorithm of a key. Only one today: Ed25519 in the Minisign format. The
/// enum is `#[non_exhaustive]` so it can be extended later (for example with RSA or X.509
/// certificates in a separate application) without changing the current interface.
///
/// In a certificate it is the `algoritmus` field; when missing, `ed25519` applies. An unknown
/// algorithm is rejected ([`Chyba::NepodporovanyAlgoritmus`]), never assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Algoritmus {
    /// Ed25519 (Curve25519) ve formátu Minisign.
    ///
    /// [en] Ed25519 (Curve25519) in the Minisign format.
    #[default]
    Ed25519,
}

impl Algoritmus {
    /// Hodnota v souboru.
    ///
    /// [en] The value in the file.
    pub fn klic(self) -> &'static str {
        match self {
            Self::Ed25519 => "ed25519",
        }
    }

    /// Přečte hodnotu ze souboru (bez ohledu na velikost písmen).
    ///
    /// [en] Reads the value from a file (case-insensitive).
    pub fn z_textu(text: &str) -> Result<Self, Chyba> {
        match text.to_ascii_lowercase().as_str() {
            "ed25519" => Ok(Self::Ed25519),
            _ => Err(Chyba::NepodporovanyAlgoritmus(text.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vychozi_je_ed25519_a_neznamy_se_odmitne() {
        assert_eq!(Algoritmus::default(), Algoritmus::Ed25519);
        assert_eq!(Algoritmus::z_textu("Ed25519"), Ok(Algoritmus::Ed25519));
        assert_eq!(Algoritmus::Ed25519.klic(), "ed25519");
        assert_eq!(
            Algoritmus::z_textu("rsa-pss"),
            Err(Chyba::NepodporovanyAlgoritmus("rsa-pss".into()))
        );
    }
}
