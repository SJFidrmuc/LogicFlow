//! Okno Exportovat do knihovny: zapíše podobvod projektu (i s podobvody, které
//! používá) do osobní knihovny nebo do sdílené složky, která není jen pro čtení.
//!
//! Podobvod, který z cílové knihovny pochází (záznam původu), jde uložit jako
//! novou verzi téhož prvku, nebo jako nový prvek. Samotný zápis prvků dělá jádro
//! ([`Library::export`]); soubory čte a zapisuje modul [`crate::libraries`].
//!
//! [en] The Export to library window: writes a project subcircuit (together with the
//! subcircuits it uses) into a personal library or into a shared folder that is not
//! read-only.
//!
//! A subcircuit that comes from the target library (origin record) can be saved as a
//! new version of the same item, or as a new item. Writing the items is done by the
//! core ([`Library::export`]); files are read and written by [`crate::libraries`].

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use egui::RichText;
use logicflow_core::library::{
    CATEGORIES, DEFAULT_LICENSE, ExportMeta, ExportMode, Library, LibraryInfo, Translation,
    uid_from_random,
};

use crate::i18n::{Lang, T, tr};
use crate::libraries::{Libraries, Source};
use crate::project::{Project, today};
use crate::settings::Settings;
use logicflow_vzhled::colors;

/// Knihovna, do které jde zapisovat.
///
/// [en] A library that can be written to.
#[derive(Clone, Debug)]
pub struct Target {
    /// Soubor knihovny.
    ///
    /// [en] The library file.
    pub path: PathBuf,
    /// Druh zdroje pro záznam původu (`personal`, `shared`).
    ///
    /// [en] Kind of source for the origin record (`personal`, `shared`).
    pub source: &'static str,
    /// Knihovna, jak byla načtena do panelu (před zápisem se načte znovu ze souboru).
    ///
    /// [en] The library as loaded into the panel (it is read again from the file before writing).
    pub library: Library,
}

/// Zapisovatelné knihovny: osobní a ze sdílených složek, které nejsou jen pro čtení.
///
/// [en] Writable libraries: personal ones and those from shared folders that are not read-only.
pub fn targets(libs: &Libraries) -> Vec<Target> {
    libs.list
        .iter()
        .filter_map(|l| {
            match &l.source {
                Source::Personal(path) => Some((path.clone(), l.source.key())),
                Source::Shared {
                    file,
                    read_only: false,
                } => Some((file.clone(), l.source.key())),
                _ => None,
            }
            .map(|(path, source)| Target {
                path,
                source,
                library: l.library.clone(),
            })
        })
        .collect()
}

/// Co má aplikace udělat po vykreslení okna.
///
/// [en] What the application should do after drawing the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Nic, okno zůstává.
    ///
    /// [en] Nothing, the window stays.
    None,
    /// Zavřít okno.
    ///
    /// [en] Close the window.
    Close,
    /// Exportovat.
    ///
    /// [en] Export.
    Export,
}

/// Stav okna Exportovat do knihovny.
///
/// [en] State of the Export to library window.
#[derive(Clone, Debug)]
pub struct ExportWindow {
    /// Číslo exportovaného podobvodu v projektu.
    ///
    /// [en] Number of the exported subcircuit in the project.
    pub sub: u32,
    /// Počet podobvodů, které exportovaný podobvod (i nepřímo) používá.
    ///
    /// [en] Number of subcircuits the exported subcircuit uses (even indirectly).
    pub uses: usize,
    /// Zapisovatelné knihovny.
    ///
    /// [en] Writable libraries.
    pub targets: Vec<Target>,
    /// Vybraná knihovna (`None` = nová osobní knihovna).
    ///
    /// [en] Chosen library (`None` = a new personal library).
    pub choice: Option<usize>,
    /// Název nové osobní knihovny.
    ///
    /// [en] Name of the new personal library.
    pub new_name: String,
    /// Popis prvku.
    ///
    /// [en] Item description.
    pub meta: ExportMeta,
    /// Přeložený název (do angličtiny, v anglickém rozhraní do češtiny).
    ///
    /// [en] Translated name (into English, in the English interface into Czech).
    pub tr_name: String,
    /// Přeložený popis.
    ///
    /// [en] Translated description.
    pub tr_description: String,
    /// Nová verze, nebo nový prvek (jen když podobvod z vybrané knihovny pochází).
    ///
    /// [en] A new version or a new item (only when the subcircuit comes from the chosen library).
    pub mode: ExportMode,
    /// Hláška v okně (chybějící název, chyba zápisu).
    ///
    /// [en] Message in the window (missing name, write error).
    pub message: Option<String>,
}

