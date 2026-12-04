//! Překlady rozhraní.
//!
//! Čeština je výchozí jazyk. Zatím jednoduchá tabulka; později ji nahradí
//! samostatné soubory s překlady, aby šlo přidávat jazyky bez zásahu do kódu.
//!
//! [en] Interface translations.
//!
//! Czech is the default language. For now a simple table; later it will be
//! replaced by separate translation files so that languages can be added
//! without touching the code.

/// Jazyk rozhraní.
///
/// [en] Interface language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Lang {
    /// Čeština.
    ///
    /// [en] Czech.
    #[default]
    Cs,
    /// Angličtina.
    ///
    /// [en] English.
    En,
}

impl Lang {
    /// Kód jazyka ISO 639-1 (`"cs"`, `"en"`) – podle něj se vybírají překlady názvů prvků knihoven.
    ///
    /// [en] ISO 639-1 language code (`"cs"`, `"en"`) – used to pick translations of library element names.
    pub fn code(self) -> &'static str {
        match self {
            Self::Cs => "cs",
            Self::En => "en",
        }
    }
}

/// Vytvoří výčet klíčů textů `T` a seznam všech klíčů `T::ALL` (v pořadí výčtu).
///
/// [en] Creates the enum of text keys `T` and the list of all keys `T::ALL` (in enum order).
macro_rules! define_keys {
    ($(#[$meta:meta])* pub enum T { $($variant:ident,)* }) => {
        $(#[$meta])*
        pub enum T { $($variant,)* }

        impl T {
            /// Všechny klíče v pořadí výčtu (číslo klíče = `key as usize`).
            ///
            /// [en] All keys in enum order (the key number is `key as usize`).
            pub const ALL: &'static [T] = &[$(T::$variant,)*];
        }
    };
}

define_keys! {
/// Klíče textů v rozhraní.
///
/// [en] Keys of interface texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum T {
    // Nabídky
    // [en] Menus
    MenuFile,
    MenuEdit,
    MenuView,
    MenuSimulation,
    MenuHelp,
    New,
    Open,
    Save,
    SaveAs,
    Examples,
    Quit,
    Undo,
    Redo,
    Language,
    Symbols,
    SymbolsIec,
    SymbolsAnsi,
    Theme,
    ThemeDark,
    ThemeLight,
    ThemeSystem,
    ResetLayout,
    Run,
    Pause,
    Step,
    About,
    AboutText,
    Website,
    SourceCode,
    License,
    // Pracovní plochy a editory
    // [en] Workspaces and editors
    WsDesign,
    WsSimulation,
    WsAnalysis,
    WsMemory,
    EdSchematic,
    EdTiming,
    EdProperties,
    EdHierarchy,
    EdLibrary,
    EdTruthTable,
    EdMemory,
    EditorType,
    FitView,
    EdHelp,
    Manual,
    Shortcuts,
    WindowsWarning,
    AreaMenu,
    AreaMenuHint,
    SplitSide,
    SplitBelow,
    CloseArea,
    // Schéma
    // [en] Schematic
    Add,
    EmptySchematic,
    Oscillating,
    HintIdle,
    HintPlace,
    HintGrab,
    HintWire,
    // Součástky
    // [en] Components
    CatInputs,
    CatOutputs,
    CatGates,
    CatFlipFlops,
    PinSideLabel,
    SideLeft,
    SideRight,
    SideTop,
    SideBottom,
    Subcircuit,
    CatSubcircuits,
    MainCircuit,
    NewSubcircuit,
    SubcircuitName,
    DeleteSubcircuit,
    SubcircuitUsed,
    SubcircuitHint,
    Definition,
    Sheets,
    NoSubcircuits,
    Pins,
    CatBlocks,
    SevenSegment,
    HexDisplay,
    BlkMux,
    BlkDecoder,
    BlkEncoder,
    BlkAdder,
    BlkComparator,
    BlkBcd7Seg,
    BlkCounter,
    BlkRegister,
    BlkShift,
    Bits,
    SelectBits,
    CountDirection,
    CountUp,
    CountDown,
    BlockState,
    CatMemory,
    Cat74xx,
    Switch,
    Button,
    ConstZero,
    ConstOne,
    PowerVcc,
    PowerGnd,
    PowerShort,
    Led,
    LedAk,
    LedColorLabel,
    ColorRed,
    ColorGreen,
    ColorYellow,
    ColorBlue,
    ColorWhite,
    LedPinsOne,
    LedPinsTwo,
    Gate,
    Clock,
    FlipFlop,
    LevelShort,
    Frequency,
    Trigger,
    RisingEdge,
    FallingEdge,
    LevelTrigger,
    InitialState,
    StateQ,
    ResetSim,
    // Panely
    // [en] Panels
    NothingSelected,
    Wire,
    Wires,
    Components,
    Length,
    Value,
    Type,
    Label,
    InputCount,
    Delay,
    Ticks,
    Input,
    Output,
    Inputs,
    Gates,
    Outputs,
    Rotation,
    Position,
    Search,
    LibraryHint,
    ComingIn,
    TruthNeedsIo,
    TruthTooMany,
    TruthNote,
    TimingEmpty,
    TimeAxis,
    // Soubory
    // [en] Files
    OpenFile,
    CmdGroup,
    GroupEmpty,
    GroupTooMany,
    GroupUnconnected,
    NoticeTitle,
    ImportFile,
    Import,
    CmdImportSubcircuit,
    CheckUpdates,
    UpdateTitle,
    UpdateAvailable,
    UpdateReleased,
    UpdateWhatsNew,
    UpdateDownload,
    UpdateLater,
    UpdateSkip,
    UpdateNotesTitle,
    UpdateReleasePage,
    UpdateChecking,
    UpdateUpToDate,
    UpdateFailed,
    UpdateNotPublished,
    SettingsCheckUpdates,
    UpdateLastCheck,
    UpdateNever,
    Version,
    ShowSplash,
    CmdExportImage,
    ExportImageFile,
    Export,
    ExportTitle,
    ExportScope,
    ExportWhole,
    ExportSelection,
    ExportFormat,
    ExportPng,
    ExportSvg,
    ExportResolution,
    ExportDpiScreen,
    ExportDpiPrint,
    ExportLook,
    ExportLookLight,
    ExportLookTheme,
    ExportColours,
    ExportColourSim,
    ExportGrey,
    ExportGrid,
    ExportTransparent,
    ExportSize,
    ExportSaveButton,
    ExportCopy,
    ExportCopied,
    ExportEmpty,
    CtxExportSelection,
    ImportEmpty,
    SaveFile,
    Home,
    Parent,
    EmptyFolder,
    EmptyFolderImages,
    NewFolder,
    CreateFolder,
    FolderExists,
    BadFolderName,
    FileName,
    Overwrite,
    Cancel,
    UnsavedTitle,
    UnsavedText,
    Discard,
    ErrorTitle,
    Close,
    // Příkazy (commands.rs)
    // [en] Commands (commands.rs)
    CmdAdd,
    CmdGrab,
    CmdRotate,
    CmdDelete,
    CmdDuplicate,
    CmdSelectAll,
    CmdSelectNone,
    CmdCancel,
    CmdSubcircuit,
    CmdOpenSubcircuit,
    CmdBackToParent,
    CmdRunPause,
    CmdNextWorkspace,
    CmdPrevWorkspace,
    CmdStart,
    CmdStop,
    Resume,
    EditWhileSimulating,
    LockedHint,
    CmdOpenBlock,
    BlockViewLocked,
    BlockViewTitle,
    BlockViewHint,
    BlockViewBack,
    BlockViewInsert,
    BlockViewInsertHint,
    SimBadge,
    SimPausedBadge,
    HintSim,
    EditMode,
    PropsLocked,
    LibraryLocked,
    CtxToggle,
    CmdCopy,
    CmdStepEdge,
    CmdStepCycle,
    SimSpeed,
    Period,
    SimTime,
    CmdCut,
    CmdPaste,
    CtxAddHere,
    CtxSelectNet,
    CtxDeleteSegment,
    CtxDeleteNet,
    CtxOpen,
    CtxFind,
    CopyAsText,
    // Knihovny prvků
    // [en] Element libraries
    LibSection,
    LibHint,
    LibBuiltin,
    LibPersonal,
    LibFolder,
    LibOpenFolder,
    LibReload,
    LibEmpty,
    LibNoFolder,
    LibInputs,
    LibOutputs,
    LibAuthor,
    LibLicense,
    LibVersion,
    LibProblem,
    LibNoMatch,
    LibOrigin,
    LibItemVersion,
    LibSrcBuiltin,
    LibSrcPersonal,
    LibSrcShared,
    LibDocMenuNew,
    LibDocMenuOpen,
    LibDocOpenFile,
    LibDocSaveFile,
    LibDocNewName,
    LibDocNewItem,
    LibDocItems,
    LibDocTestArea,
    LibDocTestShort,
    LibDocTestHint,
    LibDocLibraryProps,
    LibDocItemProps,
    LibDocLibraryPropsMenu,
    LibDocItemPropsMenu,
    LibDocName,
    LibDocUid,
    LibDocVersion,
    LibDocVersionNote,
    LibDocEdit,
    LibDocEditHint,
    LibExportCmd,
    LibExportTitle,
    LibExportUses,
    LibExportTarget,
    LibExportTargetHint,
    LibExportNewLibrary,
    LibExportNewName,
    LibExportNewDefault,
    LibExportAs,
    LibExportNewVersion,
    LibExportNewItem,
    LibExportName,
    LibExportCategory,
    LibExportDescription,
    LibExportTranslation,
    LibExportTrName,
    LibExportTrDescription,
    LibExportAuthor,
    LibExportButton,
    LibExportNameMissing,
    LibExportNewNameMissing,
    LibExportNoFolder,
    LibExportDone,
    LibExportAdded,
    LibExportUpdated,
    LibExportReused,
    // Nastavení
    // [en] Settings
    LibShared,
    LibUnavailable,
    LibSettingsButton,
    PropsMenu,
    PropsTitle,
    InfoTitle,
    InfoAuthors,
    InfoAddAuthor,
    InfoAddMe,
    InfoAddMeCoauthor,
    InfoSetName,
    InfoDescription,
    InfoLicense,
    InfoSchool,
    InfoSchoolHint,
    InfoCreated,
    InfoInVersion,
    InfoModified,
    InfoNotYet,
    InfoNote,
    InfoNone,
    Ok,
    SettingsMenu,
    SettingsTitle,
    SettingsGeneral,
    SettingsAuthorSection,
    SettingsAuthor,
    SettingsAuthorHint,
    SettingsAuthorNote,
    SettingsLicense,
    LicenseNone,
    SettingsLibraries,
    SettingsPersonalFolder,
    SettingsChange,
    SettingsDefault,
    SettingsShared,
    SettingsSharedNote,
    SettingsReadOnly,
    SettingsRemove,
    SettingsAddShared,
    SettingsNoShared,
    SettingsFile,
    SettingsOpenFolder,
    SettingsReset,
    SettingsResetConfirm,
    SettingsResetYes,
    SettingsBroken,
    SettingsSaveFailed,
    SettingsNoPath,
    ChooseFolder,
    ChooseThisFolder,
    // Stavový řádek
    // [en] Status bar
    Running,
    Paused,
    Unsaved,
    Tick,
}
}

/// Zdroj textů češtiny (Fluent), vložený do programu při sestavení.
///
/// [en] Czech text source (Fluent), embedded into the program at build time.
const FTL_CS: &str = include_str!("../lang/cs/logicflow.ftl");

/// Zdroj textů angličtiny (Fluent), vložený do programu při sestavení.
///
/// [en] English text source (Fluent), embedded into the program at build time.
const FTL_EN: &str = include_str!("../lang/en/logicflow.ftl");

/// Názvy klíčů v souborech `.ftl`: název varianty výčtu `T` malými písmeny s pomlčkami
/// (`MenuFile` → `menu-file`).
///
/// [en] Key names in the `.ftl` files: the `T` enum variant name in lowercase with hyphens
/// (`MenuFile` → `menu-file`).
pub fn key_id(key: T) -> String {
    let name = format!("{key:?}");
    let mut id = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                id.push('-');
            }
            id.push(c.to_ascii_lowercase());
        } else {
            id.push(c);
        }
    }
    id
}

