//! Podpisy a certifikáty LogicFlow: formáty, ověřování a otisk klíče.
//!
//! Podpisy jsou **Ed25519 ve formátu Minisign** (eliptická křivka Curve25519), takže je jde
//! ověřit i bez LogicFlow příkazem `minisign -V`. Důvěra vychází z **kořenového klíče**, jehož
//! veřejná část je zabudovaná v programu: kořen podepisuje **certifikáty** (`.lfcert`) klíčů
//! vydání, knihovny obvodů a učitelů a **seznam odvolaných klíčů**; ostatní klíče podepisují
//! soubory. Popis formátů je v `docs/formaty/podpisy.md`.
//!
//! Knihovna **neumí číst soubory ani zjistit čas** (musí jít přeložit pro WebAssembly):
//! texty i dnešní datum jí předává aplikace. Podepisování a vytváření klíčů je za volbou
//! `podepisovani` a v LogicFlow se nepřekládá.
//!
//! [en] Signatures and certificates of LogicFlow: formats, verification and the key
//! fingerprint.
//!
//! Signatures are **Ed25519 in the Minisign format** (the Curve25519 elliptic curve), so they
//! can also be verified without LogicFlow with `minisign -V`. Trust comes from the **root
//! key**, whose public part is built into the program: the root signs the **certificates**
//! (`.lfcert`) of the release key, the circuit library key and teacher keys, and the **list of
//! revoked keys**; the other keys sign files. The formats are described in
//! `docs/formaty/podpisy.md`.
//!
//! The library **cannot read files or get the time** (it must compile for WebAssembly): the
//! application passes it the texts and today's date. Signing and key generation are behind the
//! `podepisovani` feature and are not compiled into LogicFlow.

mod algoritmus;
mod certifikat;
mod chyba;
mod datum;
mod kanonicky;
mod klic;
mod odvolani;
mod overeni;
#[cfg(feature = "podepisovani")]
pub mod podepisovani;

pub use algoritmus::Algoritmus;
pub use certifikat::{Certifikat, OvereneCertifikat, Role};
pub use chyba::Chyba;
pub use datum::Datum;
pub use kanonicky::{bez_podpisu, kanonicky};
pub use klic::VerejnyKlic;
pub use odvolani::{Odvolane, OdvolanyKlic};
pub use overeni::{Overeno, datum_podpisu, overit_korenem, overit_podpis};

/// Nejvyšší verze formátu certifikátu a seznamu odvolaných klíčů, kterou knihovna zná.
/// Soubor s vyšší verzí odmítne (starší program by ho jinak mohl pochopit jinak).
///
/// [en] The highest format version of the certificate and the revocation list this library
/// knows. A file with a higher version is rejected (an older program might understand it
/// differently).
pub const FORMAT: u32 = 1;

/// Hodnota pole `type` v certifikátu.
///
/// [en] Value of the `type` field in a certificate.
pub const DRUH_CERTIFIKATU: &str = "logicflow-certificate";

/// Hodnota pole `type` v seznamu odvolaných klíčů.
///
/// [en] Value of the `type` field in the revocation list.
pub const DRUH_ODVOLANYCH: &str = "logicflow-revocations";
