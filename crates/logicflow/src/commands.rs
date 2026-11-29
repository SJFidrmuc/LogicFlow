//! Jednotný seznam příkazů: každá akce programu má na jednom místě název (česky
//! i anglicky), klávesovou zkratku, oblast platnosti a podmínku dostupnosti.
//!
//! Klávesy, hlavní nabídky, tlačítka v panelech a později kontextová nabídka
//! a panel nástrojů (i dotyková verze) berou příkazy odsud – zkratka se tak
//! nikde nepíše dvakrát a v nabídkách je vždy vidět.
//!
//! [en] Unified list of commands: every action of the program has its name (Czech
//! and English), keyboard shortcut, scope and availability condition in one place.
//!
//! Keys, main menus, panel buttons and later the context menu and the toolbar
//! (also the touch version) take commands from here – a shortcut is thus never
//! written twice and is always visible in the menus.

use crate::i18n::{Lang, T, tr};
use crate::project::Project;
use egui::{Event, Key, Modifiers, Ui};

/// Klávesová zkratka: modifikátory a klávesa.
///
/// [en] Keyboard shortcut: modifiers and key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    /// Modifikátory (Ctrl / Cmd, Shift, Alt).
    ///
    /// [en] Modifiers (Ctrl / Cmd, Shift, Alt).
    pub mods: Modifiers,
    /// Klávesa (logická – podle rozložení klávesnice).
    ///
    /// [en] Key (logical – according to the keyboard layout).
    pub key: Key,
}

impl Shortcut {
    /// Text zkratky pro nabídky a nápovědu, např. „Ctrl+Shift+Z“ nebo „mezerník“.
    /// Na macOS se místo Ctrl píše Cmd.
    ///
    /// [en] Shortcut text for menus and help, e.g. "Ctrl+Shift+Z" or "Space".
    /// On macOS, Cmd is written instead of Ctrl.
    pub fn text(self, lang: Lang, mac: bool) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.mods.command || self.mods.ctrl || self.mods.mac_cmd {
            parts.push(if mac { "Cmd" } else { "Ctrl" });
        }
        if self.mods.shift {
            parts.push("Shift");
        }
        if self.mods.alt {
            parts.push(if mac { "Option" } else { "Alt" });
        }
        let key = match (self.key, lang) {
            (Key::Space, Lang::Cs) => "mezerník",
            (Key::Space, Lang::En) => "Space",
            (Key::ArrowRight, Lang::Cs) => "šipka vpravo",
            (Key::ArrowRight, Lang::En) => "Right arrow",
            (Key::Escape, _) => "Esc",
            (key, _) => key.name(),
        };
        parts.push(key);
        parts.join("+")
    }
}

/// Kde příkaz z klávesnice platí.
///
/// [en] Where a keyboard command applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// V celém okně (Ctrl+S, mezerník, F1…).
    ///
    /// [en] In the whole window (Ctrl+S, space, F1…).
    Global,
    /// Jen v editoru schématu, nad kterým je myš (Shift+A, G, R, X…).
    ///
    /// [en] Only in the schematic editor under the mouse (Shift+A, G, R, X…).
    Schematic,
}