/// Katalog jednoho jazyka: svazek Fluent a předem vyřízené texty bez parametrů.
///
/// [en] Catalog of one language: the Fluent bundle and pre-formatted texts without arguments.
struct Catalog {
    /// Svazek Fluent (bez izolačních znaků Unicode; bezpečný pro vlákna).
    ///
    /// [en] Fluent bundle (without Unicode isolation marks; thread-safe).
    bundle: fluent_bundle::concurrent::FluentBundle<fluent_bundle::FluentResource>,
    /// Text každého klíče bez parametrů podle čísla klíče (`key as usize`).
    ///
    /// [en] The text of every key without arguments, by key number (`key as usize`).
    plain: Vec<&'static str>,
}

impl Catalog {
    /// Načte zdroj `.ftl` pro jazyk s kódem `code`; chybný zdroj hlásí test, ne program.
    ///
    /// [en] Loads the `.ftl` source for the language with code `code`; a faulty source is
    /// reported by a test, not by the program.
    fn load(code: &str, source: &'static str) -> Self {
        let resource = match fluent_bundle::FluentResource::try_new(source.to_owned()) {
            Ok(r) => r,
            Err((r, _)) => r,
        };
        let id: unic_langid::LanguageIdentifier = code.parse().unwrap_or_default();
        let mut bundle = fluent_bundle::concurrent::FluentBundle::new_concurrent(vec![id]);
        bundle.set_use_isolating(false);
        let _ = bundle.add_resource(resource);
        let plain = T::ALL
            .iter()
            .map(|&k| {
                let text = Self::format(&bundle, k, None);
                &*Box::leak(text.into_boxed_str())
            })
            .collect();
        Self { bundle, plain }
    }

