use sha2::{Digest, Sha256};

use crate::algoritmus::Algoritmus;
use crate::chyba::Chyba;

/// Abeceda otisku: 32 znaků bez snadno zaměnitelných (0/O, 1/I).
///
/// [en] Fingerprint alphabet: 32 characters without easily confused ones (0/O, 1/I).
const ABECEDA: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Počet znaků otisku (po 5 bitech): 20 znaků = 100 bitů.
///
/// [en] Number of fingerprint characters (5 bits each): 20 characters = 100 bits.
const ZNAKU_OTISKU: usize = 20;

/// Veřejný klíč. Dnes jediný druh: Ed25519 ve formátu Minisign (text začínající `RWQ`);
/// uvnitř je výčet podle algoritmu, aby šly později přidat další druhy (viz [`Algoritmus`]).
///
/// [en] A public key. Only one kind today: Ed25519 in the Minisign format (text starting with
/// `RWQ`); inside is an enum by algorithm so other kinds can be added later (see
/// [`Algoritmus`]).
#[derive(Clone, Debug)]
pub struct VerejnyKlic {
    text: String,
    id: [u8; 8],
    jadro: Jadro,
}

/// Obsah klíče podle algoritmu.
///
/// [en] The key content by algorithm.
#[derive(Clone, Debug)]
enum Jadro {
    Ed25519 {
        bajty: [u8; 32],
        overovac: minisign_verify::PublicKey,
    },
}

impl VerejnyKlic {
    /// Načte klíč z textu: buď samotný řádek `RWQ…`, nebo celý soubor `.pub` z Minisign
    /// (s řádkem `untrusted comment:`).
    ///
    /// [en] Reads a key from text: either the bare `RWQ…` line, or a whole Minisign `.pub`
    /// file (with the `untrusted comment:` line).
    pub fn z_textu(text: &str) -> Result<Self, Chyba> {
        let radek = text
            .lines()
            .map(str::trim)
            .find(|r| !r.is_empty() && !r.starts_with("untrusted comment:"))
            .ok_or(Chyba::NeplatnyKlic)?;
        let bin = dekoduj_base64(radek).ok_or(Chyba::NeplatnyKlic)?;
        // 2 bajty algoritmu („Ed“), 8 bajtů ID klíče, 32 bajtů klíče.
        // [en] 2 bytes of algorithm (“Ed”), 8 bytes of key ID, 32 bytes of key.
        if bin.len() != 42 || bin[0..2] != *b"Ed" {
            return Err(Chyba::NeplatnyKlic);
        }
        let overovac =
            minisign_verify::PublicKey::from_base64(radek).map_err(|_| Chyba::NeplatnyKlic)?;
        let mut id = [0u8; 8];
        id.copy_from_slice(&bin[2..10]);
        let mut bajty = [0u8; 32];
        bajty.copy_from_slice(&bin[10..42]);
        Ok(Self {
            text: radek.to_string(),
            id,
            jadro: Jadro::Ed25519 { bajty, overovac },
        })
    }

    /// Algoritmus klíče.
    ///
    /// [en] The algorithm of the key.
    pub fn algoritmus(&self) -> Algoritmus {
        match self.jadro {
            Jadro::Ed25519 { .. } => Algoritmus::Ed25519,
        }
    }

    /// Ověří podpis `podpis` dat `data` tímto klíčem (rozhodnutí o důvěře dělá volající).
    ///
    /// [en] Verifies the signature `podpis` of `data` with this key (the caller decides on
    /// trust).
    pub(crate) fn overit_data(
        &self,
        data: &[u8],
        podpis: &minisign_verify::Signature,
    ) -> Result<(), minisign_verify::Error> {
        match &self.jadro {
            Jadro::Ed25519 { overovac, .. } => overovac.verify(data, podpis, false),
        }
    }

    /// Klíč v textové podobě (řádek `RWQ…`).
    ///
    /// [en] The key in text form (the `RWQ…` line).
    pub fn text(&self) -> &str {
        &self.text
    }

    /// ID klíče: 8 bajtů z klíče Minisign jako 16 velkých šestnáctkových číslic. Podpis nese
    /// totéž ID, takže se k němu najde klíč; ID samo nic nedokazuje.
    ///
    /// [en] The key ID: the 8 bytes of the Minisign key as 16 upper-case hexadecimal digits.
    /// The signature carries the same ID, so the key can be found for it; the ID proves
    /// nothing by itself.
    pub fn id(&self) -> String {
        self.id.iter().map(|b| format!("{b:02X}")).collect()
    }