/// Příkaz programu.
///
/// [en] Program command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Command {
    /// Nový prázdný obvod.
    ///
    /// [en] New empty circuit.
    New,
    /// Otevřít soubor.
    ///
    /// [en] Open a file.
    Open,
    /// Uložit.
    ///
    /// [en] Save.
    Save,
    /// Uložit jako.
    ///
    /// [en] Save as.
    SaveAs,
    /// Importovat hotový obvod ze souboru jako podobvod.
    ///
    /// [en] Import a finished circuit from a file as a subcircuit.
    ImportSubcircuit,
    /// Exportovat obrázek schématu (PNG / SVG, schránka).
    ///
    /// [en] Export a schematic image (PNG / SVG, clipboard).
    ExportImage,
    /// Ukončit program.
    ///
    /// [en] Quit the program.
    Quit,
    /// Zpět.
    ///
    /// [en] Undo.
    Undo,
    /// Znovu.
    ///
    /// [en] Redo.
    Redo,
    /// Nabídka Přidat součástku u ukazatele myši.
    ///
    /// [en] Add component menu at the mouse pointer.
    Add,
    /// Přesunout výběr (končí kliknutím).
    ///
    /// [en] Move the selection (ends with a click).
    Grab,
    /// Otočit výběr (nebo vkládanou součástku) o 90°.
    ///
    /// [en] Rotate the selection (or the component being placed) by 90°.
    Rotate,
    /// Smazat výběr.
    ///
    /// [en] Delete the selection.
    Delete,
    /// Duplikovat výběr a přesouvat kopii.
    ///
    /// [en] Duplicate the selection and move the copy.
    Duplicate,
    /// Kopírovat výběr do schránky (i s vodiči mezi součástkami a podobvody).
    ///
    /// [en] Copy the selection to the clipboard (with the wires between components and subcircuits).
    Copy,
    /// Vyjmout výběr do schránky.
    ///
    /// [en] Cut the selection to the clipboard.
    Cut,
    /// Vložit ze schránky k ukazateli myši.
    ///
    /// [en] Paste from the clipboard at the mouse pointer.
    Paste,
    /// Vybrat vše.
    ///
    /// [en] Select all.
    SelectAll,
    /// Zrušit výběr.
    ///
    /// [en] Deselect.
    SelectNone,
    /// Zrušit rozdělanou akci (nebo výběr).
    ///
    /// [en] Cancel the action in progress (or the selection).
    Cancel,
    /// Zobrazit celé schéma.
    ///
    /// [en] Fit the whole schematic in view.
    FitView,
    /// Vytvořit z výběru podobvod (rozhraní z vodičů, které vedou ven).
    ///
    /// [en] Create a subcircuit from the selection (interface from the wires leading out).
    GroupSelection,
    /// Otevřít vybraný podobvod, nebo se vrátit o úroveň výš.
    ///
    /// [en] Open the selected subcircuit, or go one level up.
    Subcircuit,
    /// Spustit nebo pozastavit simulaci.
    ///
    /// [en] Run or pause the simulation.
    RunPause,
    /// Spustit simulaci (režim simulace, čas běží).
    ///
    /// [en] Run the simulation (simulation mode, time runs).
    Start,
    /// Krok na příští hranu hodin (půl periody).
    ///
    /// [en] Step to the next clock edge (half a period).
    StepEdge,
    /// Krok o celou periodu hodin (na příští náběžnou hranu).
    ///
    /// [en] Step by a whole clock period (to the next rising edge).
    StepCycle,
    /// Zastavit simulaci – zpět do režimu úprav, stav obvodu zůstává.
    ///
    /// [en] Stop the simulation – back to edit mode, the circuit state stays.
    Stop,
    /// Jeden takt simulace (při pozastavení; z režimu úprav přejde do pozastavené simulace).
    ///
    /// [en] One simulation tick (when paused; from edit mode it switches to a paused simulation).
    Step,
    /// Restartovat simulaci.
    ///
    /// [en] Restart the simulation.
    ResetSim,
    /// Další pracovní plocha.
    ///
    /// [en] Next workspace.
    NextWorkspace,
    /// Předchozí pracovní plocha.
    ///
    /// [en] Previous workspace.
    PrevWorkspace,
    /// Nápověda.
    ///
    /// [en] Help.
    Help,
}

/// Ctrl (na macOS Cmd).
///
/// [en] Ctrl (Cmd on macOS).
const CMD: Modifiers = Modifiers::COMMAND;
/// Ctrl+Shift (na macOS Cmd+Shift).
///
/// [en] Ctrl+Shift (Cmd+Shift on macOS).
const CMD_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::COMMAND
};
/// Bez modifikátorů.
///
/// [en] No modifiers.
const NONE: Modifiers = Modifiers::NONE;

