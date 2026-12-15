//! Vloží nápovědu z `docs/napoveda/<jazyk>/src` do programu: vytvoří soubor
//! `napoveda.rs` se seznamem všech souborů Markdownu (`include_str!`) a obrázků
//! (`include_bytes!`). Nápověda je tak součástí programu a funguje beze změny i ve
//! webové verzi; jediným zdrojem textu zůstávají soubory v `docs/napoveda`.
//!
//! [en] Embeds the help from `docs/napoveda/<language>/src` into the program: creates
//! the file `napoveda.rs` with a list of all Markdown files (`include_str!`) and
//! images (`include_bytes!`). The help is thus part of the program and works unchanged
//! in the web version too; the files in `docs/napoveda` stay the only source of the text.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Jazyky nápovědy (složky v `docs/napoveda`).
///
/// [en] Help languages (folders in `docs/napoveda`).
const LANGUAGES: [&str; 2] = ["cs", "en"];

/// Soubory ve složce s danou příponou, seřazené podle názvu.
///
/// [en] Files in the folder with the given extension, sorted by name.
fn files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == ext))
                .collect()
        })
        .unwrap_or_default();
    list.sort();
    list
}

/// Vloží do programu pro Windows ikonu a údaje o verzi (zdroj prostředků `.rc`),
/// aby ikonu měl i samotný soubor `logicflow.exe` v Průzkumníku, na hlavním panelu
/// a v seznamu úloh. Ikona okna za běhu se kreslí zvlášť (`main.rs`). Jiné systémy
/// se nemění. Soubor `.ico` vzniká skriptem `scripts/ikona.py`.
///
/// [en] Embeds the icon and version information into the Windows program (an `.rc`
/// resource script) so that the `logicflow.exe` file itself has the icon in Explorer,
/// on the taskbar and in the task list. The window icon at run time is drawn
/// separately (`main.rs`). Other systems are unchanged. The `.ico` file is made by
/// the script `scripts/ikona.py`.
fn embed_windows_resources(manifest: &Path) {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let icon = manifest.join("assets").join("logicflow.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    // Cesta v souboru .rc musí mít zdvojená zpětná lomítka.
    // [en] The path in the .rc file needs doubled backslashes.
    let icon_path = icon.display().to_string().replace('\\', "\\\\");
    let version = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION");
    let mut numbers: Vec<u32> = version
        .split(['.', '-', '+'])
        .map_while(|p| p.parse().ok())
        .collect();
    numbers.resize(4, 0);
    let [a, b, c, d] = [numbers[0], numbers[1], numbers[2], numbers[3]];
    let rc = format!(
        "1 ICON \"{icon_path}\"\n\
         1 VERSIONINFO\n\
         FILEVERSION {a},{b},{c},{d}\n\
         PRODUCTVERSION {a},{b},{c},{d}\n\
         BEGIN\n\
         BLOCK \"StringFileInfo\"\n\
         BEGIN\n\
         BLOCK \"040504b0\"\n\
         BEGIN\n\
         VALUE \"ProductName\", \"LogicFlow\"\n\
         VALUE \"FileDescription\", \"LogicFlow\"\n\
         VALUE \"FileVersion\", \"{version}\"\n\
         VALUE \"ProductVersion\", \"{version}\"\n\
         VALUE \"InternalName\", \"logicflow\"\n\
         VALUE \"OriginalFilename\", \"logicflow.exe\"\n\
         VALUE \"LegalCopyright\", \"(c) Mgr. Stanislav Jan Fidrmuc, MIT\"\n\
         END\n\
         END\n\
         BLOCK \"VarFileInfo\"\n\
         BEGIN\n\
         VALUE \"Translation\", 0x405, 1200\n\
         END\n\
         END\n"
    );
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("logicflow.rc");
    std::fs::write(&out, rc).expect("zápis logicflow.rc");
    embed_resource::compile(&out, embed_resource::NONE)
        .manifest_required()
        .expect("vložení ikony do programu");
}

/// Zapíše `napoveda.rs` do složky sestavení a řekne Cargu, kdy ho vytvořit znovu.
///
/// [en] Writes `napoveda.rs` into the build folder and tells Cargo when to create it again.
fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    embed_windows_resources(&manifest);
    let root = manifest.join("../../docs/napoveda");
    let mut texts = String::new();
    let mut images = String::new();
    for lang in LANGUAGES {
        let src = root.join(lang).join("src");
        println!("cargo:rerun-if-changed={}", src.display());
        for path in files(&src, "md") {
            let name = path.file_name().unwrap().to_string_lossy();
            let abs = path.canonicalize().expect("soubor nápovědy");
            writeln!(texts, "    (\"{lang}/{name}\", include_str!({abs:?})),").unwrap();
        }
        let pictures = src.join("obrazky");
        println!("cargo:rerun-if-changed={}", pictures.display());
        for path in files(&pictures, "png") {
            let name = path.file_name().unwrap().to_string_lossy();
            let abs = path.canonicalize().expect("obrázek nápovědy");
            writeln!(
                images,
                "    (\"{lang}/obrazky/{name}\", include_bytes!({abs:?})),"
            )
            .unwrap();
        }
    }
    let code = format!(
        "/// Soubory nápovědy: cesta `jazyk/soubor.md` a text.\n\
         ///\n\
         /// [en] Help files: path `language/file.md` and text.\n\
         pub static TEXTS: &[(&str, &str)] = &[\n{texts}];\n\n\
         /// Obrázky nápovědy: cesta `jazyk/obrazky/soubor.png` a obsah.\n\
         ///\n\
         /// [en] Help images: path `language/obrazky/file.png` and content.\n\
         pub static IMAGES: &[(&str, &[u8])] = &[\n{images}];\n"
    );
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("napoveda.rs");
    std::fs::write(out, code).expect("zápis napoveda.rs");
}
