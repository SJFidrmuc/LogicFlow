//! Knihovna prvků otevřená jako dokument (Soubor → Nová knihovna / Otevřít
//! knihovnu…): listy jsou prvky knihovny, upravují se ve stejném editoru jako
//! podobvody projektu a Ctrl+S uloží soubor `.lflib`.
//!
//! Projekt v tomto režimu drží v podobvodech zapojení prvků a v [`LibraryDoc`]
//! jejich popis (identita, kategorie, popis, překlady, autor, licence, verze).
//! Hlavní obvod je jen zkušební plocha pro vyzkoušení prvků – do knihovny se
//! neukládá. Při uložení dostane změněný prvek verzi o jedna vyšší.
//!
//! [en] An element library opened as a document (File → New library / Open
//! library…): the sheets are the library items, edited in the same editor as project
//! subcircuits, and Ctrl+S saves the `.lflib` file.
//!
//! In this mode the project keeps the item circuits in its subcircuits and their
//! description (identity, category, description, translations, author, licence,
//! version) in [`LibraryDoc`]. The main circuit is only a test area for trying out
//! the items – it is not saved into the library. On saving, a changed item gets a
//! version one higher.

use std::path::PathBuf;

use egui::RichText;
use logicflow_core::SubcircuitDef;
use logicflow_core::library::{
    CATEGORIES, Library, LibraryInfo, LibraryItem, Translation, Translations, normalize_category,
};

use crate::i18n::{Lang, T, tr};
use crate::library_export::translation_lang;
use logicflow_vzhled::colors;

/// Popis knihovny otevřené jako dokument: hlavička a popisy prvků (podle čísla
/// podobvodu), k tomu stav při posledním uložení pro zjištění změn.
///
/// [en] Description of a library opened as a document: the header and the item
/// descriptions (by subcircuit number), plus the state at the last save for
/// detecting changes.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryDoc {
    /// Hlavička knihovny (upravuje okno Vlastnosti knihovny).
    ///
    /// [en] Library header (edited by the Library properties window).
    pub info: LibraryInfo,
    /// Popisy prvků; `id` odpovídá číslu podobvodu v projektu. Zapojení a název
    /// se při uložení vezmou z podobvodu.
    ///
    /// [en] Item descriptions; `id` matches the subcircuit number in the project.
    /// The circuit and the name are taken from the subcircuit on saving.
    pub items: Vec<LibraryItem>,
    /// Hlavička při posledním uložení (nebo načtení).
    ///
    /// [en] The header at the last save (or load).
    saved_info: LibraryInfo,
    /// Prvky při posledním uložení (nebo načtení).
    ///
    /// [en] The items at the last save (or load).
    saved: Vec<LibraryItem>,
}

/// Obsah prvku, jehož změna znamená novou verzi (bez verze, dat a informativních
/// názvů vývodů).
///
/// [en] Item content whose change means a new version (without the version, dates
/// and the informative pin names).
fn same_content(a: &LibraryItem, b: &LibraryItem) -> bool {
    a.name == b.name
        && normalize_category(&a.category) == normalize_category(&b.category)
        && a.description == b.description
        && a.translations == b.translations
        && a.author == b.author
        && a.license == b.license
        && a.circuit == b.circuit
}

/// Hlavička bez verze a data úpravy (pro zjištění změny).
///
/// [en] The header without the version and modification date (for detecting a change).
fn same_info(a: &LibraryInfo, b: &LibraryInfo) -> bool {
    let strip = |i: &LibraryInfo| LibraryInfo {
        version: 0,
        modified: String::new(),
        ..i.clone()
    };
    strip(a) == strip(b)
}

impl LibraryDoc {
    /// Dokument z načtené knihovny.
    ///
    /// [en] A document from a loaded library.
    pub fn from_library(library: &Library) -> Self {
        Self {
            info: library.info.clone(),
            items: library.items.clone(),
            saved_info: library.info.clone(),
            saved: library.items.clone(),
        }
    }

