//! Motivy rozhraní: tmavý (inspirovaný Blenderem) a světlý (projektor ve třídě,
//! snímky do pracovních listů a tisk). Volba „podle systému“ se řídí nastavením
//! operačního systému. Barvy se čtou funkcemi z modulu [`colors`], které vracejí
//! barvu pro právě platný motiv (nastavuje ho [`sync`] na začátku každého snímku).
//!
//! [en] Interface themes: dark (inspired by Blender) and light (classroom projector,
//! pictures for worksheets and printing). The “follow the system” choice follows the
//! operating system setting. Colours are read through the functions of the
//! [`colors`] module, which return the colour for the theme currently in effect (set by
//! [`sync`] at the start of every frame).

use std::sync::atomic::{AtomicBool, Ordering};

use egui::{Color32, CornerRadius, Stroke, Visuals};
use logicflow_core::LogicValue;

/// Volba motivu v nastavení.
///
/// [en] Theme choice in the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    /// Tmavý motiv (výchozí).
    ///
    /// [en] Dark theme (default).
    #[default]
    Dark,
    /// Světlý motiv.
    ///
    /// [en] Light theme.
    Light,
    /// Podle nastavení operačního systému.
    ///
    /// [en] According to the operating system setting.
    System,
}

impl ThemeChoice {
    /// Všechny volby v pořadí nabídky.
    ///
    /// [en] All choices in menu order.
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    /// Hodnota v souboru s nastavením.
    ///
    /// [en] Value in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Dark => "tmavy",
            Self::Light => "svetly",
            Self::System => "system",
        }
    }

    /// Volba podle hodnoty v souboru s nastavením.
    ///
    /// [en] The choice for a value in the settings file.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }

    /// Odpovídající nastavení egui.
    ///
    /// [en] The matching egui setting.
    fn preference(self) -> egui::ThemePreference {
        match self {
            Self::Dark => egui::ThemePreference::Dark,
            Self::Light => egui::ThemePreference::Light,
            Self::System => egui::ThemePreference::System,
        }
    }
}

/// Platí právě světlý motiv? (Nastavuje [`sync`].)
///
/// [en] Is the light theme in effect right now? (Set by [`sync`].)
static LIGHT: AtomicBool = AtomicBool::new(false);

/// Platí světlý motiv?
///
/// [en] Is the light theme in effect?
pub fn is_light() -> bool {
    LIGHT.load(Ordering::Relaxed)
}

/// Přepne barvy na světlý nebo tmavý motiv a vrátí, který platil předtím.
/// Export obrázku tak kreslí ve světlém motivu i v tmavém programu.
///
/// [en] Switches the colours to the light or dark theme and returns which applied before.
/// Image export thus draws in the light theme even in the dark program.
pub fn set_light(light: bool) -> bool {
    LIGHT.swap(light, Ordering::Relaxed)
}

/// Nastaví volbu motivu pro egui a zapamatuje si, který motiv skutečně platí
/// (u volby „podle systému“ podle operačního systému). Volá se na začátku snímku.
///
/// [en] Sets the theme choice for egui and remembers which theme is actually in effect
/// (for “follow the system” according to the operating system). Called at the start of a frame.
pub fn sync(ctx: &egui::Context, choice: ThemeChoice) {
    if ctx.options(|o| o.theme_preference) != choice.preference() {
        ctx.set_theme(choice.preference());
    }
    LIGHT.store(ctx.theme() == egui::Theme::Light, Ordering::Relaxed);
}