/// Jazyk překladu v okně: v českém rozhraní angličtina, v anglickém čeština.
///
/// [en] Translation language in the window: English in the Czech interface, Czech in the English one.
pub fn translation_lang(lang: Lang) -> &'static str {
    match lang.base() {
        Lang::Cs | Lang::Ext(_) => "en",
        Lang::En => "cs",
    }
}

impl ExportWindow {
    /// Okno pro podobvod `sub`; předvyplní popis z prvku, ze kterého podobvod
    /// pochází, a autora a licenci z nastavení. `None`, když podobvod v projektu není.
    ///
    /// [en] Window for subcircuit `sub`; pre-fills the description from the item the
    /// subcircuit comes from, and the author and licence from the settings. `None`
    /// when the subcircuit is not in the project.
    pub fn new(
        project: &Project,
        sub: u32,
        libs: &Libraries,
        settings: &Settings,
        lang: Lang,
    ) -> Option<Self> {
        let (_, defs) = project.snapshot();
        let def = defs.iter().find(|d| d.id == sub)?;
        let uses = defs
            .iter()
            .filter(|d| d.id != sub && def.uses(d.id, &defs))
            .count();
        let targets = targets(libs);
        let license = if settings.license.trim().is_empty() {
            DEFAULT_LICENSE.to_owned()
        } else {
            settings.license.trim().to_owned()
        };
        let mut window = Self {
            sub,
            uses,
            choice: targets
                .iter()
                .position(|t| t.source == "personal")
                .or(if targets.is_empty() { None } else { Some(0) }),
            targets,
            new_name: tr(lang, T::LibExportNewDefault).to_owned(),
            meta: ExportMeta {
                name: def.name.clone(),
                category: other_category(lang),
                author: settings.author.trim().to_owned(),
                license,
                ..ExportMeta::default()
            },
            tr_name: String::new(),
            tr_description: String::new(),
            mode: ExportMode::NewItem,
            message: None,
        };
        // Podobvod z knihovny: popis z jejího prvku; ze zapisovatelné knihovny
        // se rovnou nabídne nová verze.
        // [en] A subcircuit from a library: the description from its item; from a
        // writable library a new version is offered right away.
        if let Some(pos) = window
            .targets
            .iter()
            .position(|t| t.library.linked_item(def).is_some())
        {
            window.choice = Some(pos);
            window.mode = ExportMode::NewVersion;
        }
        let source_item = libs
            .list
            .iter()
            .find_map(|l| l.library.linked_item(def).cloned());
        if let Some(item) = source_item {
            window.meta.category = item.category_name(lang.code());
            window.meta.description = item.description.clone();
            if !item.license.is_empty() {
                window.meta.license = item.license.clone();
            }
            if let Some(t) = item.translations.get(translation_lang(lang)) {
                window.tr_name = t.name.clone();
                window.tr_description = t.description.clone();
            }
        }
        Some(window)
    }

    /// Verze prvku ve vybrané knihovně, ze kterého podobvod pochází (`None` = podobvod
    /// z vybrané knihovny nepochází).
    ///
    /// [en] Version of the item in the chosen library the subcircuit comes from
    /// (`None` = the subcircuit does not come from the chosen library).
    pub fn linked_version(&self, project: &Project) -> Option<u32> {
        let target = self.targets.get(self.choice?)?;
        let def = project.subcircuit(self.sub)?;
        target.library.linked_item(def).map(|i| i.version)
    }

