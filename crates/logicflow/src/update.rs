//! Kontrola aktualizací: jednou denně (a na požádání) stáhne malý soubor
//! `latest.json`, který workflow Vydání připojí ke každému vydání, a porovná
//! verzi s verzí programu.
//!
//! Soubor se stahuje přes `releases/latest/download`, ne přes GitHub API – to
//! bez přihlášení povolí jen 60 dotazů za hodinu z jedné adresy a celá učebna
//! sdílí jednu. Stahuje se na samostatném vlákně s krátkým časovým limitem;
//! bez připojení se nic neukáže. Neodesílá se nic kromě běžného požadavku na
//! soubor (žádná telemetrie, žádný identifikátor). Program se sám nepřepisuje –
//! nabídne jen odkaz ke stažení.
//!
//! [en] Update check: once a day (and on request) downloads the small `latest.json`
//! file the release workflow attaches to every release and compares its version with
//! the program version.
//!
//! The file is downloaded via `releases/latest/download`, not the GitHub API – that
//! allows only 60 unauthenticated requests per hour per address and a whole classroom
//! shares one. It is downloaded on a separate thread with a short timeout; without a
//! connection nothing is shown. Nothing is sent except the ordinary request for the
//! file (no telemetry, no identifier). The program does not overwrite itself – it
//! only offers a download link.

use std::collections::HashMap;
use std::sync::mpsc;

use serde::Deserialize;

use crate::i18n::Lang;

/// Adresa souboru s informací o nejnovějším vydání.
///
/// [en] Address of the file with information about the latest release.
pub const LATEST_URL: &str =
    "https://github.com/SJFidrmuc/LogicFlow/releases/latest/download/latest.json";

/// Verze běžícího programu.
///
/// [en] Version of the running program.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// Je cesta k programu uvnitř složky `WindowsApps`? Tam Windows instaluje balíčky MSIX
/// (tedy i verzi z Microsoft Storu); zpětná i dopředná lomítka jsou rovnocenná.
///
/// [en] Is the path to the program inside a `WindowsApps` folder? That is where Windows
/// installs MSIX packages (so also the Microsoft Store version); both kinds of slashes are
/// equivalent.
pub fn in_windows_apps(path: &std::path::Path) -> bool {
    path.components()
        .any(|c| c.as_os_str().eq_ignore_ascii_case("WindowsApps"))
}

/// Běží program jako balíček z Microsoft Storu? Pak aktualizace zajišťuje obchod, takže
/// se kontrola nové verze na GitHubu nespouští a její nabídky se neukazují.
///
/// [en] Is the program running as a Microsoft Store package? Then the Store takes care of
/// updates, so the check for a new version on GitHub does not run and its menu items and
/// setting are not shown.
pub fn managed_by_store() -> bool {
    static STORE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *STORE.get_or_init(|| {
        cfg!(windows)
            && std::env::current_exe()
                .map(|p| in_windows_apps(&p))
                .unwrap_or(false)
    })
}

/// Informace o nejnovějším vydání (obsah `latest.json`).
///
/// [en] Information about the latest release (content of `latest.json`).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Latest {
    /// Číslo verze, např. „0.4.0“.
    ///
    /// [en] Version number, e.g. "0.4.0".
    pub version: String,
    /// Datum vydání (RRRR-MM-DD).
    ///
    /// [en] Release date (YYYY-MM-DD).
    #[serde(default)]
    pub date: Option<String>,
    /// Stránka vydání na GitHubu.
    ///
    /// [en] The release page on GitHub.
    #[serde(default)]
    pub page: String,
    /// Hlavní novinky podle jazyka („cs“, „en“).
    ///
    /// [en] Main news by language ("cs", "en").
    #[serde(default)]
    pub notes: HashMap<String, Vec<String>>,
    /// Odkazy na balíčky podle platformy („windows-x64“…).
    ///
    /// [en] Links to the packages by platform ("windows-x64"…).
    #[serde(default)]
    pub packages: HashMap<String, String>,
}

impl Latest {
    /// Přečte `latest.json`.
    ///
    /// [en] Reads `latest.json`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let l: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if version_numbers(&l.version).is_none() {
            return Err(format!("bad version: {}", l.version));
        }
        Ok(l)
    }

    /// Novinky v jazyce rozhraní (jinak v druhém jazyce).
    ///
    /// [en] News in the interface language (otherwise in the other language).
    pub fn notes(&self, lang: Lang) -> &[String] {
        let (first, second) = match lang.base() {
            Lang::Cs | Lang::Ext(_) => ("cs", "en"),
            Lang::En => ("en", "cs"),
        };
        self.notes
            .get(first)
            .filter(|n| !n.is_empty())
            .or_else(|| self.notes.get(second))
            .map_or(&[], Vec::as_slice)
    }

    /// Odkaz ke stažení: balíček pro tento systém, jinak stránka vydání.
    ///
    /// [en] Download link: the package for this system, otherwise the release page.
    pub fn download_url(&self) -> String {
        platform()
            .and_then(|p| self.packages.get(p))
            .cloned()
            .unwrap_or_else(|| self.page_url())
    }

    /// Stránka vydání (záložně stránka všech vydání).
    ///
    /// [en] The release page (falling back to the page of all releases).
    pub fn page_url(&self) -> String {
        if self.page.is_empty() {
            format!("{}/releases/latest", crate::app::REPOSITORY)
        } else {
            self.page.clone()
        }
    }

    /// Je tato verze novější než běžící program?
    ///
    /// [en] Is this version newer than the running program?
    pub fn is_newer(&self) -> bool {
        is_newer(&self.version, CURRENT)
    }
}