impl Command {
    /// Všechny příkazy (pořadí = pořadí v nápovědě).
    ///
    /// [en] All commands (order = order in the help).
    pub const ALL: [Command; 33] = [
        Command::New,
        Command::Open,
        Command::Save,
        Command::SaveAs,
        Command::ImportSubcircuit,
        Command::ExportImage,
        Command::Quit,
        Command::Undo,
        Command::Redo,
        Command::Add,
        Command::Grab,
        Command::Rotate,
        Command::Delete,
        Command::Duplicate,
        Command::Copy,
        Command::Cut,
        Command::Paste,
        Command::SelectAll,
        Command::SelectNone,
        Command::Cancel,
        Command::FitView,
        Command::Subcircuit,
        Command::GroupSelection,
        Command::Start,
        Command::RunPause,
        Command::Step,
        Command::StepEdge,
        Command::StepCycle,
        Command::Stop,
        Command::ResetSim,
        Command::NextWorkspace,
        Command::PrevWorkspace,
        Command::Help,
    ];

    /// Klávesové zkratky; první se ukazuje v nabídkách, další jsou alternativy.
    ///
    /// [en] Keyboard shortcuts; the first is shown in menus, the others are alternatives.
    pub fn shortcuts(self) -> &'static [Shortcut] {
        use Command::*;
        // Struktura zapsaná přímo (ne voláním funkce), aby šlo vrátit odkaz na konstantu.
        // [en] The struct is written directly (not by a function call) so that a reference to a constant can be returned.
        macro_rules! s {
            ($mods:expr, $key:ident) => {
                Shortcut {
                    mods: $mods,
                    key: Key::$key,
                }
            };
        }
        match self {
            New => &[s!(CMD, N)],
            Open => &[s!(CMD, O)],
            Save => &[s!(CMD, S)],
            SaveAs => &[s!(CMD_SHIFT, S)],
            ImportSubcircuit => &[s!(CMD, I)],
            ExportImage => &[s!(CMD, E)],
            Quit => &[s!(CMD, Q)],
            Undo => &[s!(CMD, Z)],
            Redo => &[s!(CMD_SHIFT, Z), s!(CMD, Y)],
            Add => &[s!(Modifiers::SHIFT, A)],
            Grab => &[s!(NONE, G)],
            Rotate => &[s!(NONE, R)],
            Delete => &[s!(NONE, X), s!(NONE, Delete)],
            Duplicate => &[s!(Modifiers::SHIFT, D)],
            Copy => &[s!(CMD, C)],
            Cut => &[s!(CMD, X)],
            Paste => &[s!(CMD, V)],
            SelectAll => &[s!(NONE, A)],
            SelectNone => &[s!(Modifiers::ALT, A)],
            Cancel => &[s!(NONE, Escape)],
            FitView => &[s!(NONE, Home)],
            Subcircuit => &[s!(NONE, Tab)],
            GroupSelection => &[s!(CMD, G)],
            Start => &[s!(NONE, F5)],
            Stop => &[s!(Modifiers::SHIFT, F5)],
            RunPause => &[s!(NONE, Space)],
            Step => &[s!(NONE, ArrowRight)],
            StepEdge => &[s!(Modifiers::SHIFT, ArrowRight)],
            StepCycle => &[s!(CMD, ArrowRight)],
            ResetSim => &[s!(CMD, R)],
            NextWorkspace => &[s!(CMD, PageDown)],
            PrevWorkspace => &[s!(CMD, PageUp)],
            Help => &[s!(NONE, F1)],
        }
    }

    /// Hlavní zkratka (ukazuje se v nabídkách a tooltipech).
    ///
    /// [en] Main shortcut (shown in menus and tooltips).
    pub fn shortcut(self) -> Shortcut {
        self.shortcuts()[0]
    }

    /// Kde příkaz z klávesnice platí.
    ///
    /// [en] Where the keyboard command applies.
    pub fn scope(self) -> Scope {
        use Command::*;
        match self {
            Add | Grab | Rotate | Delete | Duplicate | Copy | Cut | Paste | SelectAll
            | SelectNone | Cancel | FitView | Subcircuit | GroupSelection => Scope::Schematic,
            _ => Scope::Global,
        }
    }

    /// Platí zkratka i při psaní do textového pole? (Ctrl+S ano, Ctrl+Z nebo
    /// mezerník ne – ty patří textovému poli.)
    ///
    /// [en] Does the shortcut work while typing in a text field? (Ctrl+S yes, Ctrl+Z or
    /// space no – those belong to the text field.)
    pub fn while_typing(self) -> bool {
        use Command::*;
        matches!(
            self,
            New | Open
                | Save
                | SaveAs
                | Quit
                | Start
                | Stop
                | ResetSim
                | NextWorkspace
                | PrevWorkspace
                | Help
        )
    }

    /// Název příkazu (bez zkratky).
    ///
    /// [en] Command name (without the shortcut).
    pub fn label(self, lang: Lang) -> &'static str {
        use Command::*;
        tr(
            lang,
            match self {
                New => T::New,
                Open => T::Open,
                Save => T::Save,
                SaveAs => T::SaveAs,
                ImportSubcircuit => T::CmdImportSubcircuit,
                ExportImage => T::CmdExportImage,
                Quit => T::Quit,
                Undo => T::Undo,
                Redo => T::Redo,
                Add => T::CmdAdd,
                Grab => T::CmdGrab,
                Rotate => T::CmdRotate,
                Delete => T::CmdDelete,
                Duplicate => T::CmdDuplicate,
                Copy => T::CmdCopy,
                Cut => T::CmdCut,
                Paste => T::CmdPaste,
                SelectAll => T::CmdSelectAll,
                SelectNone => T::CmdSelectNone,
                Cancel => T::CmdCancel,
                FitView => T::FitView,
                Subcircuit => T::CmdSubcircuit,
                GroupSelection => T::CmdGroup,
                RunPause => T::CmdRunPause,
                Start => T::CmdStart,
                Stop => T::CmdStop,
                Step => T::Step,
                StepEdge => T::CmdStepEdge,
                StepCycle => T::CmdStepCycle,
                ResetSim => T::ResetSim,
                NextWorkspace => T::CmdNextWorkspace,
                PrevWorkspace => T::CmdPrevWorkspace,
                Help => T::Manual,
            },
        )
    }

    /// Název podle aktuálního stavu (Spustit / Pozastavit, Otevřít podobvod / Zpět
    /// o úroveň výš) – pro nabídky a tlačítka.
    ///
    /// [en] Name according to the current state (Run / Pause, Open subcircuit / Back one
    /// level) – for menus and buttons.
    pub fn label_for(self, lang: Lang, project: &Project) -> &'static str {
        match self {
            Command::RunPause => tr(
                lang,
                match (project.is_simulating(), project.running) {
                    (false, _) => T::Run,
                    (true, true) => T::Pause,
                    (true, false) => T::Resume,
                },
            ),
            Command::Subcircuit if project.selected_subcircuit().is_some() => {
                tr(lang, T::CmdOpenSubcircuit)
            }
            Command::Subcircuit if project.selected_block().is_some() => tr(lang, T::CmdOpenBlock),
            Command::Subcircuit => tr(lang, T::CmdBackToParent),
            _ => self.label(lang),
        }
    }

    /// Název se zkratkou v závorce, např. „Smazat (X)“ – pro tlačítka v panelech.
    ///
    /// [en] Name with the shortcut in brackets, e.g. "Delete (X)" – for panel buttons.
    pub fn button_text(self, lang: Lang, project: &Project) -> String {
        with_shortcut(self.label_for(lang, project), self, lang)
    }

    /// Dá se příkaz právě teď provést? (Nedostupné položky nabídek jsou zašedlé.)
    ///
    /// [en] Can the command be carried out right now? (Unavailable menu items are greyed out.)
    pub fn available(self, project: &Project) -> bool {
        use Command::*;
        if self.blocked_by_simulation(project) {
            return false;
        }
        match self {
            Undo => project.can_undo(),
            Redo => project.can_redo(),
            Grab | Rotate | Delete | Duplicate | Copy | Cut | SelectNone => {
                !project.selection.is_empty()
            }
            GroupSelection => !project.selection.comps.is_empty(),
            SelectAll => !project.circuit.components.is_empty(),
            ExportImage => {
                !project.circuit.components.is_empty() || !project.circuit.wires.is_empty()
            }
            Subcircuit => {
                project.selected_subcircuit().is_some()
                    || project.selected_block().is_some()
                    || project.sheet.is_some()
            }
            Step => !project.running,
            StepEdge | StepCycle => !project.running && project.has_clocks(),
            Start => !(project.is_simulating() && project.running),
            Stop => project.is_simulating(),
            _ => true,
        }
    }

    /// Mění příkaz schéma (přidání, přesun, otočení, mazání, Zpět / Znovu)?
    ///
    /// [en] Does the command change the schematic (adding, moving, rotating, deleting, Undo / Redo)?
    pub fn edits(self) -> bool {
        use Command::*;
        matches!(
            self,
            Add | Grab
                | Rotate
                | Delete
                | Duplicate
                | Cut
                | Paste
                | Undo
                | Redo
                | ImportSubcircuit
                | GroupSelection
        )
    }

    /// Je příkaz nedostupný jen proto, že běží režim simulace (schéma je zamčené)?
    ///
    /// [en] Is the command unavailable only because simulation mode is on (the schematic is locked)?
    pub fn blocked_by_simulation(self, project: &Project) -> bool {
        self.edits() && !project.can_edit()
    }
}

