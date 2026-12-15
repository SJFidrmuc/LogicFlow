//! Překlady rozhraní.
//!
//! Čeština je výchozí jazyk. Texty jsou v souborech Fluent (`lang/<jazyk>/logicflow.ftl`);
//! čeština a angličtina jsou vložené v programu, další jazyky se načítají ze složky `lang`
//! vedle souboru s nastavením (`<kód jazyka>.ftl`).
//!
//! [en] Interface translations.
//!
//! Czech is the default language. For now a simple table; later it will be
//! The texts are Fluent files (`lang/<language>/logicflow.ftl`); Czech, English, German,
//! French, Polish, Hungarian and Russian are embedded in the program, other languages are
//! loaded from the `lang` folder next to the settings file (`<language code>.ftl`); a file
//! there with the code of an embedded language replaces it.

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
    /// Jazyk z jazykového balíčku – vestavěného (němčina, francouzština, polština, maďarština,
    /// ruština) nebo načteného ze souboru ve složce `lang` (pořadí v seznamu balíčků).
    ///
    /// [en] A language from a language pack – an embedded one (German, French, Polish,
    /// Hungarian, Russian) or one loaded from a file in the `lang` folder (position in the
    /// list of packs).
    Ext(u8),
}

impl Lang {
    /// Kód jazyka ISO 639-1 (`"cs"`, `"en"`) – podle něj se vybírají překlady názvů prvků knihoven.
    ///
    /// [en] ISO 639-1 language code (`"cs"`, `"en"`) – used to pick translations of library element names.
    pub fn code(self) -> &'static str {
        match self {
            Self::Cs => "cs",
            Self::En => "en",
            Self::Ext(i) => pack(i).map_or("cs", |p| p.code),
        }
    }

    /// Čeština nebo angličtina pro texty, které zatím nejsou v souborech `.ftl` (nápověda,
    /// názvy příkazů…): čeština a angličtina samy sebe, jazyk z balíčku češtinu.
    ///
    /// [en] Czech or English for texts that are not in `.ftl` files yet (help, command
    /// names…): Czech and English themselves, a pack language Czech.
    pub fn base(self) -> Self {
        match self {
            Self::En => Self::En,
            _ => Self::Cs,
        }
    }

    /// Jazyk podle kódu (`"cs"`, `"en"` nebo kód načteného balíčku); neznámý kód dá `None`.
    ///
    /// [en] Language by code (`"cs"`, `"en"` or the code of a loaded pack); an unknown code
    /// gives `None`.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "cs" => Some(Self::Cs),
            "en" => Some(Self::En),
            _ => packs()
                .iter()
                .position(|p| p.code == code)
                .map(|i| Self::Ext(i as u8)),
        }
    }

    /// Název jazyka (z hlavičky souboru) a autor překladu (prázdný, není-li uveden).
    ///
    /// [en] Language name (from the file header) and the translation author (empty if not
    /// given).
    pub fn info(self) -> (String, String) {
        let cat = catalog(self);
        (
            cat.own(T::LanguageName)
                .unwrap_or_else(|| self.code().to_owned()),
            cat.own(T::LanguageAuthor).unwrap_or_default(),
        )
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
    BusSplitter,
    BusMerger,
    TristateDriver,
    CatBus,
    BusGroups,
    BusWidth,
    WidthConflict,
    BusCollision,
    NumberInput,
    HexKeypad,
    HexDisplayBus,
    Probe,
    NumberValue,
    DisplayWidth,
    BlockBusPins,
    BusSuffix,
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
    SettingsUpdatesByStore,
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
    // Hlavička jazyka
    // [en] Language header
    LanguageName,
    LanguageAuthor,
    // Jazykové balíčky v nastavení
    // [en] Language packs in the settings
    LanguageOpenFolder,
    LanguageReload,
    LanguageTemplate,
    LanguageTemplateSaved,
    LanguageTemplateFailed,
    LanguageHint,
    LanguageProblemUnreadable,
    LanguageProblemBadName,
    LanguageProblemDuplicate,
    LanguageProblemSyntax,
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

/// Zdroje textů vestavěných jazykových balíčků (kód jazyka, Fluent), seřazené podle kódu;
/// vložené do programu při sestavení. Soubor `<kód>.ftl` ve složce `lang` balíček nahradí.
///
/// [en] Text sources of the embedded language packs (language code, Fluent), sorted by code;
/// embedded into the program at build time. A file `<code>.ftl` in the `lang` folder replaces
/// the pack.
const FTL_PACKS: &[(&str, &str)] = &[
    ("de", include_str!("../lang/de/logicflow.ftl")),
    ("fr", include_str!("../lang/fr/logicflow.ftl")),
    ("hu", include_str!("../lang/hu/logicflow.ftl")),
    ("pl", include_str!("../lang/pl/logicflow.ftl")),
    ("ru", include_str!("../lang/ru/logicflow.ftl")),
];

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
    fn load(code: &str, source: &str, fallback: Option<&Catalog>) -> Self {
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
            .map(|&k| match fallback {
                // Chybějící text v balíčku se vezme z náhradního jazyka.
                // [en] A text missing in a pack is taken from the fallback language.
                Some(f) if !bundle.has_message(&key_id(k)) => f.plain[k as usize],
                _ => {
                    let text = Self::format(&bundle, k, None);
                    &*Box::leak(text.into_boxed_str())
                }
            })
            .collect();
        Self { bundle, plain }
    }

    /// Text klíče `key` jen tehdy, je-li přímo v tomto katalogu (bez náhradního jazyka).
    ///
    /// [en] The text of `key` only if it is in this catalog itself (no fallback language).
    fn own(&self, key: T) -> Option<String> {
        self.bundle
            .has_message(&key_id(key))
            .then(|| Self::format(&self.bundle, key, None))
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

/// Načtený jazykový balíček: kód jazyka a jeho katalog.
///
/// [en] A loaded language pack: the language code and its catalog.
struct Pack {
    /// Kód jazyka ISO 639-1 (`"uk"`).
    ///
    /// [en] ISO 639-1 language code (`"uk"`).
    code: &'static str,
    /// Katalog textů balíčku (chybějící texty z češtiny).
    ///
    /// [en] Catalog of the pack's texts (missing texts from Czech).
    catalog: Catalog,
}

/// Načtené jazykové balíčky; `Lang::Ext(i)` odkazuje na pozici `i`. Prázdný seznam znamená,
/// že se balíčky ze složky ještě nenačetly – platí jen vestavěné.
///
/// [en] Loaded language packs; `Lang::Ext(i)` refers to position `i`. An empty list means
/// the packs from the folder have not been loaded yet – only the embedded ones apply.
static PACKS: std::sync::RwLock<Vec<&'static Pack>> = std::sync::RwLock::new(Vec::new());

/// Vestavěné jazykové balíčky (vytvoří se při prvním použití), v pořadí `FTL_PACKS`.
///
/// [en] The embedded language packs (created on first use), in the order of `FTL_PACKS`.
fn builtin_packs() -> &'static [&'static Pack] {
    static LIST: std::sync::OnceLock<Vec<&'static Pack>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        FTL_PACKS
            .iter()
            .map(|&(code, text)| make_pack(code, text))
            .collect()
    })
}