    /// Popis prvku pro jádro: překlad podle jazyka rozhraní.
    ///
    /// [en] Item description for the core: the translation according to the interface language.
    pub fn export_meta(&self, lang: Lang) -> ExportMeta {
        let mut meta = self.meta.clone();
        meta.translations.insert(
            translation_lang(lang).to_owned(),
            Translation {
                name: self.tr_name.clone(),
                description: self.tr_description.clone(),
            },
        );
        meta
    }

    /// Vykreslí okno.
    ///
    /// [en] Draws the window.
    pub fn show(&mut self, ctx: &egui::Context, project: &Project, lang: Lang) -> Action {
        let weak = |t: &str| RichText::new(t).small().color(colors::text_weak());
        let mut open = true;
        let mut action = Action::None;
        let sub_name = project
            .subcircuit(self.sub)
            .map(|d| d.name.clone())
            .unwrap_or_default();
        let linked = self.linked_version(project);
        egui::Window::new(tr(lang, T::LibExportTitle))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(500.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(RichText::new(&sub_name).strong());
                if self.uses > 0 {
                    ui.label(weak(&format!(
                        "{} {}",
                        tr(lang, T::LibExportUses),
                        self.uses
                    )));
                }
                ui.add_space(4.0);
                egui::Grid::new("library_export")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(tr(lang, T::LibExportTarget));
                        ui.vertical(|ui| {
                            let shown = match self.choice.and_then(|i| self.targets.get(i)) {
                                Some(t) => target_label(t, lang),
                                None => tr(lang, T::LibExportNewLibrary).to_owned(),
                            };
                            egui::ComboBox::from_id_salt("library_export_target")
                                .selected_text(shown)
                                .width(320.0)
                                .show_ui(ui, |ui| {
                                    for (i, t) in self.targets.iter().enumerate() {
                                        ui.selectable_value(
                                            &mut self.choice,
                                            Some(i),
                                            target_label(t, lang),
                                        );
                                    }
                                    ui.selectable_value(
                                        &mut self.choice,
                                        None,
                                        tr(lang, T::LibExportNewLibrary),
                                    );
                                });
                            if self.choice.is_none() {
                                ui.horizontal(|ui| {
                                    ui.label(weak(tr(lang, T::LibExportNewName)));
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.new_name)
                                            .desired_width(220.0),
                                    );
                                });
                            }
                            ui.label(weak(tr(lang, T::LibExportTargetHint)));
                        });
                        ui.end_row();

                        if let Some(version) = linked {
                            ui.label(tr(lang, T::LibExportAs));
                            ui.vertical(|ui| {
                                ui.radio_value(
                                    &mut self.mode,
                                    ExportMode::NewVersion,
                                    format!(
                                        "{} ({} {})",
                                        tr(lang, T::LibExportNewVersion),
                                        tr(lang, T::LibItemVersion),
                                        version + 1
                                    ),
                                );
                                ui.radio_value(
                                    &mut self.mode,
                                    ExportMode::NewItem,
                                    tr(lang, T::LibExportNewItem),
                                );
                            });
                            ui.end_row();
                        }