/// Číslo verze z textu – tolerantně k tvaru tagu (`0.4.0`, `v0.4.0`,
/// `LogicFlow-v.0.3.0`): první trojice čísel oddělených tečkou.
///
/// [en] Version number from text – tolerant to the tag shape (`0.4.0`, `v0.4.0`,
/// `LogicFlow-v.0.3.0`): the first triple of numbers separated by dots.
pub fn version_numbers(text: &str) -> Option<(u32, u32, u32)> {
    let bytes = text.as_bytes();
    (0..bytes.len())
        .filter(|&i| bytes[i].is_ascii_digit() && (i == 0 || !bytes[i - 1].is_ascii_digit()))
        .find_map(|i| {
            let mut parts = text[i..]
                .split(|c: char| !c.is_ascii_digit() && c != '.')
                .next()?
                .split('.');
            let a = parts.next()?.parse().ok()?;
            let b = parts.next()?.parse().ok()?;
            let c = parts.next()?.parse().ok()?;
            Some((a, b, c))
        })
}

/// Je verze `latest` novější než `current`?
///
/// [en] Is version `latest` newer than `current`?
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (version_numbers(latest), version_numbers(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

/// Název platformy jako u balíčků vydání.
///
/// [en] Platform name as in the release packages.
pub fn platform() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("windows-x64")
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        Some("windows-arm64")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("macos-arm64")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some("macos-x64")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("linux-x64")
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        Some("raspberry-pi-arm64")
    } else {
        None
    }
}

/// Dnešní datum (UTC) ve tvaru RRRR-MM-DD.
///
/// [en] Today's date (UTC) in the YYYY-MM-DD form.
pub fn today() -> String {
    let secs = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, m, d) = civil_from_days((secs / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Datum RRRR-MM-DD pro zobrazení: česky „15. 1. 2027“, anglicky beze změny.
///
/// [en] A YYYY-MM-DD date for display: in Czech "15. 1. 2027", in English unchanged.
pub fn date_text(date: &str, lang: Lang) -> String {
    let parts: Vec<u32> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    match (lang, parts.as_slice()) {
        (Lang::Cs, [y, m, d]) => format!("{d}. {m}. {y}"),
        _ => date.to_owned(),
    }
}

/// Kalendářní datum z počtu dní od 1. 1. 1970 (algoritmus H. Hinnanta).
///
/// [en] Calendar date from the number of days since 1 Jan 1970 (H. Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// Výsledek jedné kontroly.
///
/// [en] Result of one check.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Je k dispozici novější verze.
    ///
    /// [en] A newer version is available.
    Newer(Latest),
    /// Program je aktuální.
    ///
    /// [en] The program is up to date.
    UpToDate,
    /// Soubor s informací o verzi na serveru zatím není (vydání bez `latest.json`).
    ///
    /// [en] The version information file is not on the server yet (a release without `latest.json`).
    NotPublished,
    /// Kontrola selhala (bez připojení, chyba serveru).
    ///
    /// [en] The check failed (no connection, server error).
    Failed(String),
}

/// Chyba „soubor nenalezen“ (404) – vydání zatím nemá `latest.json`.
///
/// [en] The "file not found" error (404) – the release has no `latest.json` yet.
const NOT_PUBLISHED: &str = "404";

/// Probíhající kontrola na pozadí.
///
/// [en] A check running in the background.
pub struct Pending {
    /// Výsledek z vlákna.
    ///
    /// [en] The result from the thread.
    rx: mpsc::Receiver<Result<Latest, String>>,
    /// Spustil ji uživatel ručně (ukáže se i výsledek „aktuální“ a chyba)?
    ///
    /// [en] Did the user start it manually (the "up to date" result and errors are shown too)?
    pub manual: bool,
}

impl Pending {
    /// Spustí stažení `latest.json` na samostatném vlákně.
    ///
    /// [en] Starts downloading `latest.json` on a separate thread.
    pub fn start(manual: bool) -> Self {
        let (tx, rx) = mpsc::channel();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let _ = tx.send(download().and_then(|t| Latest::parse(&t)));
        });
        #[cfg(target_arch = "wasm32")]
        let _ = tx.send(Err("not available on the web".to_owned()));
        Self { rx, manual }
    }

    /// Hotový výsledek, pokud už je (jinak `None`).
    ///
    /// [en] The finished result if it is there (otherwise `None`).
    pub fn poll(&self) -> Option<Outcome> {
        match self.rx.try_recv() {
            Ok(Ok(latest)) if latest.is_newer() => Some(Outcome::Newer(latest)),
            Ok(Ok(_)) => Some(Outcome::UpToDate),
            Ok(Err(e)) if e == NOT_PUBLISHED => Some(Outcome::NotPublished),
            Ok(Err(e)) => Some(Outcome::Failed(e)),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Outcome::Failed("no result".to_owned())),
        }
    }
}