    /// Popis prvku pro podobvod `id`; když ještě není (nový podobvod), vytvoří ho:
    /// nová identita z `new_uid`, kategorie Ostatní, autor a licence z hlavičky.
    ///
    /// [en] Item description for subcircuit `id`; when there is none yet (a new
    /// subcircuit) it is created: a new identity from `new_uid`, the Other category,
    /// author and licence from the header.
    pub fn item_mut(
        &mut self,
        id: u32,
        today: &str,
        new_uid: &mut dyn FnMut() -> String,
    ) -> &mut LibraryItem {
        if let Some(pos) = self.items.iter().position(|i| i.id == id) {
            return &mut self.items[pos];
        }
        self.items.push(LibraryItem {
            uid: new_uid(),
            id,
            name: String::new(),
            category: "other".to_owned(),
            description: String::new(),
            translations: Translations::new(),
            author: self.info.author.clone(),
            license: self.info.license.clone(),
            version: 1,
            created: today.to_owned(),
            modified: today.to_owned(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            circuit: Default::default(),
        });
        self.items.last_mut().expect("prvek byl právě přidán")
    }

    /// Sestaví knihovnu k uložení z podobvodů `defs` (zapojení a názvy) a popisů
    /// prvků. Změněný prvek dostane verzi o jedna vyšší a dnešní datum úpravy, nový
    /// verzi 1; při jakékoli změně se zvýší i verze knihovny. Popisy smazaných
    /// podobvodů se zahodí.
    ///
    /// [en] Builds the library to save from the subcircuits `defs` (circuits and names)
    /// and the item descriptions. A changed item gets a version one higher and today's
    /// modification date, a new one version 1; on any change the library version goes
    /// up too. Descriptions of deleted subcircuits are dropped.
    pub fn build(
        &mut self,
        defs: &[SubcircuitDef],
        today: &str,
        new_uid: &mut dyn FnMut() -> String,
    ) -> Library {
        self.items.retain(|i| defs.iter().any(|d| d.id == i.id));
        let mut library = Library::new(self.info.clone());
        for d in defs {
            let mut item = self.item_mut(d.id, today, new_uid).clone();
            item.name.clone_from(&d.name);
            item.circuit.clone_from(&d.circuit);
            item.category = normalize_category(&item.category);
            match self
                .saved
                .iter()
                .find(|s| s.uid.eq_ignore_ascii_case(&item.uid))
            {
                Some(s) if same_content(s, &item) => {
                    item.version = s.version;
                    item.modified.clone_from(&s.modified);
                }
                Some(s) => {
                    item.version = s.version + 1;
                    item.modified = today.to_owned();
                }
                None => {
                    item.version = 1;
                    item.created = today.to_owned();
                    item.modified = today.to_owned();
                }
            }
            library.items.push(item);
        }
        let items_changed = library.items.len() != self.saved.len()
            || library
                .items
                .iter()
                .zip(&self.saved)
                .any(|(a, b)| a.uid != b.uid || a.version != b.version);
        if items_changed || !same_info(&self.info, &self.saved_info) {
            library.info.version = self.saved_info.version + 1;
            library.info.modified = today.to_owned();
        }
        library
    }

    /// Zapamatuje si uloženou knihovnu jako nový výchozí stav.
    ///
    /// [en] Remembers the saved library as the new starting state.
    pub fn mark_saved(&mut self, library: &Library) {
        *self = Self::from_library(library);
    }
}

/// Požadavek z panelů na hlavní okno.
///
/// [en] A request from the panels to the main window.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Okno Vlastnosti knihovny.
    ///
    /// [en] The Library properties window.
    LibraryProps,
    /// Okno Vlastnosti prvku pro podobvod s daným číslem.
    ///
    /// [en] The Element properties window for the subcircuit with the given number.
    ItemProps(u32),
    /// Otevřít soubor knihovny jako dokument (z panelu knihoven).
    ///
    /// [en] Open a library file as a document (from the library panel).
    Open(PathBuf),
}

/// Pošle požadavek hlavnímu oknu.
///
/// [en] Sends a request to the main window.
pub fn request(ctx: &egui::Context, request: Request) {
    ctx.data_mut(|d| d.insert_temp(request_id(), Some(request)));
}