                        ui.label(tr(lang, T::LibExportName));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.meta.name).desired_width(320.0),
                        );
                        ui.end_row();

                        ui.label(tr(lang, T::LibExportCategory));
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.meta.category)
                                    .desired_width(200.0),
                            );
                            egui::ComboBox::from_id_salt("library_export_category")
                                .selected_text("")
                                .width(24.0)
                                .show_ui(ui, |ui| {
                                    for c in CATEGORIES {
                                        let name = match lang.base() {
                                            Lang::Cs | Lang::Ext(_) => c.cs,
                                            Lang::En => c.en,
                                        };
                                        if ui
                                            .selectable_label(self.meta.category == name, name)
                                            .clicked()
                                        {
                                            self.meta.category = name.to_owned();
                                        }
                                    }
                                });
                        });
                        ui.end_row();

                        ui.label(tr(lang, T::LibExportDescription));
                        ui.add(
                            egui::TextEdit::multiline(&mut self.meta.description)
                                .desired_rows(3)
                                .desired_width(320.0),
                        );
                        ui.end_row();

                        ui.label(tr(lang, T::LibExportTranslation));
                        ui.vertical(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.tr_name)
                                    .hint_text(tr(lang, T::LibExportTrName))
                                    .desired_width(320.0),
                            );
                            ui.add(
                                egui::TextEdit::multiline(&mut self.tr_description)
                                    .hint_text(tr(lang, T::LibExportTrDescription))
                                    .desired_rows(2)
                                    .desired_width(320.0),
                            );
                        });
                        ui.end_row();

                        ui.label(tr(lang, T::LibExportAuthor));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.meta.author).desired_width(320.0),
                        );
                        ui.end_row();

                        ui.label(tr(lang, T::InfoLicense));
                        crate::app::license_picker(
                            ui,
                            "library_export_license",
                            &mut self.meta.license,
                            lang,
                        );
                        ui.end_row();
                    });
                if let Some(m) = &self.message {
                    ui.add_space(4.0);
                    ui.label(RichText::new(m).color(colors::error()));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(tr(lang, T::LibExportButton)).clicked() {
                        if self.meta.name.trim().is_empty() {
                            self.message = Some(tr(lang, T::LibExportNameMissing).to_owned());
                        } else if self.choice.is_none() && self.new_name.trim().is_empty() {
                            self.message = Some(tr(lang, T::LibExportNewNameMissing).to_owned());
                        } else {
                            action = Action::Export;
                        }
                    }
                    if ui.button(tr(lang, T::Cancel)).clicked() {
                        action = Action::Close;
                    }
                });
            });
        if !open {
            action = Action::Close;
        }
        action
    }

    /// Provede export: načte cílovou knihovnu znovu ze souboru (nebo založí novou
    /// osobní), zapíše prvky, uloží soubor, načte knihovny znovu a podobvodům projektu
    /// nastaví nový záznam původu. Vrátí hlášku pro uživatele.
    ///
    /// [en] Performs the export: reads the target library from the file again (or
    /// creates a new personal one), writes the items, saves the file, reloads the
    /// libraries and sets the new origin record on the project subcircuits. Returns a
    /// message for the user.
    pub fn run(
        &self,
        project: &mut Project,
        libs: &mut Libraries,
        settings: &Settings,
        lang: Lang,
    ) -> Result<String, String> {
        let today = today();
        let (path, source, mut library) = match self.choice.and_then(|i| self.targets.get(i)) {
            Some(t) => (
                t.path.clone(),
                t.source,
                crate::libraries::read_library(&t.path).map_err(|e| e.text(lang))?,
            ),
            None => {
                let folder = libs
                    .folder
                    .clone()
                    .ok_or_else(|| tr(lang, T::LibExportNoFolder).to_owned())?;
                let path = crate::libraries::new_library_path(&folder, self.new_name.trim());
                let mut info =
                    LibraryInfo::new(new_uid(), self.new_name.trim(), &self.meta.author, &today);
                info.license.clone_from(&self.meta.license);
                if info.author.is_empty() {
                    info.author.clone_from(&settings.author);
                }
                (path, "personal", Library::new(info))
            }
        };
        let (_, defs) = project.snapshot();
        let mode = if self.linked_version(project).is_some() {
            self.mode
        } else {
            ExportMode::NewItem
        };
        let report = library
            .export(
                &defs,
                self.sub,
                &self.export_meta(lang),
                mode,
                source,
                &today,
                &mut new_uid,
            )
            .map_err(|e| e.text(lang.code()))?;
        crate::libraries::write_library(&path, &library)
            .map_err(|e| format!("{}\n{e}", path.display()))?;
        libs.reload();
        project.set_origins(&report.origins);
        let name = library.info.display_name(lang.code()).to_owned();
        let (open, close) = match lang.base() {
            Lang::Cs | Lang::Ext(_) => ("„", "“"),
            Lang::En => ("“", "”"),
        };
        // Jen nenulové počty: „nové prvky 2, beze změny 1“.
        // [en] Only non-zero counts: “new elements 2, unchanged 1”.
        let counts: Vec<String> = [
            (T::LibExportAdded, report.added),
            (T::LibExportUpdated, report.updated),
            (T::LibExportReused, report.reused),
        ]
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(key, n)| format!("{} {n}", tr(lang, key)))
        .collect();
        Ok(format!(
            "{} {open}{name}{close}: {}.\n{}",
            tr(lang, T::LibExportDone),
            counts.join(", "),
            path.display()
        ))
    }
}

