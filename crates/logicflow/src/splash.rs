//! Úvodní obrazovka: logo, verze, autor a web na chvíli uprostřed hlavního okna.
//!
//! Kreslí se uvnitř hlavního okna (ne jako samostatné okno – to je na Linuxu
//! nespolehlivé a na webu nejde). Zmizí sama nejvýš za [`DURATION`] sekund,
//! kliknutí nebo klávesa ji zavře hned. Při otevření souboru (dvojklikem nebo
//! z příkazové řádky) se neukazuje.
//!
//! [en] Splash screen: logo, version, author and website briefly in the middle of the main window.
//!
//! It is drawn inside the main window (not as a separate window – that is unreliable
//! on Linux and impossible on the web). It disappears by itself within at most
//! [`DURATION`] seconds; a click or key closes it at once. It is not shown when a
//! file is being opened (by double-click or from the command line).

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, pos2, vec2};
use web_time::Instant;

use crate::i18n::{Lang, T, tr};
use logicflow_vzhled::colors;

/// Nejdelší doba zobrazení v sekundách.
///
/// [en] Longest display time in seconds.
pub const DURATION: f32 = 1.5;

/// Doba závěrečného zmizení v sekundách.
///
/// [en] Duration of the final fade-out in seconds.
const FADE: f32 = 0.4;

/// Velikost karty úvodní obrazovky.
///
/// [en] Size of the splash screen card.
const CARD: egui::Vec2 = egui::vec2(440.0, 226.0);

/// Stav úvodní obrazovky.
///
/// [en] State of the splash screen.
pub struct Splash {
    /// Kdy se poprvé vykreslila (`None` = ještě ne).
    ///
    /// [en] When it was first drawn (`None` = not yet).
    started: Option<Instant>,
    /// Je ještě otevřená?
    ///
    /// [en] Is it still open?
    open: bool,
}

impl Splash {
    /// Úvodní obrazovka, která se ukáže (`show = true`), nebo rovnou zavřená.
    ///
    /// [en] A splash screen that will be shown (`show = true`), or one closed right away.
    pub fn new(show: bool) -> Self {
        Self {
            started: None,
            open: show,
        }
    }

    /// Je úvodní obrazovka ještě vidět?
    ///
    /// [en] Is the splash screen still visible?
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Průhlednost podle uplynulého času: plná, na konci zmizení, po [`DURATION`] nic.
    ///
    /// [en] Opacity according to the elapsed time: full, fading at the end, nothing after [`DURATION`].
    fn opacity(elapsed: f32) -> f32 {
        ((DURATION - elapsed) / FADE).clamp(0.0, 1.0)
    }

    /// Vykreslí úvodní obrazovku nad vším ostatním a zavře ji po čase, kliknutí
    /// nebo stisku klávesy.
    ///
    /// [en] Draws the splash screen above everything else and closes it after the
    /// time, a click or a key press.
    pub fn show(&mut self, ctx: &egui::Context, lang: Lang) {
        if !self.open {
            return;
        }
        let started = *self.started.get_or_insert_with(Instant::now);
        let alpha = Self::opacity(started.elapsed().as_secs_f32());
        let key = ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
        });
        if alpha <= 0.0 || key {
            self.open = false;
            return;
        }
        let screen = ctx.content_rect();
        let clicked = egui::Area::new(egui::Id::unique("logicflow-splash"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                // Plocha přes celé okno zachytí kliknutí, aby nepropadlo do schématu.
                // [en] An area over the whole window catches the click so it does not fall through to the schematic.
                let r = ui.allocate_rect(screen, Sense::click());
                let card = Rect::from_center_size(screen.center(), CARD);
                draw_card(ui.painter(), card, lang, alpha);
                r.clicked()
            })
            .inner;
        if clicked {
            self.open = false;
        }
        ctx.request_repaint();
    }
}