/// Vrátí a smaže požadavek pro hlavní okno.
///
/// [en] Returns and clears the request for the main window.
pub fn take_request(ctx: &egui::Context) -> Option<Request> {
    ctx.data_mut(|d| d.remove_temp::<Option<Request>>(request_id()))
        .flatten()
}

/// Klíč požadavku v datech egui.
///
/// [en] Key of the request in the egui data.
fn request_id() -> egui::Id {
    egui::Id::unique("logicflow-library-doc")
}

/// Co upravuje okno vlastností.
///
/// [en] What the properties window edits.
#[derive(Clone, Debug, PartialEq)]
pub enum Edited {
    /// Hlavičku knihovny.
    ///
    /// [en] The library header.
    Library(LibraryInfo),
    /// Popis prvku (název se mění v Hierarchii, zde jen pro zobrazení).
    ///
    /// [en] An item description (the name is changed in the Hierarchy, here only shown).
    Item(LibraryItem),
}

/// Okno Vlastnosti knihovny / Vlastnosti prvku. Úpravy se projeví tlačítkem OK.
///
/// [en] The Library properties / Element properties window. Changes take effect with OK.
#[derive(Clone, Debug, PartialEq)]
pub struct PropsWindow {
    /// Upravovaná data.
    ///
    /// [en] The data being edited.
    pub edited: Edited,
    /// Text kategorie v jazyce rozhraní (u prvku).
    ///
    /// [en] Category text in the interface language (for an item).
    category: String,
    /// Přeložený název.
    ///
    /// [en] Translated name.
    tr_name: String,
    /// Přeložený popis.
    ///
    /// [en] Translated description.
    tr_description: String,
}

/// Výsledek okna vlastností.
///
/// [en] Result of the properties window.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Okno zůstává.
    ///
    /// [en] The window stays.
    Open,
    /// Zavřeno bez změn.
    ///
    /// [en] Closed without changes.
    Cancel,
    /// Potvrzeno – data k zápisu.
    ///
    /// [en] Confirmed – the data to write.
    Ok(Box<Edited>),
}

impl PropsWindow {
    /// Okno pro hlavičku knihovny nebo popis prvku.
    ///
    /// [en] Window for the library header or an item description.
    pub fn new(edited: Edited, lang: Lang) -> Self {
        let code = translation_lang(lang);
        let (category, translations) = match &edited {
            Edited::Library(i) => (String::new(), i.translations.clone()),
            Edited::Item(i) => (i.category_name(lang.code()), i.translations.clone()),
        };
        let t = translations.get(code).cloned().unwrap_or_default();
        Self {
            edited,
            category,
            tr_name: t.name,
            tr_description: t.description,
        }
    }