/// Popisek knihovny v nabídce: název, druh zdroje a soubor.
///
/// [en] Library label in the menu: name, kind of source and file.
fn target_label(t: &Target, lang: Lang) -> String {
    let kind = match t.source {
        "shared" => tr(lang, T::LibSrcShared),
        _ => tr(lang, T::LibSrcPersonal),
    };
    let file = t
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!(
        "{} ({kind}) · {file}",
        t.library.info.display_name(lang.code())
    )
}

/// Název kategorie Ostatní v jazyce rozhraní (výchozí kategorie nového prvku).
///
/// [en] Name of the Other category in the interface language (default category of a new item).
fn other_category(lang: Lang) -> String {
    logicflow_core::library::category_name("other", lang.code())
}

/// Nová identita (UUID verze 4). Nativně z náhodných bajtů systému, jinak (a při
/// chybě) z času a počítadla.
///
/// [en] A new identity (UUID version 4). Natively from the system's random bytes,
/// otherwise (and on an error) from the time and a counter.
pub fn new_uid() -> String {
    let mut bytes = [0u8; 16];
    #[cfg(not(target_arch = "wasm32"))]
    if getrandom::fill(&mut bytes).is_ok() {
        return uid_from_random(bytes);
    }
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let mut x = nanos ^ COUNTER.fetch_add(1, Ordering::Relaxed).rotate_left(32);
    for chunk in bytes.chunks_mut(8) {
        // SplitMix64 – rozprostře bity času a počítadla.
        // [en] SplitMix64 – spreads the bits of the time and the counter.
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        chunk.copy_from_slice(&z.to_le_bytes());
    }
    uid_from_random(bytes)
}

/// Požádá hlavní okno o otevření okna exportu podobvodu `sub` (z Hierarchie
/// nebo z kontextové nabídky schématu).
///
/// [en] Asks the main window to open the export window for subcircuit `sub` (from the
/// Hierarchy or from the schematic context menu).
pub fn request(ctx: &egui::Context, sub: u32) {
    ctx.data_mut(|d| d.insert_temp(request_id(), Some(sub)));
}

/// Vrátí a smaže požadavek na otevření okna exportu.
///
/// [en] Returns and clears the request to open the export window.
pub fn take_request(ctx: &egui::Context) -> Option<u32> {
    ctx.data_mut(|d| d.remove_temp::<Option<u32>>(request_id()))
        .flatten()
}

/// Klíč požadavku v datech egui.
///
/// [en] Key of the request in the egui data.
fn request_id() -> egui::Id {
    egui::Id::unique("logicflow-library-export")
}

#[cfg(test)]
mod tests {
    use super::*;
    use logicflow_core::library::is_uid;

    #[test]
    fn uids_are_valid_and_different() {
        let a = new_uid();
        let b = new_uid();
        assert!(is_uid(&a) && is_uid(&b));
        assert_ne!(a, b);
    }