/// Karta úvodní obrazovky: logo, název, popis, verze, autor a web.
///
/// [en] The splash screen card: logo, name, description, version, author and website.
fn draw_card(painter: &egui::Painter, card: Rect, lang: Lang, alpha: f32) {
    let a = |c: Color32| c.gamma_multiply(alpha);
    painter.add(egui::epaint::RectShape::filled(
        card.translate(vec2(0.0, 6.0)).expand(4.0),
        CornerRadius::same(14),
        a(Color32::from_black_alpha(70)),
    ));
    painter.rect(
        card,
        CornerRadius::same(12),
        a(colors::header()),
        Stroke::new(1.0, a(colors::gap())),
        egui::StrokeKind::Inside,
    );
    // Logo: ikona a nápis „Logic“ + „Flow“ vedle sebe, celé na střed.
    // [en] Logo: the icon and the “Logic” + “Flow” text side by side, centred as a whole.
    let font = FontId::proportional(40.0);
    let logic = painter.layout_no_wrap("Logic".to_owned(), font.clone(), a(colors::text()));
    let flow = painter.layout_no_wrap("Flow".to_owned(), font, a(colors::brand()));
    let icon = 64.0;
    let gap = 14.0;
    let width = icon + gap + logic.size().x + flow.size().x;
    let left = card.center().x - width / 2.0;
    let top = card.top() + 34.0;
    draw_icon(
        painter,
        Rect::from_min_size(pos2(left, top), vec2(icon, icon)),
        alpha,
    );
    let text_y = top + (icon - logic.size().y) / 2.0;
    let x = left + icon + gap;
    let logic_w = logic.size().x;
    painter.galley(pos2(x, text_y), logic, Color32::PLACEHOLDER);
    painter.galley(pos2(x + logic_w, text_y), flow, Color32::PLACEHOLDER);

    let line = |y: f32, text: String, size: f32, colour: Color32| {
        painter.text(
            pos2(card.center().x, y),
            Align2::CENTER_TOP,
            text,
            FontId::proportional(size),
            a(colour),
        );
    };
    let y = top + icon + 18.0;
    line(y, tr(lang, T::AboutText).to_owned(), 15.0, colors::text());
    line(
        y + 26.0,
        format!("{} {}", tr(lang, T::Version), env!("CARGO_PKG_VERSION")),
        13.0,
        colors::text_weak(),
    );
    line(
        y + 58.0,
        "Mgr. Stanislav Jan Fidrmuc · www.logicflow-sim.cz".to_owned(),
        12.0,
        colors::text_weak(),
    );
}

/// Ikona programu jako vektor: zelený obdélníkový průběh na tmavém zaobleném čtverci
/// (stejná jako ikona okna).
///
/// [en] The program icon as a vector: a green square wave on a dark rounded square
/// (the same as the window icon).
pub fn draw_icon(painter: &egui::Painter, rect: Rect, alpha: f32) {
    let s = rect.width() / 64.0;
    let p = |x: f32, y: f32| -> Pos2 { rect.min + vec2(x, y) * s };
    // Tenký světlejší okraj, aby byl čtverec vidět i na tmavém pozadí.
    // [en] A thin lighter border so the square is visible on a dark background too.
    painter.rect(
        rect,
        CornerRadius::same((10.0 * s).round() as u8),
        Color32::from_rgb(0x30, 0x30, 0x30).gamma_multiply(alpha),
        Stroke::new(
            1.0,
            Color32::from_rgb(0x58, 0x58, 0x58).gamma_multiply(alpha),
        ),
        egui::StrokeKind::Inside,
    );
    let green = Color32::from_rgb(0x7e, 0xe0, 0x7e).gamma_multiply(alpha);
    // Průběh jako v ikoně okna: nízko (y = 40) a vysoko (y = 22), hrany po 16 bodech.
    // [en] The waveform as in the window icon: low (y = 40) and high (y = 22), edges every 16 points.
    let points = vec![
        p(6.0, 40.0),
        p(16.0, 40.0),
        p(16.0, 22.0),
        p(32.0, 22.0),
        p(32.0, 40.0),
        p(48.0, 40.0),
        p(48.0, 22.0),
        p(58.0, 22.0),
    ];
    painter.add(egui::Shape::line(points, Stroke::new(5.0 * s, green)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fades_out_at_the_end() {
        assert_eq!(Splash::opacity(0.0), 1.0);
        assert!(Splash::opacity(DURATION - FADE - 0.01) > 0.999);
        assert!((Splash::opacity(DURATION - FADE / 2.0) - 0.5).abs() < 1e-3);
        assert_eq!(Splash::opacity(DURATION), 0.0);
        assert_eq!(Splash::opacity(10.0), 0.0);
    }

    #[test]
    fn closed_splash_stays_closed() {
        let mut s = Splash::new(false);
        assert!(!s.is_open());
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |ui| s.show(ui.ctx(), Lang::Cs))
            .textures_delta
            .clear();
        assert!(!s.is_open());
    }

    #[test]
    fn key_press_closes_the_splash() {
        let mut s = Splash::new(true);
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |ui| s.show(ui.ctx(), Lang::Cs))
            .textures_delta
            .clear();
        assert!(s.is_open(), "první snímek ji ukáže");
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Space,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        ctx.run_ui(input, |ui| s.show(ui.ctx(), Lang::En))
            .textures_delta
            .clear();
        assert!(!s.is_open());
    }
}