    /// Vyřídí zprávu klíče `key` s parametry `args`; chybějící zpráva vrátí název klíče.
    ///
    /// [en] Formats the message of `key` with arguments `args`; a missing message returns
    /// the key name.
    fn format(
        bundle: &fluent_bundle::concurrent::FluentBundle<fluent_bundle::FluentResource>,
        key: T,
        args: Option<&fluent_bundle::FluentArgs>,
    ) -> String {
        let id = key_id(key);
        let Some(pattern) = bundle.get_message(&id).and_then(|m| m.value()) else {
            return id;
        };
        let mut errors = Vec::new();
        bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned()
    }
}

/// Katalogy obou jazyků (vytvoří se při prvním použití).
///
/// [en] Catalogs of both languages (created on first use).
fn catalog(lang: Lang) -> &'static Catalog {
    static CS: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    static EN: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    match lang {
        Lang::Cs => CS.get_or_init(|| Catalog::load("cs", FTL_CS)),
        Lang::En => EN.get_or_init(|| Catalog::load("en", FTL_EN)),
    }
}

/// Text pro klíč `key` v jazyce `lang` (zprávy bez parametrů).
///
/// [en] Text for key `key` in language `lang` (messages without arguments).
pub fn tr(lang: Lang, key: T) -> &'static str {
    catalog(lang).plain[key as usize]
}