    #[test]
    fn export_into_new_library_then_new_version() {
        let dir = std::env::temp_dir().join(format!("logicflow-lib-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut settings = Settings::for_locale(Some("cs-CZ"));
        settings.author = "Mgr. Učitel".into();
        settings.license = String::new();
        settings.personal_libraries = Some(dir.clone());
        let mut libs = Libraries::load(&settings);
        // Projekt s prvkem z vestavěné výukové knihovny, který používá další prvek
        // (vložený jako z panelu).
        // [en] A project with an item from the built-in teaching library that uses
        // another item (inserted as from the panel).
        let builtin = libs.list[0].library.clone();
        let item = builtin
            .items
            .iter()
            .find(|i| builtin.item_with_dependencies(&i.uid).unwrap().len() == 2)
            .unwrap()
            .clone();
        let mut p = Project::new(logicflow_core::Circuit::default());
        let text = builtin.insertion_text(&item.uid, "cs", "builtin").unwrap();
        assert!(p.paste_text(&text, None));
        let root = p
            .subcircuits
            .iter()
            .find(|d| d.name == item.name)
            .unwrap()
            .id;
        // Žádná zapisovatelná knihovna → nová osobní; popis převzatý z prvku.
        // [en] No writable library → a new personal one; description taken from the item.
        let mut w = ExportWindow::new(&p, root, &libs, &settings, Lang::Cs).unwrap();
        assert_eq!(w.choice, None);
        assert_eq!(w.uses, 1);
        assert_eq!(w.mode, ExportMode::NewItem);
        assert_eq!(w.meta.license, item.license);
        assert_eq!(w.meta.author, "Mgr. Učitel");
        assert_eq!(w.meta.category, item.category_name("cs"));
        assert_eq!(w.meta.description, item.description);
        assert_eq!(w.tr_name, item.display_name("en"));
        w.new_name = "Třída 3.A".into();
        let msg = w.run(&mut p, &mut libs, &settings, Lang::Cs).unwrap();
        assert!(msg.contains("nové prvky 2"), "{msg}");
        let file = dir.join("Třída 3.A.lflib");
        let lib = crate::libraries::read_library(&file).unwrap();
        assert_eq!(lib.items.len(), 2);
        assert_eq!(lib.info.author, "Mgr. Učitel");
        assert!(p.modified);
        assert!(p.subcircuits.iter().all(|d| {
            d.origin
                .as_ref()
                .is_some_and(|o| o.library_uid == lib.info.uid && o.source == "personal")
        }));
        // Knihovna je v panelu; další export nabídne novou verzi téhož prvku.
        // [en] The library is in the panel; another export offers a new version of the same item.
        assert!(libs.list.iter().any(|l| l.library.info.uid == lib.info.uid));
        let mut w = ExportWindow::new(&p, root, &libs, &settings, Lang::Cs).unwrap();
        assert_eq!(w.choice, Some(0));
        assert_eq!(w.mode, ExportMode::NewVersion);
        assert_eq!(w.linked_version(&p), Some(1));
        w.meta.description = "Upraveno".into();
        let msg = w.run(&mut p, &mut libs, &settings, Lang::Cs).unwrap();
        assert!(
            msg.contains("nové verze 1") && msg.contains("beze změny 1"),
            "{msg}"
        );
        let lib = crate::libraries::read_library(&file).unwrap();
        assert_eq!(lib.items.len(), 2);
        let item = lib.linked_item(p.subcircuit(root).unwrap()).unwrap();
        assert_eq!((item.version, item.description.as_str()), (2, "Upraveno"));
        // Jako nový prvek: přibude jen kořen.
        // [en] As a new item: only the root is added.
        let mut w = ExportWindow::new(&p, root, &libs, &settings, Lang::Cs).unwrap();
        w.mode = ExportMode::NewItem;
        w.run(&mut p, &mut libs, &settings, Lang::Cs).unwrap();
        assert_eq!(
            crate::libraries::read_library(&file).unwrap().items.len(),
            3
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn translation_goes_to_the_other_language() {
        assert_eq!(translation_lang(Lang::Cs), "en");
        assert_eq!(translation_lang(Lang::En), "cs");
    }
}