/// Vytvoří balíček z kódu jazyka a textu `.ftl` (chybějící texty se berou z češtiny).
///
/// [en] Creates a pack from a language code and `.ftl` text (missing texts come from Czech).
fn make_pack(code: &str, text: &str) -> &'static Pack {
    let code: &'static str = Box::leak(code.to_owned().into_boxed_str());
    Box::leak(Box::new(Pack {
        code,
        catalog: Catalog::load(code, text, Some(builtin(Lang::Cs))),
    }))
}

/// Platné balíčky: načtené ze složky, dokud se nenačetly, vestavěné.
///
/// [en] The packs in effect: the loaded ones, the embedded ones until a load happens.
fn packs() -> Vec<&'static Pack> {
    match PACKS.read() {
        Ok(list) if !list.is_empty() => list.clone(),
        _ => builtin_packs().to_vec(),
    }
}

/// Balíček na pozici `i` (nebo `None`, když takový není).
///
/// [en] The pack at position `i` (or `None` if there is none).
fn pack(i: u8) -> Option<&'static Pack> {
    match PACKS.read() {
        Ok(list) if !list.is_empty() => list.get(i as usize).copied(),
        _ => builtin_packs().get(i as usize).copied(),
    }
}

/// Vestavěný katalog češtiny nebo angličtiny (vytvoří se při prvním použití).
///
/// [en] The built-in Czech or English catalog (created on first use).
fn builtin(lang: Lang) -> &'static Catalog {
    static CS: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    static EN: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    match lang {
        Lang::En => EN.get_or_init(|| Catalog::load("en", FTL_EN, None)),
        _ => CS.get_or_init(|| Catalog::load("cs", FTL_CS, None)),
    }
}