/// Text pro klíč `key` s textovými parametry (`{ $jméno }` v `.ftl`).
///
/// [en] Text for key `key` with text arguments (`{ $name }` in the `.ftl` file).
pub fn tr_args(lang: Lang, key: T, args: &[(&str, &str)]) -> String {
    let mut fluent_args = fluent_bundle::FluentArgs::new();
    for &(name, value) in args {
        fluent_args.set(name.to_owned(), value.to_owned());
    }
    Catalog::format(&catalog(lang).bundle, key, Some(&fluent_args))
}

/// Text pro klíč `key` s počtem `n` v parametru `$n`; `.ftl` může podle počtu vybírat tvar
/// (`[one]`, `[few]`, `[other]`).
///
/// [en] Text for key `key` with the count `n` in argument `$n`; the `.ftl` file can pick a
/// form by the count (`[one]`, `[few]`, `[other]`).
pub fn tr_count(lang: Lang, key: T, n: usize) -> String {
    let mut fluent_args = fluent_bundle::FluentArgs::new();
    fluent_args.set("n", n as u64);
    Catalog::format(&catalog(lang).bundle, key, Some(&fluent_args))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Čeština má diakritiku a angličtina vlastní texty.
    ///
    /// [en] Czech has diacritics and English has its own texts.
    #[test]
    fn czech_has_diacritics() {
        assert_eq!(tr(Lang::Cs, T::MenuEdit), "Úpravy");
        assert_eq!(tr(Lang::En, T::MenuEdit), "Edit");
    }

    /// Oba soubory `.ftl` jdou přečíst bez chyby syntaxe.
    ///
    /// [en] Both `.ftl` files parse without syntax errors.
    #[test]
    fn ftl_files_parse() {
        for (name, src) in [("cs", FTL_CS), ("en", FTL_EN)] {
            let parsed = fluent_bundle::FluentResource::try_new(src.to_owned());
            assert!(
                parsed.is_ok(),
                "chyba syntaxe v lang/{name}/logicflow.ftl: {:?}",
                parsed.err().map(|e| e.1)
            );
        }
    }

    /// Každý klíč výčtu `T` má zprávu v obou jazycích a v souborech nejsou nadbytečné klíče.
    ///
    /// [en] Every key of the `T` enum has a message in both languages and the files have no
    /// extra keys.
    #[test]
    fn keys_match_files() {
        let expected: BTreeSet<String> = T::ALL.iter().map(|&k| key_id(k)).collect();
        assert_eq!(
            expected.len(),
            T::ALL.len(),
            "dva klíče mají stejný název v .ftl"
        );
        for (name, src, lang) in [("cs", FTL_CS, Lang::Cs), ("en", FTL_EN, Lang::En)] {
            let found: BTreeSet<String> = src
                .lines()
                .filter(|l| l.starts_with(|c: char| c.is_ascii_lowercase()))
                .filter_map(|l| l.split_once(" =").map(|(id, _)| id.to_owned()))
                .collect();
            let missing: Vec<_> = expected.difference(&found).collect();
            let extra: Vec<_> = found.difference(&expected).collect();
            assert!(missing.is_empty(), "v lang/{name} chybí: {missing:?}");
            assert!(extra.is_empty(), "v lang/{name} je navíc: {extra:?}");
            for &k in T::ALL {
                assert!(
                    catalog(lang).bundle.has_message(&key_id(k)),
                    "{name}: {k:?}"
                );
                assert!(!tr(lang, k).is_empty(), "{name}: {k:?} je prázdný");
            }
        }
    }

    /// Texty s parametry se doplní a nezůstanou v nich zbytky šablony ani izolační znaky.
    ///
    /// [en] Texts with arguments are filled in and keep no template leftovers or isolation marks.
    #[test]
    fn arguments_are_filled() {
        let cs = tr_args(Lang::Cs, T::UpdateAvailable, &[("v", "0.4.0")]);
        assert_eq!(cs, "Je k dispozici LogicFlow 0.4.0");
        let en = tr_args(Lang::En, T::ExportSize, &[("w", "120"), ("h", "80")]);
        assert_eq!(en, "Size: 120 × 80 px");
        assert!(!cs.contains('\u{2068}') && !cs.contains('{'));
    }

    /// Tvar podstatného jména v češtině se řídí počtem.
    ///
    /// [en] The Czech noun form follows the count.
    #[test]
    fn czech_plural_forms() {
        assert!(tr_count(Lang::Cs, T::GroupUnconnected, 1).contains("1 jeho vývod se nepodařil"));
        assert!(tr_count(Lang::Cs, T::GroupUnconnected, 3).contains("3 jeho vývody se nepodařily"));
        assert!(tr_count(Lang::Cs, T::GroupUnconnected, 5).contains("5 jeho vývodů se nepodařilo"));
        assert!(tr_count(Lang::En, T::GroupUnconnected, 2).contains("2 of its pins"));
    }
}