/// Sada barev jednoho motivu.
///
/// [en] The colour set of one theme.
struct Palette {
    /// Horní lišta a záhlaví oblastí.
    ///
    /// [en] Top bar and area headers.
    header: Color32,
    /// Pozadí panelů.
    ///
    /// [en] Panel background.
    panel: Color32,
    /// Mezery mezi oblastmi.
    ///
    /// [en] Gaps between areas.
    gap: Color32,
    /// Pozadí plátna schématu.
    ///
    /// [en] Background of the schematic canvas.
    canvas: Color32,
    /// Jemná mřížka.
    ///
    /// [en] Fine grid.
    grid_minor: Color32,
    /// Hrubá mřížka.
    ///
    /// [en] Coarse grid.
    grid_major: Color32,
    /// Tlačítka a pole.
    ///
    /// [en] Buttons and fields.
    widget: Color32,
    /// Tlačítka pod ukazatelem myši.
    ///
    /// [en] Buttons under the mouse pointer.
    widget_hover: Color32,
    /// Barva výběru.
    ///
    /// [en] Selection colour.
    accent: Color32,
    /// Běžný text.
    ///
    /// [en] Regular text.
    text: Color32,
    /// Méně důležitý text.
    ///
    /// [en] Less important text.
    text_weak: Color32,
    /// Obrys součástek.
    ///
    /// [en] Outline of components.
    symbol: Color32,
    /// Výplň značek.
    ///
    /// [en] Fill of symbols.
    symbol_fill: Color32,
    /// Režim simulace (rámeček, štítek).
    ///
    /// [en] Simulation mode (frame, badge).
    simulation: Color32,
    /// Chybová a varovná hláška.
    ///
    /// [en] Error and warning message.
    error: Color32,
    /// Zvýraznění pod ukazatelem myši (obrys, vývod, kreslený vodič).
    ///
    /// [en] Highlight under the mouse pointer (outline, pin, wire being drawn).
    hover: Color32,
    /// Logo „LogicFlow“ v liště.
    ///
    /// [en] The “LogicFlow” logo in the bar.
    brand: Color32,
    /// Varování a pozastavená simulace (oranžová).
    ///
    /// [en] Warnings and paused simulation (orange).
    warn: Color32,
    /// Obrys vybraných součástek a vodičů.
    ///
    /// [en] Outline of selected components and wires.
    selected: Color32,
    /// Text na štítcích v barvě výběru nebo simulace.
    ///
    /// [en] Text on badges in the selection or simulation colour.
    on_badge: Color32,
    /// Výplň bez signálu (LED se stavem Z).
    ///
    /// [en] Fill without a signal (an LED in state Z).
    empty: Color32,
    /// Odkazy.
    ///
    /// [en] Links.
    link: Color32,
    /// Pozadí textových polí.
    ///
    /// [en] Background of text fields.
    extreme: Color32,
    /// Jemné pozadí (pruhované řádky).
    ///
    /// [en] Faint background (striped rows).
    faint: Color32,
    /// Okraje tlačítek a polí.
    ///
    /// [en] Borders of buttons and fields.
    border: Color32,
    /// Okraj oken a nabídek.
    ///
    /// [en] Border of windows and menus.
    window_border: Color32,
    /// Oddělovače a okraje neaktivních prvků.
    ///
    /// [en] Separators and borders of non-interactive widgets.
    separator: Color32,
    /// Hodnoty signálů 0, 1, X, Z.
    ///
    /// [en] Signal values 0, 1, X, Z.
    signals: [Color32; 4],
}