/// Katalog jazyka; neznámý načtený jazyk dá češtinu.
///
/// [en] The catalog of a language; an unknown loaded language gives Czech.
fn catalog(lang: Lang) -> &'static Catalog {
    match lang {
        Lang::Ext(i) => pack(i).map_or_else(|| builtin(Lang::Cs), |p| &p.catalog),
        _ => builtin(lang),
    }
}

/// Katalog, který má zprávu klíče `key`: katalog jazyka, jinak čeština.
///
/// [en] The catalog that has the message of `key`: the language's catalog, otherwise Czech.
fn catalog_for(lang: Lang, key: T) -> &'static Catalog {
    let c = catalog(lang);
    if c.bundle.has_message(&key_id(key)) {
        c
    } else {
        builtin(Lang::Cs)
    }
}

/// Problém při načítání jazykového balíčku (soubor a druh problému).
///
/// [en] A problem while loading a language pack (the file and the kind of problem).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackProblem {
    /// Soubor nejde přečíst nebo je příliš velký.
    ///
    /// [en] The file cannot be read or is too large.
    Unreadable(String),
    /// Název souboru není kód jazyka (např. `uk.ftl`), nebo je to vestavěný jazyk.
    ///
    /// [en] The file name is not a language code (e.g. `uk.ftl`) or is a built-in language.
    BadName(String),
    /// Jazyk s tímto kódem už byl načten z jiného souboru.
    ///
    /// [en] A language with this code was already loaded from another file.
    Duplicate(String),
    /// Soubor obsahuje chyby syntaxe (načte se, chybné zprávy se přeskočí); počet chyb.
    ///
    /// [en] The file has syntax errors (it is loaded, the faulty messages are skipped); the
    /// number of errors.
    Syntax(String, usize),
}

/// Největší přijatá velikost souboru balíčku v bajtech.
///
/// [en] The largest accepted size of a pack file in bytes.
const MAX_PACK_BYTES: u64 = 2_000_000;

/// Kód jazyka z názvu souboru: `uk.ftl`, `uk-UA.ftl` i `ua.ftl` (známá záměna kódu země) dají
/// `uk`; vestavěné jazyky a neplatné názvy dají `None`.
///
/// [en] Language code from a file name: `uk.ftl`, `uk-UA.ftl` and `ua.ftl` (a known mix-up
/// with the country code) give `uk`; built-in languages and invalid names give `None`.
fn code_from_file_name(stem: &str) -> Option<String> {
    let lower = stem.to_ascii_lowercase().replace('_', "-");
    let base = lower.split('-').next().unwrap_or("");
    if !(2..=3).contains(&base.len()) || !base.chars().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    let code = match base {
        "ua" => "uk",
        "cz" => "cs",
        "gb" | "us" => "en",
        "jp" => "ja",
        "dk" => "da",
        "se" => "sv",
        "gr" => "el",
        other => other,
    };
    (code != "cs" && code != "en").then(|| code.to_owned())
}