/// Text se zkratkou příkazu v závorce, např. „Zpět o úroveň výš (Tab)“.
///
/// [en] Text with the command shortcut in brackets, e.g. "Back one level (Tab)".
pub fn with_shortcut(text: &str, cmd: Command, lang: Lang) -> String {
    format!("{text} ({})", cmd.shortcut().text(lang, false))
}

/// Je to stisk klávesy odpovídající zkratce? Modifikátory se porovnávají přesně
/// (Shift+X tedy není X), Ctrl a Cmd podle systému.
///
/// [en] Is this a key press matching the shortcut? Modifiers are compared exactly
/// (so Shift+X is not X), Ctrl and Cmd according to the system.
fn matches(event: &Event, sc: Shortcut) -> bool {
    matches!(
        event,
        Event::Key { key, modifiers, pressed: true, .. }
            if *key == sc.key && modifiers.matches_exact(sc.mods)
    )
}

/// Vybere ze vstupu stisky zkratek příkazů dané oblasti a odebere je, aby je nikdo
/// jiný nezpracoval. Při psaní do textového pole se berou jen příkazy, které tam
/// platí. Vrací příkazy v pořadí stisků.
///
/// [en] Takes the presses of command shortcuts of the given scope from the input and
/// removes them so that nobody else handles them. While typing in a text field, only
/// commands that apply there are taken. Returns the commands in the order of presses.
pub fn take_pressed(ctx: &egui::Context, scope: Scope) -> Vec<Command> {
    let typing = ctx.egui_wants_keyboard_input();
    let candidates: Vec<Command> = Command::ALL
        .into_iter()
        .filter(|c| c.scope() == scope && (!typing || c.while_typing()))
        .collect();
    let mut found = Vec::new();
    let mut pasted = None;
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            // Ctrl+C / X / V posílá systém jako zvláštní události, ne jako klávesy.
            // [en] Ctrl+C / X / V are sent by the system as special events, not as keys.
            let hit = match e {
                Event::Copy => Some(Command::Copy),
                Event::Cut => Some(Command::Cut),
                Event::Paste(text) => {
                    pasted = Some(text.clone());
                    Some(Command::Paste)
                }
                _ => candidates
                    .iter()
                    .find(|c| c.shortcuts().iter().any(|&sc| matches(e, sc)))
                    .copied(),
            }
            .filter(|c| candidates.contains(c));
            if let Some(c) = hit {
                found.push(c);
            }
            hit.is_none()
        });
    });
    if let Some(text) = pasted.filter(|_| found.contains(&Command::Paste)) {
        ctx.data_mut(|d| d.insert_temp(paste_id(), text));
    }
    found
}