/// Stáhne `latest.json` (časový limit 10 s, certifikáty ze systému, proxy z prostředí
/// a v systému Windows i z jeho nastavení).
///
/// [en] Downloads `latest.json` (10 s timeout, certificates from the system, proxy from
/// the environment and on Windows also from its settings).
#[cfg(not(target_arch = "wasm32"))]
fn download() -> Result<String, String> {
    use ureq::tls::{RootCerts, TlsConfig};
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(10)))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .user_agent(format!("LogicFlow/{CURRENT}"))
        .build()
        .into();
    agent
        .get(LATEST_URL)
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(404) => NOT_PUBLISHED.to_owned(),
            e => e.to_string(),
        })?
        .body_mut()
        .with_config()
        .limit(64 * 1024)
        .read_to_string()
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    /// Balíček MSIX je ve složce `WindowsApps`, obyčejná složka ne.
    ///
    /// [en] An MSIX package is in a `WindowsApps` folder, an ordinary folder is not.
    #[test]
    fn store_package_is_detected_by_path() {
        use std::path::Path;
        assert!(in_windows_apps(Path::new(
            "C:/Program Files/WindowsApps/Fidrmuc.LogicFlow_1.4.0.0_x64__abc123/logicflow.exe"
        )));
        assert!(in_windows_apps(Path::new(
            "c:/program files/windowsapps/x/logicflow.exe"
        )));
        assert!(!in_windows_apps(Path::new(
            "C:/Users/Jan/Downloads/logicflow.exe"
        )));
        assert!(!in_windows_apps(Path::new(
            "C:/Program Files/WindowsAppsX/logicflow.exe"
        )));
    }

    use super::*;

    #[test]
    fn versions_are_read_tolerantly() {
        assert_eq!(version_numbers("0.4.0"), Some((0, 4, 0)));
        assert_eq!(version_numbers("v0.10.2"), Some((0, 10, 2)));
        assert_eq!(version_numbers("LogicFlow-v.0.3.0"), Some((0, 3, 0)));
        assert_eq!(version_numbers("prubezne"), None);
        assert_eq!(version_numbers("1.2"), None);
        assert!(is_newer("0.4.0", "0.3.1"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.3.1", "0.3.1"));
        assert!(!is_newer("0.3.0", "0.3.1"));
        assert!(!is_newer("nesmysl", "0.3.1"));
    }

    #[test]
    fn latest_json_from_the_release_script() {
        let text = r#"{
            "format": 1, "version": "99.0.0", "date": "2027-09-01",
            "notes": {"cs": ["Sběrnice"], "en": ["Buses"]},
            "page": "https://github.com/SJFidrmuc/LogicFlow/releases/tag/v99.0.0",
            "packages": {"linux-x64": "https://x/LogicFlow-99.0.0-linux-x64.tar.gz"},
            "neznamy_klic": true
        }"#;
        let l = Latest::parse(text).unwrap();
        assert!(l.is_newer());
        assert_eq!(l.notes(Lang::Cs), ["Sběrnice"]);
        assert_eq!(l.notes(Lang::En), ["Buses"]);
        assert!(l.page_url().ends_with("v99.0.0"));
        // Balíček pro jinou platformu chybí → stránka vydání.
        // [en] The package for another platform is missing → the release page.
        if platform() != Some("linux-x64") {
            assert_eq!(l.download_url(), l.page_url());
        }
        assert!(Latest::parse("{\"version\": \"x\"}").is_err());
        assert!(Latest::parse("<html>").is_err());
    }

    #[test]
    fn notes_fall_back_to_the_other_language() {
        let mut l = Latest {
            version: "1.0.0".into(),
            ..Latest::default()
        };
        assert!(l.notes(Lang::Cs).is_empty());
        l.notes.insert("en".into(), vec!["Buses".into()]);
        assert_eq!(l.notes(Lang::Cs), ["Buses"]);
    }

    #[test]
    fn calendar_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_513), (2026, 3, 1));
        assert_eq!(civil_from_days(20_786), (2026, 11, 29));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(today().len(), 10);
        assert_eq!(date_text("2027-01-15", Lang::Cs), "15. 1. 2027");
        assert_eq!(date_text("2027-01-15", Lang::En), "2027-01-15");
        assert_eq!(date_text("nevím", Lang::Cs), "nevím");
    }
}