/// Barva z RGB (zkratka pro tabulky barev).
///
/// [en] A colour from RGB (a shorthand for the colour tables).
const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// Tmavý motiv (jako Blender).
///
/// [en] Dark theme (like Blender).
const DARK: Palette = Palette {
    header: rgb(0x30, 0x30, 0x30),
    panel: rgb(0x28, 0x28, 0x28),
    gap: rgb(0x16, 0x16, 0x16),
    canvas: rgb(0x39, 0x39, 0x39),
    grid_minor: rgb(0x41, 0x41, 0x41),
    grid_major: rgb(0x4b, 0x4b, 0x4b),
    widget: rgb(0x54, 0x54, 0x54),
    widget_hover: rgb(0x65, 0x65, 0x65),
    accent: rgb(0x47, 0x72, 0xb3),
    text: rgb(0xe6, 0xe6, 0xe6),
    text_weak: rgb(0xa0, 0xa0, 0xa0),
    symbol: rgb(0xdc, 0xdc, 0xdc),
    symbol_fill: rgb(0x2c, 0x2c, 0x2c),
    simulation: rgb(0xff, 0xb3, 0x47),
    error: rgb(0xff, 0x70, 0x60),
    hover: Color32::WHITE,
    brand: rgb(0x7e, 0xe0, 0x7e),
    warn: rgb(0xff, 0x8c, 0x1a),
    selected: rgb(0xff, 0xa0, 0x30),
    on_badge: Color32::BLACK,
    empty: rgb(0x2a, 0x2a, 0x34),
    link: rgb(0x7a, 0xa6, 0xe8),
    extreme: rgb(0x1d, 0x1d, 0x1d),
    faint: rgb(0x2d, 0x2d, 0x2d),
    border: rgb(0x3d, 0x3d, 0x3d),
    window_border: rgb(0x1a, 0x1a, 0x1a),
    separator: rgb(0x3a, 0x3a, 0x3a),
    signals: [
        rgb(0x2f, 0x7a, 0x3c),
        rgb(0x7e, 0xe0, 0x7e),
        rgb(0xe0, 0x52, 0x52),
        rgb(0x5b, 0x9b, 0xd5),
    ],
};

/// Světlý motiv: světlé plátno, tmavé obrysy; signály tmavší a sytější, 1 se od 0
/// liší i jasem (1 sytá tmavá zelená, 0 světlejší šedozelená).
///
/// [en] Light theme: light canvas, dark outlines; signals darker and more saturated, 1
/// differs from 0 in brightness too (1 saturated dark green, 0 lighter grey-green).
const LIGHT_PALETTE: Palette = Palette {
    header: rgb(0xdd, 0xdd, 0xdb),
    panel: rgb(0xec, 0xec, 0xea),
    gap: rgb(0xc4, 0xc4, 0xc0),
    canvas: rgb(0xf7, 0xf7, 0xf4),
    grid_minor: rgb(0xe9, 0xe9, 0xe4),
    grid_major: rgb(0xd9, 0xd9, 0xd3),
    widget: rgb(0xd2, 0xd2, 0xce),
    widget_hover: rgb(0xc2, 0xc2, 0xbd),
    accent: rgb(0x3a, 0x6c, 0xb5),
    text: rgb(0x1c, 0x1c, 0x1c),
    text_weak: rgb(0x5c, 0x5c, 0x5a),
    symbol: rgb(0x22, 0x22, 0x22),
    symbol_fill: rgb(0xff, 0xff, 0xff),
    simulation: rgb(0xd0, 0x74, 0x00),
    error: rgb(0xc6, 0x28, 0x28),
    hover: rgb(0x1f, 0x5f, 0xbf),
    brand: rgb(0x1f, 0x8a, 0x34),
    warn: rgb(0xc2, 0x5c, 0x00),
    selected: rgb(0xe8, 0x76, 0x00),
    on_badge: Color32::WHITE,
    empty: rgb(0xdc, 0xde, 0xe4),
    link: rgb(0x1f, 0x5f, 0xbf),
    extreme: rgb(0xff, 0xff, 0xff),
    faint: rgb(0xe2, 0xe2, 0xde),
    border: rgb(0xb4, 0xb4, 0xae),
    window_border: rgb(0xa8, 0xa8, 0xa2),
    separator: rgb(0xc8, 0xc8, 0xc3),
    signals: [
        rgb(0x7f, 0xae, 0x86),
        rgb(0x0b, 0x8a, 0x2a),
        rgb(0xd3, 0x2f, 0x2f),
        rgb(0x1e, 0x6f, 0xc2),
    ],
};

/// Sada barev motivu, který právě platí.
///
/// [en] The colour set of the theme currently in effect.
fn palette() -> &'static Palette {
    if is_light() { &LIGHT_PALETTE } else { &DARK }
}

/// Barvy rozhraní pro právě platný motiv.
///
/// [en] Interface colours for the theme currently in effect.
pub mod colors {
    use super::palette;
    use egui::Color32;