/// Klíč textu vloženého v tomto snímku (Ctrl+V).
///
/// [en] Key of the text pasted in this frame (Ctrl+V).
fn paste_id() -> egui::Id {
    egui::Id::unique("logicflow-paste")
}

/// Klíč posledního obsahu zkopírovaného v tomto okně (pro Vložit z nabídky).
///
/// [en] Key of the last content copied in this window (for Paste from a menu).
fn clipboard_id() -> egui::Id {
    egui::Id::unique("logicflow-clipboard")
}

/// Uloží text do systémové schránky a zapamatuje si ho i pro Vložit z nabídky.
///
/// [en] Puts the text into the system clipboard and also remembers it for Paste from a menu.
pub fn set_clipboard(ctx: &egui::Context, text: String) {
    ctx.copy_text(text.clone());
    ctx.data_mut(|d| d.insert_temp(clipboard_id(), text));
}

/// Je co vložit z nabídky (něco zkopírovaného v tomto okně)?
///
/// [en] Is there anything to paste from a menu (something copied in this window)?
pub fn has_clipboard(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<String>(clipboard_id()).is_some())
}

/// Text k vložení: ze systémové schránky při Ctrl+V v tomto snímku, jinak naposledy
/// zkopírovaný obsah v tomto okně (Vložit z nabídky).
///
/// [en] Text to paste: from the system clipboard on Ctrl+V in this frame, otherwise the
/// content copied last in this window (Paste from a menu).
pub fn take_paste(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|d| d.remove_temp::<String>(paste_id()))
        .or_else(|| ctx.data(|d| d.get_temp::<String>(clipboard_id())))
}