    /// Vykreslí okno.
    ///
    /// [en] Draws the window.
    pub fn show(&mut self, ctx: &egui::Context, lang: Lang) -> Outcome {
        let weak = |t: &str| RichText::new(t).small().color(colors::text_weak());
        let title = match self.edited {
            Edited::Library(_) => tr(lang, T::LibDocLibraryProps),
            Edited::Item(_) => tr(lang, T::LibDocItemProps),
        };
        let mut open = true;
        let mut outcome = Outcome::Open;
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(480.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                egui::Grid::new("library_doc_props")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        let (name, description, author, license, uid, version, created, modified) =
                            match &mut self.edited {
                                Edited::Library(i) => (
                                    Some(&mut i.name),
                                    &mut i.description,
                                    &mut i.author,
                                    &mut i.license,
                                    i.uid.clone(),
                                    i.version,
                                    i.created.clone(),
                                    i.modified.clone(),
                                ),
                                Edited::Item(i) => {
                                    ui.label(tr(lang, T::LibExportName));
                                    ui.label(RichText::new(&i.name).strong());
                                    ui.end_row();
                                    (
                                        None,
                                        &mut i.description,
                                        &mut i.author,
                                        &mut i.license,
                                        i.uid.clone(),
                                        i.version,
                                        i.created.clone(),
                                        i.modified.clone(),
                                    )
                                }
                            };
                        if let Some(name) = name {
                            ui.label(tr(lang, T::LibDocName));
                            ui.add(egui::TextEdit::singleline(name).desired_width(320.0));
                            ui.end_row();
                        } else {
                            ui.label(tr(lang, T::LibExportCategory));
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.category)
                                        .desired_width(200.0),
                                );
                                egui::ComboBox::from_id_salt("library_doc_category")
                                    .selected_text("")
                                    .width(24.0)
                                    .show_ui(ui, |ui| {
                                        for c in CATEGORIES {
                                            let text = match lang.base() {
                                                Lang::Cs | Lang::Ext(_) => c.cs,
                                                Lang::En => c.en,
                                            };
                                            if ui
                                                .selectable_label(self.category == text, text)
                                                .clicked()
                                            {
                                                self.category = text.to_owned();
                                            }
                                        }
                                    });
                            });
                            ui.end_row();
                        }

                        ui.label(tr(lang, T::LibExportDescription));
                        ui.add(
                            egui::TextEdit::multiline(description)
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
                        ui.add(egui::TextEdit::singleline(author).desired_width(320.0));
                        ui.end_row();

                        ui.label(tr(lang, T::InfoLicense));
                        crate::app::license_picker(ui, "library_doc_license", license, lang);
                        ui.end_row();

                        ui.label(tr(lang, T::LibDocVersion));
                        let mut dates = format!("{version}");
                        if !created.is_empty() {
                            dates
                                .push_str(&format!("  ·  {}: {created}", tr(lang, T::InfoCreated)));
                        }
                        if !modified.is_empty() {
                            dates.push_str(&format!(
                                "  ·  {}: {modified}",
                                tr(lang, T::InfoModified)
                            ));
                        }
                        ui.label(weak(&dates));
                        ui.end_row();
                        ui.label(tr(lang, T::LibDocUid));
                        ui.label(weak(&uid));
                        ui.end_row();
                    });
                ui.add_space(4.0);
                ui.label(weak(tr(lang, T::LibDocVersionNote)));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button(tr(lang, T::Ok)).clicked() {
                        outcome = Outcome::Ok(Box::new(self.result(lang)));
                    }
                    if ui.button(tr(lang, T::Cancel)).clicked() {
                        outcome = Outcome::Cancel;
                    }
                });
            });
        if !open {
            outcome = Outcome::Cancel;
        }
        outcome
    }

    /// Upravená data: překlad zpět do překladů, kategorie jako klíč, okraje bez mezer.
    ///
    /// [en] The edited data: the translation back into the translations, the category
    /// as a key, edges without spaces.
    pub fn result(&self, lang: Lang) -> Edited {
        let code = translation_lang(lang).to_owned();
        let t = Translation {
            name: self.tr_name.trim().to_owned(),
            description: self.tr_description.trim().to_owned(),
        };
        let set = |translations: &mut Translations| {
            if t.name.is_empty() && t.description.is_empty() {
                translations.remove(&code);
            } else {
                translations.insert(code.clone(), t.clone());
            }
        };
        let mut edited = self.edited.clone();
        match &mut edited {
            Edited::Library(i) => {
                set(&mut i.translations);
                for s in [
                    &mut i.name,
                    &mut i.description,
                    &mut i.author,
                    &mut i.license,
                ] {
                    *s = s.trim().to_owned();
                }
            }
            Edited::Item(i) => {
                set(&mut i.translations);
                i.category = normalize_category(self.category.trim());
                for s in [&mut i.description, &mut i.author, &mut i.license] {
                    *s = s.trim().to_owned();
                }
            }
        }
        edited
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use logicflow_core::library::uid_from_random;
    use logicflow_core::{Circuit, ComponentKind, Point};

    /// Generátor identit pro testy.
    ///
    /// [en] Identity generator for tests.
    fn counter() -> impl FnMut() -> String {
        let mut n = 0u8;
        move || {
            n += 1;
            uid_from_random([n; 16])
        }
    }

    /// Vzorová knihovna (dva prvky, 2bitová sčítačka používá úplnou).
    ///
    /// [en] The sample library (two items, the 2-bit adder uses the full one).
    fn sample() -> Library {
        Library::from_json(include_str!("../../../docs/knihovny/vzor.lflib")).unwrap()
    }

    #[test]
    fn unchanged_library_keeps_versions() {
        let lib = sample();
        let mut doc = LibraryDoc::from_library(&lib);
        let built = doc.build(&lib.defs(), "2030-01-01", &mut counter());
        assert_eq!(built.info.version, lib.info.version);
        assert_eq!(built.info.modified, lib.info.modified);
        for (a, b) in built.items.iter().zip(&lib.items) {
            assert_eq!((a.version, &a.modified), (b.version, &b.modified));
        }
    }

    #[test]
    fn changes_raise_versions() {
        let lib = sample();
        let mut doc = LibraryDoc::from_library(&lib);
        let mut defs = lib.defs();
        // Změna zapojení prvního prvku a popisu druhého.
        // [en] A change of the first item's circuit and the second one's description.
        defs[0]
            .circuit
            .add_component(ComponentKind::LED, Point::new(50, 0));
        doc.items[1].description = "Nový popis".into();
        let built = doc.build(&defs, "2030-01-01", &mut counter());
        assert_eq!(built.items[0].version, lib.items[0].version + 1);
        assert_eq!(built.items[1].version, lib.items[1].version + 1);
        assert_eq!(built.items[0].modified, "2030-01-01");
        assert_eq!(built.info.version, lib.info.version + 1);
        assert!(Library::from_json(&built.to_json()).is_ok());
        // Po uložení se další uložení bez změn verzi nezvýší.
        // [en] After saving, another save without changes does not raise the version.
        doc.mark_saved(&built);
        let again = doc.build(&defs, "2030-01-02", &mut counter());
        assert_eq!(again.info.version, built.info.version);
        assert_eq!(again.items[0].modified, "2030-01-01");
    }

    #[test]
    fn new_and_deleted_items() {
        let lib = sample();
        let mut doc = LibraryDoc::from_library(&lib);
        let mut defs = lib.defs();
        defs.remove(1);
        defs.push(SubcircuitDef {
            id: 9,
            name: "Nový".into(),
            circuit: Circuit::default(),
            origin: None,
        });
        let built = doc.build(&defs, "2030-01-01", &mut counter());
        assert_eq!(built.items.len(), 2);
        let new = &built.items[1];
        assert_eq!(
            (new.id, new.version, new.category.as_str()),
            (9, 1, "other")
        );
        assert_eq!(new.author, lib.info.author);
        assert_eq!(new.created, "2030-01-01");
        assert!(Library::from_json(&built.to_json()).is_ok());
        // Identita nového prvku se při dalším uložení nemění.
        // [en] The identity of the new item does not change on the next save.
        let again = doc.build(&defs, "2030-01-01", &mut counter());
        assert_eq!(again.items[1].uid, new.uid);
    }

    #[test]
    fn props_window_result() {
        let lib = sample();
        let mut w = PropsWindow::new(Edited::Item(lib.items[0].clone()), Lang::Cs);
        assert_eq!(w.category, "Aritmetika");
        assert_eq!(w.tr_name, "1-bit full adder");
        w.category = "Sekvenční obvody".into();
        w.tr_name = " Adder ".into();
        let Edited::Item(item) = w.result(Lang::Cs) else {
            panic!("prvek");
        };
        assert_eq!(item.category, "sequential");
        assert_eq!(item.translations["en"].name, "Adder");
        // Prázdný překlad se odebere.
        // [en] An empty translation is removed.
        let mut w = PropsWindow::new(Edited::Library(lib.info.clone()), Lang::Cs);
        w.tr_name.clear();
        w.tr_description.clear();
        let Edited::Library(info) = w.result(Lang::Cs) else {
            panic!("knihovna");
        };
        assert!(!info.translations.contains_key("en"));
    }
}