    /// Horní lišta a záhlaví oblastí.
    ///
    /// [en] Top bar and area headers.
    pub fn header() -> Color32 {
        palette().header
    }
    /// Pozadí panelů (vlastnosti, hierarchie…).
    ///
    /// [en] Panel background (properties, hierarchy…).
    pub fn panel() -> Color32 {
        palette().panel
    }
    /// Mezery mezi oblastmi.
    ///
    /// [en] Gaps between areas.
    pub fn gap() -> Color32 {
        palette().gap
    }
    /// Pozadí plátna schématu.
    ///
    /// [en] Background of the schematic canvas.
    pub fn canvas() -> Color32 {
        palette().canvas
    }
    /// Jemná mřížka schématu.
    ///
    /// [en] Fine grid of the schematic.
    pub fn grid_minor() -> Color32 {
        palette().grid_minor
    }
    /// Hrubá mřížka schématu (každý pátý bod).
    ///
    /// [en] Coarse grid of the schematic (every fifth point).
    pub fn grid_major() -> Color32 {
        palette().grid_major
    }
    /// Tlačítka a pole (také nestisknuté tlačítko ve schématu).
    ///
    /// [en] Buttons and fields (also an unpressed button in the schematic).
    pub fn widget() -> Color32 {
        palette().widget
    }
    /// Modrá pro výběr, jako v Blenderu.
    ///
    /// [en] Blue for the selection, as in Blender.
    pub fn accent() -> Color32 {
        palette().accent
    }
    /// Běžný text.
    ///
    /// [en] Regular text.
    pub fn text() -> Color32 {
        palette().text
    }
    /// Méně důležitý text (popisky, nápovědy).
    ///
    /// [en] Less important text (captions, hints).
    pub fn text_weak() -> Color32 {
        palette().text_weak
    }
    /// Obrys součástek.
    ///
    /// [en] Outline of components.
    pub fn symbol() -> Color32 {
        palette().symbol
    }
    /// Výplň značek.
    ///
    /// [en] Fill of symbols.
    pub fn symbol_fill() -> Color32 {
        palette().symbol_fill
    }
    /// Rámeček a štítek režimu simulace (jantarová – odlišná od barev signálů).
    ///
    /// [en] Frame and badge of simulation mode (amber – distinct from the signal colours).
    pub fn simulation() -> Color32 {
        palette().simulation
    }
    /// Chybové a varovné hlášky (kmitání, zkrat, chyba souboru).
    ///
    /// [en] Error and warning messages (oscillation, short, file error).
    pub fn error() -> Color32 {
        palette().error
    }
    /// Zvýraznění pod ukazatelem myši.
    ///
    /// [en] Highlight under the mouse pointer.
    pub fn hover() -> Color32 {
        palette().hover
    }
    /// Logo „LogicFlow“ v horní liště.
    ///
    /// [en] The “LogicFlow” logo in the top bar.
    pub fn brand() -> Color32 {
        palette().brand
    }
    /// Varování (vodič by se napojil i jinde, přepsání souboru) a pozastavená simulace.
    ///
    /// [en] Warnings (the wire would connect elsewhere too, overwriting a file) and paused simulation.
    pub fn warn() -> Color32 {
        palette().warn
    }
    /// Obrys vybraných součástek a vodičů.
    ///
    /// [en] Outline of selected components and wires.
    pub fn selected() -> Color32 {
        palette().selected
    }
    /// Text na štítcích v barvě výběru nebo simulace.
    ///
    /// [en] Text on badges in the selection or simulation colour.
    pub fn on_badge() -> Color32 {
        palette().on_badge
    }
    /// Výplň bez signálu (LED se stavem Z).
    ///
    /// [en] Fill without a signal (an LED in state Z).
    pub fn empty() -> Color32 {
        palette().empty
    }
    /// Text na ploše v barvě signálu (jezdec přepínače): tmavý, na sytě tmavé 1
    /// světlého motivu bílý.
    ///
    /// [en] Text on an area in a signal colour (switch slider): dark, white on the
    /// saturated dark 1 of the light theme.
    pub fn on_signal(v: logicflow_core::LogicValue) -> Color32 {
        if super::is_light() && v == logicflow_core::LogicValue::One {
            Color32::WHITE
        } else {
            Color32::BLACK
        }
    }
}