/// Položka nabídky pro příkaz: název podle stavu, zkratka vpravo, zašedlá, když
/// příkaz nejde provést. Vrací `true`, když na ni uživatel klikl.
///
/// [en] Menu item for a command: name according to the state, shortcut on the right,
/// greyed out when the command cannot be carried out. Returns `true` when clicked.
pub fn menu_item(ui: &mut Ui, cmd: Command, lang: Lang, project: &Project) -> bool {
    let mac = ui.ctx().os() == egui::os::OperatingSystem::Mac;
    let button = egui::Button::new(cmd.label_for(lang, project))
        .shortcut_text(cmd.shortcut().text(lang, mac));
    // Vložit z nabídky potřebuje něco zkopírovaného v tomto okně.
    // [en] Paste from a menu needs something copied in this window.
    let enabled = cmd.available(project) && (cmd != Command::Paste || has_clipboard(ui.ctx()));
    let response = ui.add_enabled(enabled, button);
    let response = if cmd.blocked_by_simulation(project) {
        response.on_disabled_hover_text(tr(lang, project.locked_hint()))
    } else {
        response
    };
    response.clicked()
}

/// Vybere ze vstupu stisk zkratky jednoho příkazu (bez ohledu na oblast).
///
/// [en] Takes a press of one command's shortcut from the input (regardless of the scope).
pub fn take(ctx: &egui::Context, cmd: Command) -> bool {
    let mut found = false;
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            let hit = cmd.shortcuts().iter().any(|&sc| matches(e, sc));
            found |= hit;
            !hit
        });
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Každá zkratka patří jen jednomu příkazu (v rámci stejné oblasti i napříč –
    /// globální zkratky platí i nad schématem).
    ///
    /// [en] Every shortcut belongs to one command only (within the same scope and
    /// across – global shortcuts also work over the schematic).
    #[test]
    fn shortcuts_are_unique() {
        let mut seen: Vec<(Shortcut, Command)> = Vec::new();
        for cmd in Command::ALL {
            for &sc in cmd.shortcuts() {
                if let Some((_, other)) = seen.iter().find(|(s, _)| *s == sc) {
                    panic!("{cmd:?} a {other:?} mají stejnou zkratku {sc:?}");
                }
                seen.push((sc, cmd));
            }
        }
    }

    /// Seznam ALL obsahuje každý příkaz právě jednou a každý má oba texty.
    ///
    /// [en] The ALL list contains every command exactly once and each has both texts.
    #[test]
    fn all_commands_have_texts() {
        for (i, cmd) in Command::ALL.iter().enumerate() {
            assert!(!Command::ALL[..i].contains(cmd), "{cmd:?} je v ALL dvakrát");
            for lang in [Lang::Cs, Lang::En] {
                assert!(!cmd.label(lang).is_empty(), "{cmd:?} nemá text");
            }
            assert_ne!(
                cmd.label(Lang::Cs),
                cmd.label(Lang::En),
                "{cmd:?} nemá překlad"
            );
        }
    }

    /// Texty zkratek.
    ///
    /// [en] Shortcut texts.
    #[test]
    fn shortcut_texts() {
        assert_eq!(
            Command::Redo.shortcut().text(Lang::Cs, false),
            "Ctrl+Shift+Z"
        );
        assert_eq!(Command::Redo.shortcut().text(Lang::En, true), "Cmd+Shift+Z");
        assert_eq!(
            Command::RunPause.shortcut().text(Lang::Cs, false),
            "mezerník"
        );
        assert_eq!(
            Command::Step.shortcut().text(Lang::En, false),
            "Right arrow"
        );
        assert_eq!(
            Command::SelectNone.shortcut().text(Lang::Cs, false),
            "Alt+A"
        );
        assert_eq!(Command::Cancel.shortcut().text(Lang::Cs, false), "Esc");
        assert_eq!(
            Command::StepCycle.shortcut().text(Lang::Cs, false),
            "Ctrl+šipka vpravo"
        );
    }

    /// Nápověda (kapitola Klávesové zkratky) uvádí všechny zkratky příkazů v obou jazycích.
    ///
    /// [en] The help (Keyboard shortcuts chapter) lists all command shortcuts in both languages.
    #[test]
    fn help_lists_all_shortcuts() {
        for (lang, dir) in [(Lang::Cs, "cs"), (Lang::En, "en")] {
            let file = format!(
                "{}/../../docs/napoveda/{dir}/src/klavesove-zkratky.md",
                env!("CARGO_MANIFEST_DIR")
            );
            let text = std::fs::read_to_string(&file).expect("kapitola nápovědy");
            for cmd in Command::ALL {
                for sc in cmd.shortcuts() {
                    let key = sc.text(lang, false);
                    assert!(
                        text.split(['|', ',']).any(|cell| cell.trim() == key),
                        "{file}: chybí zkratka {key} ({cmd:?})"
                    );
                }
            }
        }
    }

    /// V režimu simulace jsou úpravy zablokované, ovládání simulace ne.
    ///
    /// [en] In simulation mode edits are blocked, simulation controls are not.
    #[test]
    fn simulation_blocks_edits() {
        let mut c = logicflow_core::Circuit::default();
        c.add_component(
            logicflow_core::ComponentKind::Switch { on: false },
            logicflow_core::Point::new(0, 0),
        );
        let mut p = Project::new(c);
        p.select_all();
        assert!(Command::Delete.available(&p));
        assert!(Command::Start.available(&p) && !Command::Stop.available(&p));
        p.start_simulation();
        for cmd in [
            Command::Delete,
            Command::Rotate,
            Command::Grab,
            Command::Add,
        ] {
            assert!(
                !cmd.available(&p) && cmd.blocked_by_simulation(&p),
                "{cmd:?}"
            );
        }
        assert!(Command::Stop.available(&p) && Command::RunPause.available(&p));
        assert!(Command::SelectAll.available(&p) && Command::ResetSim.available(&p));
        assert_eq!(Command::RunPause.label_for(Lang::Cs, &p), "Pozastavit");
        p.edit_while_simulating = true;
        assert!(Command::Delete.available(&p));
    }

    /// Přesné porovnání modifikátorů: Shift+X není X, Ctrl+S není Ctrl+Shift+S.
    ///
    /// [en] Exact modifier matching: Shift+X is not X, Ctrl+S is not Ctrl+Shift+S.
    #[test]
    fn exact_modifiers() {
        let press = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let x = Command::Delete.shortcut();
        assert!(matches(&press(Key::X, Modifiers::NONE), x));
        assert!(!matches(&press(Key::X, Modifiers::SHIFT), x));
        let ctrl = Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        };
        let ctrl_shift = Modifiers {
            shift: true,
            ..ctrl
        };
        assert!(matches(&press(Key::S, ctrl), Command::Save.shortcut()));
        assert!(!matches(
            &press(Key::S, ctrl_shift),
            Command::Save.shortcut()
        ));
        assert!(matches(
            &press(Key::S, ctrl_shift),
            Command::SaveAs.shortcut()
        ));
    }
}