    /// Otisk klíče pro porovnání očima: `LF-XXXX-XXXX-XXXX-XXXX-XXXX` (100 bitů z SHA-256
    /// klíče). Zveřejňuje se v nápovědě, v README a na webu, aby šlo ověřit, že program zná
    /// pravý kořenový klíč. Je dost dlouhý na to, aby se k němu nedal vyrobit jiný klíč
    /// se stejným otiskem.
    ///
    /// [en] The key fingerprint for comparing by eye: `LF-XXXX-XXXX-XXXX-XXXX-XXXX` (100 bits
    /// of the key's SHA-256). It is published in the help, the README and on the website so
    /// that anyone can check that the program knows the genuine root key. It is long enough
    /// that no other key with the same fingerprint can be made.
    pub fn otisk(&self) -> String {
        let Jadro::Ed25519 { bajty, .. } = &self.jadro;
        let mut hash = Sha256::new();
        hash.update(b"LogicFlow otisk klice v1\0");
        hash.update(bajty);
        let souhrn = hash.finalize();
        let mut vystup = String::from("LF");
        let (mut zasobnik, mut bitu) = (0u32, 0u32);
        let mut znaku = 0;
        for bajt in souhrn {
            zasobnik = (zasobnik << 8) | u32::from(bajt);
            bitu += 8;
            while bitu >= 5 && znaku < ZNAKU_OTISKU {
                bitu -= 5;
                if znaku % 4 == 0 {
                    vystup.push('-');
                }
                vystup.push(ABECEDA[((zasobnik >> bitu) & 31) as usize] as char);
                znaku += 1;
            }
        }
        vystup
    }

    /// Je to tentýž klíč?
    ///
    /// [en] Is it the same key?
    pub fn je_stejny(&self, jiny: &Self) -> bool {
        let (Jadro::Ed25519 { bajty: a, .. }, Jadro::Ed25519 { bajty: b, .. }) =
            (&self.jadro, &jiny.jadro);
        self.id == jiny.id && a == b
    }
}

/// Dekóduje základní Base64 (s doplněním `=` nebo bez); `None` při jakémkoli jiném znaku.
///
/// [en] Decodes standard Base64 (with or without `=` padding); `None` for any other character.
fn dekoduj_base64(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=');
    let mut vystup = Vec::with_capacity(text.len() * 3 / 4);
    let (mut zasobnik, mut bitu) = (0u32, 0u32);
    for znak in text.bytes() {
        let hodnota = match znak {
            b'A'..=b'Z' => znak - b'A',
            b'a'..=b'z' => znak - b'a' + 26,
            b'0'..=b'9' => znak - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        zasobnik = (zasobnik << 6) | u32::from(hodnota);
        bitu += 6;
        if bitu >= 8 {
            bitu -= 8;
            vystup.push((zasobnik >> bitu) as u8);
            zasobnik &= (1 << bitu) - 1;
        }
    }
    Some(vystup)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pevný zkušební klíč; ID a otisk byly spočítány nezávisle (Python, SHA-256 s předponou
    /// `LogicFlow otisk klice v1\0`). Změna výsledku znamená změnu formátu otisku.
    ///
    /// [en] A fixed test key; the ID and fingerprint were computed independently (Python,
    /// SHA-256 with the prefix `LogicFlow otisk klice v1\0`). A changed result means a changed
    /// fingerprint format.
    const KLIC: &str = "RWTjOsBKaYGek+Lwl2RgEt6ropqKU/ZqD7nw+7y+7ICBRb/czDI1TL84";

    #[test]
    fn id_a_otisk_zname_hodnoty() {
        let k = VerejnyKlic::z_textu(KLIC).unwrap();
        assert_eq!(k.id(), "E33AC04A69819E93");
        assert_eq!(k.otisk(), "LF-DHDR-S8RT-HXP6-YPGE-UGRV");
        assert_eq!(k.text(), KLIC);
    }

    #[test]
    fn nacte_cely_soubor_pub() {
        let soubor = format!("untrusted comment: minisign public key: E33AC04A69819E93\n{KLIC}\n");
        let k = VerejnyKlic::z_textu(&soubor).unwrap();
        assert!(k.je_stejny(&VerejnyKlic::z_textu(KLIC).unwrap()));
    }

    #[test]
    fn odmitne_spatny_klic() {
        for t in [
            "",
            "untrusted comment: x\n",
            "RWQ",
            &KLIC[..KLIC.len() - 4],
            "!!!",
            // Jiný algoritmus než „Ed“.
            // [en] An algorithm other than “Ed”.
            "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA==",
        ] {
            assert_eq!(
                VerejnyKlic::z_textu(t).unwrap_err(),
                Chyba::NeplatnyKlic,
                "{t}"
            );
        }
    }

    #[test]
    fn otisk_ma_pevny_tvar() {
        let o = VerejnyKlic::z_textu(KLIC).unwrap().otisk();
        assert_eq!(o.len(), 2 + 5 * 5);
        for skupina in o.split('-').skip(1) {
            assert_eq!(skupina.len(), 4);
            assert!(skupina.bytes().all(|c| ABECEDA.contains(&c)), "{o}");
        }
    }

    #[test]
    fn jiny_klic_ma_jiny_otisk() {
        let a = VerejnyKlic::z_textu(KLIC).unwrap();
        let mut ostatni = KLIC.to_string();
        ostatni.replace_range(30..31, if &KLIC[30..31] == "A" { "B" } else { "A" });
        let b = VerejnyKlic::z_textu(&ostatni).unwrap();
        assert_ne!(a.otisk(), b.otisk());
        assert!(!a.je_stejny(&b));
    }
}