/// Načte jazykové balíčky `*.ftl` ze složky `dir` (chybějící složka = žádné) a sestaví z nich
/// a z vestavěných balíčků nový seznam; soubor s kódem vestavěného jazyka vestavěný balíček
/// nahradí (na stejné pozici). Vrací nalezené problémy; chybný soubor ostatní nezastaví.
///
/// [en] Loads the `*.ftl` language packs from the folder `dir` (a missing folder = none) and
/// builds a new list from them and the embedded packs; a file with the code of an embedded
/// language replaces the embedded pack (at the same position). Returns the problems found; a
/// faulty file does not stop the others.
pub fn load_packs(dir: &std::path::Path) -> Vec<PackProblem> {
    let mut problems = Vec::new();
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    files.sort();
    let mut packs: Vec<&'static Pack> = builtin_packs().to_vec();
    let mut from_files: Vec<String> = Vec::new();
    for path in files {
        if path.extension().and_then(|e| e.to_str()) != Some("ftl") {
            continue;
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let Some(code) = code_from_file_name(stem) else {
            problems.push(PackProblem::BadName(name));
            continue;
        };
        if from_files.contains(&code) {
            problems.push(PackProblem::Duplicate(name));
            continue;
        }
        let too_big = std::fs::metadata(&path).map_or(true, |m| m.len() > MAX_PACK_BYTES);
        let Some(text) = (!too_big)
            .then(|| std::fs::read_to_string(&path).ok())
            .flatten()
        else {
            problems.push(PackProblem::Unreadable(name));
            continue;
        };
        if let Err((_, errors)) = fluent_bundle::FluentResource::try_new(text.clone()) {
            problems.push(PackProblem::Syntax(name, errors.len()));
        }
        let pack = make_pack(&code, &text);
        match packs.iter().position(|p| p.code == code) {
            Some(i) => packs[i] = pack,
            None if packs.len() < u8::MAX as usize => packs.push(pack),
            None => break,
        }
        from_files.push(code);
    }
    if let Ok(mut list) = PACKS.write() {
        *list = packs;
    }
    problems
}

/// Text hlášení o problému s balíčkem v jazyce `lang`.
///
/// [en] The text of the message about a pack problem in language `lang`.
pub fn pack_problem_text(lang: Lang, problem: &PackProblem) -> String {
    match problem {
        PackProblem::Unreadable(f) => tr_args(lang, T::LanguageProblemUnreadable, &[("file", f)]),
        PackProblem::BadName(f) => tr_args(lang, T::LanguageProblemBadName, &[("file", f)]),
        PackProblem::Duplicate(f) => tr_args(lang, T::LanguageProblemDuplicate, &[("file", f)]),
        PackProblem::Syntax(f, n) => tr_args(
            lang,
            T::LanguageProblemSyntax,
            &[("file", f), ("n", &n.to_string())],
        ),
    }
}

/// Všechny dostupné jazyky: čeština, angličtina a jazykové balíčky (vestavěné i načtené).
///
/// [en] All available languages: Czech, English and the language packs (embedded and loaded).
pub fn languages() -> Vec<Lang> {
    let n = packs().len();
    [Lang::Cs, Lang::En]
        .into_iter()
        .chain((0..n).map(|i| Lang::Ext(i as u8)))
        .collect()
}

/// Šablona překladu: soubor `.ftl` se všemi klíči a texty jazyka `base` (čeština nebo
/// angličtina) a hlavičkou, kterou překladatel vyplní.
///
/// [en] Translation template: an `.ftl` file with all keys and the texts of the language
/// `base` (Czech or English) and a header the translator fills in.
pub fn template(base: Lang) -> String {
    let (source, intro) = if base.base() == Lang::En {
        (
            FTL_EN,
            "# LogicFlow – translation template.\n\
             # Save the file as <language code>.ftl (ISO 639-1: uk.ftl, sk.ftl, de.ftl) into the `lang` folder\n\
             # next to the settings file. Translate only the text after the `=`; keep the keys, the\n\
             # `{ $x }` parameters and the `[one] [few] *[other]` variants. Missing texts are taken from Czech.\n\n\
             language-name = Name of the language in that language\n\
             language-author = Your name\n\n",
        )
    } else {
        (
            FTL_CS,
            "# LogicFlow – šablona překladu.\n\
             # Soubor uložte jako <kód jazyka>.ftl (ISO 639-1: uk.ftl, sk.ftl, de.ftl) do složky `lang`\n\
             # vedle souboru s nastavením. Překládejte jen text za `=`; klíče, parametry `{ $x }`\n\
             # a varianty `[one] [few] *[other]` ponechte. Chybějící texty se berou z češtiny.\n\n\
             language-name = Název jazyka v tomto jazyce\n\
             language-author = Vaše jméno\n\n",
        )
    };
    let body: String = source
        .lines()
        .filter(|l| !l.starts_with("language-name") && !l.starts_with("language-author"))
        .map(|l| format!("{l}\n"))
        .collect();
    format!("{intro}{body}")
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
    Catalog::format(&catalog_for(lang, key).bundle, key, Some(&fluent_args))
}

/// Text pro klíč `key` s počtem `n` v parametru `$n`; `.ftl` může podle počtu vybírat tvar
/// (`[one]`, `[few]`, `[other]`).
///
/// [en] Text for key `key` with the count `n` in argument `$n`; the `.ftl` file can pick a
/// form by the count (`[one]`, `[few]`, `[other]`).
pub fn tr_count(lang: Lang, key: T, n: usize) -> String {
    let mut fluent_args = fluent_bundle::FluentArgs::new();
    fluent_args.set("n", n as u64);
    Catalog::format(&catalog_for(lang, key).bundle, key, Some(&fluent_args))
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

    /// Názvy souborů balíčků dávají kód jazyka; vestavěné jazyky a nesmysly se odmítnou.
    ///
    /// [en] Pack file names give the language code; built-in languages and nonsense are
    /// rejected.
    #[test]
    fn pack_file_names() {
        assert_eq!(code_from_file_name("uk").as_deref(), Some("uk"));
        assert_eq!(code_from_file_name("uk-UA").as_deref(), Some("uk"));
        assert_eq!(code_from_file_name("UA").as_deref(), Some("uk"));
        assert_eq!(code_from_file_name("de_AT").as_deref(), Some("de"));
        assert_eq!(code_from_file_name("cs"), None);
        assert_eq!(code_from_file_name("en-GB"), None);
        assert_eq!(code_from_file_name("preklad"), None);
        assert_eq!(code_from_file_name("x"), None);
        assert_eq!(code_from_file_name("u1"), None);
    }

    /// Balíček se načte ze složky, chybějící texty se vezmou z češtiny, tvary čísel
    /// řídí jazyk balíčku a vadné soubory se hlásí, ale ostatní nezastaví.
    ///
    /// [en] A pack is loaded from the folder, missing texts come from Czech, the number
    /// forms follow the pack's language and faulty files are reported without stopping
    /// the others.
    #[test]
    fn loads_language_packs() {
        let dir = std::env::temp_dir().join(format!("logicflow-lang-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        write(
            "ua.ftl",
            "language-name = Українська\nlanguage-author = Test\nmenu-file = Файл\n\
             group-unconnected = { $n ->\n    [one] jeden\n   *[other] mnoho\n}\n",
        );
        write("uk-UA.ftl", "menu-file = Duplicitní\n");
        write("preklad.ftl", "menu-file = x\n");
        write("tlh.ftl", "menu-file = Datei\nbroken = { $x\n");
        write("cs.ftl", "menu-file = Soubor\n");
        write(
            "ru.ftl",
            "language-name = Rusky ze složky\nmenu-file = Файл (z lang)\n",
        );
        write("poznamky.txt", "ignorováno");
        let ru_before = Lang::from_code("ru").expect("ruština je vestavěná");

        let problems = load_packs(&dir);
        assert!(problems.contains(&PackProblem::Duplicate("uk-UA.ftl".into())));
        assert!(problems.contains(&PackProblem::BadName("preklad.ftl".into())));
        assert!(problems.contains(&PackProblem::BadName("cs.ftl".into())));
        assert!(
            problems
                .iter()
                .any(|p| matches!(p, PackProblem::Syntax(f, _) if f == "tlh.ftl"))
        );

        let uk = Lang::from_code("uk").expect("ukrajinština je načtena");
        let de = Lang::from_code("tlh").expect("klingonština je načtena");
        assert_ne!(uk, de);
        assert_eq!(uk.code(), "uk");
        assert_eq!(Lang::from_code("xx"), None);
        // Vestavěné balíčky zůstávají, načtené se přidají; soubor `ru.ftl` nahradí vestavěnou
        // ruštinu na stejné pozici.
        // [en] The embedded packs stay, the loaded ones are added; the file `ru.ftl` replaces
        // the embedded Russian at the same position.
        assert_eq!(languages().len(), 2 + FTL_PACKS.len() + 2);
        assert_eq!(Lang::from_code("ru"), Some(ru_before));
        assert_eq!(tr(ru_before, T::MenuFile), "Файл (z lang)");
        assert_eq!(ru_before.info().0, "Rusky ze složky");

        // Vlastní text, vlastní hlavička a náhrada z češtiny.
        // [en] Own text, own header and the fallback from Czech.
        assert_eq!(tr(uk, T::MenuFile), "Файл");
        assert_eq!(uk.info(), ("Українська".to_owned(), "Test".to_owned()));
        assert_eq!(tr(uk, T::MenuEdit), tr(Lang::Cs, T::MenuEdit));
        assert_eq!(tr(de, T::MenuFile), "Datei");
        assert_eq!(de.info().0, "tlh");
        // Parametrický text chybí-li, vezme se česká zpráva; je-li, použije se balíček.
        // [en] A parametric text uses the Czech message if missing, the pack's own otherwise.
        assert_eq!(tr_count(uk, T::GroupUnconnected, 1), "jeden");
        assert_eq!(tr_count(uk, T::GroupUnconnected, 5), "mnoho");
        assert_eq!(
            tr_args(de, T::UpdateAvailable, &[("v", "0.4.0")]),
            tr_args(Lang::Cs, T::UpdateAvailable, &[("v", "0.4.0")])
        );
        assert_eq!(uk.base(), Lang::Cs);

        // Nová nahrání nahradí seznam; po odstranění složky zbydou vestavěné jazyky.
        // [en] A new load replaces the list; with the folder gone only the embedded languages
        // remain.
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(load_packs(&dir).is_empty());
        assert_eq!(languages().len(), 2 + FTL_PACKS.len());
        assert_eq!(tr(uk, T::MenuFile), tr(Lang::Cs, T::MenuFile));
        assert_eq!(tr(ru_before, T::MenuFile), "Файл");
    }

    /// Vestavěné balíčky (němčina, francouzština, polština, maďarština, ruština) jdou přečíst,
    /// mají právě klíče výčtu `T` a stejné parametry `{ $x }` jako angličtina a vlastní hlavičku.
    ///
    /// [en] The embedded packs (German, French, Polish, Hungarian, Russian) parse, have exactly
    /// the keys of the `T` enum and the same `{ $x }` parameters as English, and their own
    /// header.
    #[test]
    fn embedded_packs_are_complete() {
        // Klíče a parametry zpráv jednoho zdroje.
        // [en] The keys and parameters of the messages of one source.
        fn messages(src: &str) -> std::collections::BTreeMap<String, Vec<String>> {
            src.lines()
                .filter(|l| l.starts_with(|c: char| c.is_ascii_lowercase()))
                .filter_map(|l| l.split_once(" = "))
                .map(|(id, text)| {
                    let mut params: Vec<String> = text
                        .split("{ $")
                        .skip(1)
                        .filter_map(|t| t.split(" }").next().map(str::to_owned))
                        .collect();
                    params.sort();
                    (id.to_owned(), params)
                })
                .collect()
        }
        let english = messages(FTL_EN);
        let expected: BTreeSet<String> = T::ALL.iter().map(|&k| key_id(k)).collect();
        for &(code, src) in FTL_PACKS {
            let parsed = fluent_bundle::FluentResource::try_new(src.to_owned());
            assert!(parsed.is_ok(), "chyba syntaxe v lang/{code}/logicflow.ftl");
            let found = messages(src);
            let keys: BTreeSet<String> = found.keys().cloned().collect();
            assert_eq!(keys, expected, "klíče lang/{code}/logicflow.ftl");
            for (id, params) in &found {
                assert_eq!(params, &english[id], "parametry {id} v lang/{code}");
            }
            assert_eq!(code_from_file_name(code).as_deref(), Some(code));
        }
        let codes: Vec<&str> = FTL_PACKS.iter().map(|p| p.0).collect();
        let mut sorted = codes.clone();
        sorted.sort_unstable();
        assert_eq!(codes, sorted, "FTL_PACKS je seřazeno podle kódu");
        // Katalogy se berou přímo, aby test nezávisel na souběžném načítání ze složky.
        // [en] The catalogs are taken directly so the test does not depend on a concurrent
        // load from a folder.
        for pack in builtin_packs() {
            let name = pack.catalog.own(T::LanguageName);
            assert!(
                name.is_some_and(|n| n != pack.code),
                "language-name v {}",
                pack.code
            );
            assert!(
                pack.catalog
                    .own(T::LanguageAuthor)
                    .is_some_and(|a| !a.is_empty())
            );
        }
        let de = builtin_packs()[0];
        assert_eq!(de.code, "de");
        assert_eq!(de.catalog.own(T::MenuFile).as_deref(), Some("Datei"));
    }

    /// Šablona překladu obsahuje všechny klíče, vlastní hlavičku a jde načíst jako balíček.
    ///
    /// [en] The translation template has all keys and its own header and loads as a pack.
    #[test]
    fn template_loads_as_pack() {
        for base in [Lang::Cs, Lang::En] {
            let text = template(base);
            assert!(fluent_bundle::FluentResource::try_new(text.clone()).is_ok());
            assert_eq!(text.matches("language-name =").count(), 1);
            for &k in T::ALL {
                if matches!(k, T::LanguageName | T::LanguageAuthor) {
                    continue;
                }
                assert!(text.contains(&format!("\n{} =", key_id(k))), "{k:?}");
            }
        }
    }

    /// Hlášení o problémech s balíčky se vyplní v obou jazycích a obsahuje název souboru.
    ///
    /// [en] The messages about pack problems are filled in both languages and contain the file
    /// name.
    #[test]
    fn pack_problem_messages() {
        let problems = [
            PackProblem::Unreadable("a.ftl".into()),
            PackProblem::BadName("a.ftl".into()),
            PackProblem::Duplicate("a.ftl".into()),
            PackProblem::Syntax("a.ftl".into(), 3),
        ];
        for lang in [Lang::Cs, Lang::En] {
            for p in &problems {
                let text = pack_problem_text(lang, p);
                assert!(text.starts_with("a.ftl: "), "{text}");
                assert!(!text.contains('{') && !text.contains('$'), "{text}");
            }
        }
        assert!(pack_problem_text(Lang::Cs, &problems[3]).contains('3'));
    }
}