/// Barva vodiče podle logické hodnoty (pro právě platný motiv).
///
/// [en] Wire colour according to the logic value (for the theme currently in effect).
pub fn signal_color(v: LogicValue) -> Color32 {
    let s = &palette().signals;
    match v {
        LogicValue::Zero => s[0],
        LogicValue::One => s[1],
        LogicValue::X => s[2],
        LogicValue::Z => s[3],
    }
}

/// Vzhled egui pro jeden motiv.
///
/// [en] The egui look for one theme.
fn visuals(p: &Palette, light: bool) -> Visuals {
    let mut visuals = if light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    let r = CornerRadius::same(4);

    visuals.panel_fill = p.panel;
    visuals.window_fill = p.header;
    visuals.extreme_bg_color = p.extreme;
    visuals.faint_bg_color = p.faint;
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.menu_corner_radius = CornerRadius::same(4);
    visuals.window_stroke = Stroke::new(1.0, p.window_border);
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0, if light { Color32::WHITE } else { p.text });
    visuals.hyperlink_color = p.link;
    visuals.override_text_color = Some(p.text);

    let w = &mut visuals.widgets;
    w.noninteractive.bg_fill = p.panel;
    w.noninteractive.weak_bg_fill = p.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.separator);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    for (state, fill) in [
        (&mut w.inactive, p.widget),
        (&mut w.hovered, p.widget_hover),
        (&mut w.active, p.accent),
        (&mut w.open, p.widget_hover),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.corner_radius = r;
        state.fg_stroke = Stroke::new(1.0, p.text);
        state.bg_stroke = Stroke::new(1.0, p.border);
    }
    // Neaktivní tlačítka v liště jsou o stupeň tmavší (světlejší), jako v Blenderu.
    // [en] Inactive buttons in the bar are a step darker (lighter), as in Blender.
    w.inactive.weak_bg_fill = if light { p.faint } else { p.border };
    w.active.fg_stroke = Stroke::new(1.0, if light { Color32::WHITE } else { p.text });
    visuals
}

/// Nastaví vzhled celé aplikace pro oba motivy (který platí, určí [`sync`]).
///
/// [en] Sets the look of the whole application for both themes ([`sync`] decides which applies).
pub fn apply(ctx: &egui::Context) {
    ctx.set_visuals_of(egui::Theme::Dark, visuals(&DARK, false));
    ctx.set_visuals_of(egui::Theme::Light, visuals(&LIGHT_PALETTE, true));
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(6.0, 4.0);
        style.spacing.button_padding = egui::vec2(8.0, 3.0);
        style.spacing.interact_size.y = 22.0;
    });
    ctx.set_fonts(fonts());
}

/// Písma: výchozí písma egui a navíc Hack jako záložní písmo běžného textu.
/// Ubuntu nemá šipky ani znaky jako ⊕ (popisy prvků knihoven je používají),
/// Hack je má – chybějící znak se pak vezme z něj místo prázdného obdélníku.
///
/// [en] Fonts: the egui default fonts plus Hack as a fallback font for normal text.
/// Ubuntu lacks arrows and characters like ⊕ (library element descriptions use
/// them), Hack has them – a missing character is then taken from it instead of an
/// empty rectangle.
pub fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional)
        && !list.iter().any(|f| f == "Hack")
    {
        list.push("Hack".to_owned());
    }
    fonts
}

#[cfg(test)]
mod tests {
    #[test]
    fn hack_is_fallback_for_text() {
        let fonts = super::fonts();
        let list = &fonts.families[&egui::FontFamily::Proportional];
        // Hack je za hlavním písmem (záložní), ne místo něj.
        // [en] Hack comes after the main font (as a fallback), not instead of it.
        assert_eq!(list.last().map(String::as_str), Some("Hack"));
        assert!(list.len() > 1);
        assert!(fonts.font_data.contains_key("Hack"));
    }
}
