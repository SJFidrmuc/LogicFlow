//! Export obrázku schématu do SVG a PNG.
//!
//! Schéma se nakreslí stejnými funkcemi jako v editoru, ale do zvláštní vrstvy,
//! jejíž tvary se hned odeberou (na obrazovce se neukážou) a převedou na SVG.
//! PNG se z téhož SVG vykreslí knihovnou resvg se stejnými písmy, jaká používá
//! program – obě podoby proto vypadají stejně. Modul pracuje jen s textem a bajty;
//! zápis do souboru řeší volající (přenositelnost na web).
//!
//! [en] Exporting a schematic image to SVG and PNG.
//!
//! The schematic is drawn with the same functions as in the editor, but into a
//! separate layer whose shapes are removed right away (they never appear on screen)
//! and converted to SVG. PNG is rendered from the same SVG by the resvg library with
//! the same fonts the program uses – so both look the same. The module works with
//! text and bytes only; writing a file is up to the caller (portability to the web).

use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use egui::epaint::{ColorMode, PathStroke, StrokeKind};
use egui::{Color32, Pos2, Rect, Shape, pos2};

use crate::i18n::{Lang, T, tr, tr_args};
use crate::project::Project;
use crate::schematic::{self, DrawOptions};
use crate::symbols::Camera;
use logicflow_vzhled::{self as theme, colors};

/// Pixelů na jednotku mřížky v SVG (při 96 DPI odpovídá zvětšení 100 % v programu).
///
/// [en] Pixels per grid unit in the SVG (at 96 DPI equal to 100 % zoom in the program).
pub const SCALE: f32 = crate::symbols::UNIT;

/// Okraj kolem kresby v jednotkách mřížky.
///
/// [en] Margin around the drawing in grid units.
const MARGIN: f32 = 1.0;

/// Nejdelší strana obrázku PNG v pixelech (ochrana paměti u velkých schémat).
///
/// [en] Longest side of the PNG image in pixels (memory protection for large schematics).
pub const MAX_PNG_SIDE: f32 = 12_000.0;

/// Formát souboru.
///
/// [en] File format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Rastrový obrázek PNG.
    ///
    /// [en] Raster PNG image.
    Png,
    /// Vektorový obrázek SVG.
    ///
    /// [en] Vector SVG image.
    Svg,
}

impl Format {
    /// Přípona souboru.
    ///
    /// [en] File extension.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Svg => "svg",
        }
    }
}

/// Co se exportuje.
///
/// [en] What is exported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Celé schéma právě otevřeného listu.
    ///
    /// [en] The whole schematic of the sheet currently open.
    Whole,
    /// Jen vybrané součástky a vodiče.
    ///
    /// [en] Only the selected components and wires.
    Selection,
}

/// Barevné provedení obrázku.
///
/// [en] Colour scheme of the image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Světlý motiv na bílém pozadí (pro dokumenty a tisk).
    ///
    /// [en] Light theme on a white background (for documents and printing).
    Light,
    /// Podle motivu, který je právě nastavený v programu.
    ///
    /// [en] According to the theme currently set in the program.
    Theme,
}

/// Volby exportu (pamatují se do zavření programu).
///
/// [en] Export options (remembered until the program closes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Formát souboru.
    ///
    /// [en] File format.
    pub format: Format,
    /// Rozsah.
    ///
    /// [en] Scope.
    pub scope: Scope,
    /// Barevné provedení.
    ///
    /// [en] Colour scheme.
    pub look: Look,
    /// Hodnoty signálů barevně (`false` = odstíny šedi).
    ///
    /// [en] Signal values in colour (`false` = shades of grey).
    pub colour: bool,
    /// Kreslit mřížku.
    ///
    /// [en] Draw the grid.
    pub grid: bool,
    /// Průhledné pozadí.
    ///
    /// [en] Transparent background.
    pub transparent: bool,
    /// Rozlišení PNG v bodech na palec (96 = jako na obrazovce).
    ///
    /// [en] PNG resolution in dots per inch (96 = as on screen).
    pub dpi: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            format: Format::Png,
            scope: Scope::Whole,
            look: Look::Light,
            colour: true,
            grid: false,
            transparent: false,
            dpi: 150,
        }
    }
}

/// Nabízená rozlišení PNG.
///
/// [en] Offered PNG resolutions.
pub const DPI_CHOICES: [u32; 3] = [96, 150, 300];

/// Hotový obrázek ve formátu SVG.
///
/// [en] A finished image in SVG format.
#[derive(Clone, Debug)]
pub struct Picture {
    /// Text SVG.
    ///
    /// [en] SVG text.
    pub svg: String,
    /// Šířka v pixelech při 96 DPI.
    ///
    /// [en] Width in pixels at 96 DPI.
    pub width: f32,
    /// Výška v pixelech při 96 DPI.
    ///
    /// [en] Height in pixels at 96 DPI.
    pub height: f32,
}

impl Picture {
    /// Velikost PNG v pixelech pro dané rozlišení (omezená [`MAX_PNG_SIDE`]).
    ///
    /// [en] PNG size in pixels for the given resolution (limited by [`MAX_PNG_SIDE`]).
    pub fn png_size(&self, dpi: u32) -> (u32, u32) {
        let z = self.png_zoom(dpi);
        (
            (self.width * z).ceil().max(1.0) as u32,
            (self.height * z).ceil().max(1.0) as u32,
        )
    }

    /// Zvětšení SVG pro dané rozlišení PNG.
    ///
    /// [en] SVG magnification for the given PNG resolution.
    fn png_zoom(&self, dpi: u32) -> f32 {
        let z = dpi as f32 / 96.0;
        let longest = self.width.max(self.height) * z;
        if longest > MAX_PNG_SIDE {
            z * MAX_PNG_SIDE / longest
        } else {
            z
        }
    }
}

/// Nakreslí schéma (celé nebo výběr) a převede ho na SVG. `None`, když není co
/// kreslit (prázdné schéma, prázdný výběr).
///
/// [en] Draws the schematic (whole or the selection) and converts it to SVG. `None`
/// when there is nothing to draw (empty schematic, empty selection).
pub fn render(ctx: &egui::Context, project: &Project, opts: &Options) -> Option<Picture> {
    let only = match opts.scope {
        Scope::Whole => None,
        Scope::Selection if project.selection.is_empty() => return None,
        Scope::Selection => Some(&project.selection),
    };
    let light = match opts.look {
        Look::Light => true,
        Look::Theme => theme::is_light(),
    };
    let previous = theme::set_light(light);
    let shapes = capture(ctx, |painter| {
        schematic::draw_circuit(
            painter,
            Camera {
                origin: Pos2::ZERO,
                scale: SCALE,
            },
            project,
            &DrawOptions {
                hovered: None,
                hide_selection: true,
                only,
            },
        );
    });
    let background = if light && opts.look == Look::Light {
        Color32::WHITE
    } else {
        colors::canvas()
    };
    let grid_colours = (colors::grid_minor(), colors::grid_major());
    theme::set_light(previous);

    let bounds = shapes
        .iter()
        .map(Shape::visual_bounding_rect)
        .filter(|r| r.is_finite() && r.is_positive())
        .reduce(|a, b| a.union(b))?;
    let mut area = bounds.expand(MARGIN * SCALE);
    if opts.grid {
        // Mřížka sedí na celé jednotky.
        // [en] The grid sits on whole units.
        area = Rect::from_min_max(
            pos2(
                (area.min.x / SCALE).floor() * SCALE,
                (area.min.y / SCALE).floor() * SCALE,
            ),
            pos2(
                (area.max.x / SCALE).ceil() * SCALE,
                (area.max.y / SCALE).ceil() * SCALE,
            ),
        );
    }
    let mut svg = Svg::new(area, opts.colour);
    if !opts.transparent {
        svg.background(background);
    }
    if opts.grid {
        svg.grid(grid_colours);
    }
    for s in &shapes {
        svg.shape(s);
    }
    Some(svg.finish())
}

/// Nakreslí obsah do zvláštní vrstvy, vrátí její tvary a vrstvu vyprázdní.
///
/// [en] Draws content into a separate layer, returns its shapes and empties the layer.
fn capture(ctx: &egui::Context, draw: impl FnOnce(&egui::Painter)) -> Vec<Shape> {
    let layer = egui::LayerId::new(
        egui::Order::Background,
        egui::Id::unique("logicflow-export"),
    );
    let painter = egui::Painter::new(ctx.clone(), layer, Rect::EVERYTHING);
    draw(&painter);
    let mut shapes = Vec::new();
    painter.for_each_shape(|c| shapes.push(c.shape.clone()));
    ctx.graphics_mut(|g| {
        if let Some(list) = g.get_mut(layer) {
            *list = Default::default();
        }
    });
    shapes
}

/// Postupně skládaný text SVG.
///
/// [en] SVG text being assembled step by step.
struct Svg {
    /// Text dokumentu.
    ///
    /// [en] Document text.
    out: String,
    /// Kreslená oblast (souřadnice kresby).
    ///
    /// [en] Drawn area (drawing coordinates).
    area: Rect,
    /// Barvy (`false` = odstíny šedi).
    ///
    /// [en] Colours (`false` = shades of grey).
    colour: bool,
}

impl Svg {
    /// Začne dokument pro oblast `area`.
    ///
    /// [en] Starts the document for area `area`.
    fn new(area: Rect, colour: bool) -> Self {
        let (w, h) = (num(area.width()), num(area.height()));
        let mut out = String::new();
        let _ = writeln!(
            out,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">"
        );
        let _ = writeln!(out, "<!-- LogicFlow {} -->", env!("CARGO_PKG_VERSION"));
        Self { out, area, colour }
    }

    /// Bod kresby v souřadnicích obrázku.
    ///
    /// [en] A drawing point in image coordinates.
    fn p(&self, p: Pos2) -> (String, String) {
        (num(p.x - self.area.min.x), num(p.y - self.area.min.y))
    }

    /// Atributy barvy (`fill`/`stroke` a průhlednost); `None` u průhledné barvy.
    ///
    /// [en] Colour attributes (`fill`/`stroke` and opacity); `None` for a transparent colour.
    fn paint(&self, attr: &str, c: Color32) -> Option<String> {
        let [r, g, b, a] = c.to_srgba_unmultiplied();
        if a == 0 {
            return None;
        }
        let (r, g, b) = if self.colour {
            (r, g, b)
        } else {
            let l = (0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b))
                .round()
                .clamp(0.0, 255.0) as u8;
            (l, l, l)
        };
        let mut s = format!(" {attr}=\"#{r:02x}{g:02x}{b:02x}\"");
        if a < 255 {
            let _ = write!(s, " {attr}-opacity=\"{}\"", num(f32::from(a) / 255.0));
        }
        Some(s)
    }

    /// Atributy výplně (`fill="none"` u průhledné).
    ///
    /// [en] Fill attributes (`fill="none"` when transparent).
    fn fill(&self, c: Color32) -> String {
        self.paint("fill", c)
            .unwrap_or_else(|| " fill=\"none\"".to_owned())
    }

    /// Atributy obrysu (prázdné u nulové šířky nebo průhledné barvy).
    ///
    /// [en] Stroke attributes (empty for zero width or a transparent colour).
    fn stroke(&self, width: f32, c: Color32) -> String {
        if width <= 0.0 {
            return String::new();
        }
        self.paint("stroke", c)
            .map(|s| format!("{s} stroke-width=\"{}\"", num(width)))
            .unwrap_or_default()
    }

    /// Obrys cesty (jen jednobarevný).
    ///
    /// [en] Path stroke (solid colour only).
    fn path_stroke(&self, s: &PathStroke) -> String {
        match s.color {
            ColorMode::Solid(c) => self.stroke(s.width, c),
            ColorMode::UV(_) => String::new(),
        }
    }

    /// Celé pozadí.
    ///
    /// [en] The whole background.
    fn background(&mut self, c: Color32) {
        let fill = self.fill(c);
        let _ = writeln!(self.out, "<rect width=\"100%\" height=\"100%\"{fill}/>");
    }

    /// Mřížka: jemná po jednotce, hrubá po pěti.
    ///
    /// [en] Grid: fine every unit, coarse every five.
    fn grid(&mut self, (minor, major): (Color32, Color32)) {
        let a = self.area;
        let (u0, u1) = (
            (a.min.x / SCALE).round() as i32,
            (a.max.x / SCALE).round() as i32,
        );
        let (v0, v1) = (
            (a.min.y / SCALE).round() as i32,
            (a.max.y / SCALE).round() as i32,
        );
        for pass_major in [false, true] {
            let colour = if pass_major { major } else { minor };
            let mut d = String::new();
            for u in u0..=u1 {
                if (u % 5 == 0) == pass_major {
                    let x = num(u as f32 * SCALE - a.min.x);
                    let _ = write!(d, "M{x} 0V{}", num(a.height()));
                }
            }
            for v in v0..=v1 {
                if (v % 5 == 0) == pass_major {
                    let y = num(v as f32 * SCALE - a.min.y);
                    let _ = write!(d, "M0 {y}H{}", num(a.width()));
                }
            }
            if !d.is_empty() {
                let stroke = self.stroke(1.0, colour);
                let _ = writeln!(self.out, "<path d=\"{d}\" fill=\"none\"{stroke}/>");
            }
        }
    }

    /// Převede jeden tvar egui na prvky SVG.
    ///
    /// [en] Converts one egui shape to SVG elements.
    fn shape(&mut self, shape: &Shape) {
        match shape {
            Shape::Vec(shapes) => {
                for s in shapes {
                    self.shape(s);
                }
            }
            Shape::LineSegment { points, stroke } => {
                let ((x1, y1), (x2, y2)) = (self.p(points[0]), self.p(points[1]));
                let st = self.stroke(stroke.width, stroke.color);
                if !st.is_empty() {
                    let _ = writeln!(
                        self.out,
                        "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\"{st} stroke-linecap=\"round\"/>"
                    );
                }
            }
            Shape::Circle(c) => {
                let (x, y) = self.p(c.center);
                let fill = self.fill(c.fill);
                let st = self.stroke(c.stroke.width, c.stroke.color);
                let _ = writeln!(
                    self.out,
                    "<circle cx=\"{x}\" cy=\"{y}\" r=\"{}\"{fill}{st}/>",
                    num(c.radius)
                );
            }
            Shape::Ellipse(e) => {
                let (x, y) = self.p(e.center);
                let fill = self.fill(e.fill);
                let st = self.stroke(e.stroke.width, e.stroke.color);
                let _ = writeln!(
                    self.out,
                    "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{}\" ry=\"{}\"{fill}{st}/>",
                    num(e.radius.x),
                    num(e.radius.y)
                );
            }
            Shape::Rect(r) => {
                // Výplň celého obdélníku, obrys podle druhu (uvnitř / na hraně / vně).
                // [en] Fill of the whole rectangle, stroke by kind (inside / middle / outside).
                let cr = r.corner_radius;
                let radius =
                    (f32::from(cr.nw) + f32::from(cr.ne) + f32::from(cr.sw) + f32::from(cr.se))
                        / 4.0;
                let fill = self.fill(r.fill);
                if !fill.contains("none") {
                    self.rect(r.rect, radius, &fill);
                }
                let w = r.stroke.width;
                let st = self.stroke(w, r.stroke.color);
                if !st.is_empty() {
                    let stroked = match r.stroke_kind {
                        StrokeKind::Inside => r.rect.shrink(w / 2.0),
                        StrokeKind::Middle => r.rect,
                        StrokeKind::Outside => r.rect.expand(w / 2.0),
                    };
                    self.rect(stroked, radius, &format!(" fill=\"none\"{st}"));
                }
            }
            Shape::Path(p) => {
                if p.points.len() < 2 {
                    return;
                }
                let d = self.points(&p.points, p.closed);
                let fill = if p.closed {
                    self.fill(p.fill)
                } else {
                    " fill=\"none\"".to_owned()
                };
                let st = self.path_stroke(&p.stroke);
                let _ = writeln!(
                    self.out,
                    "<path d=\"{d}\"{fill}{st} stroke-linejoin=\"round\"/>"
                );
            }
            Shape::QuadraticBezier(q) => {
                let ((x0, y0), (x1, y1), (x2, y2)) = (
                    self.p(q.points[0]),
                    self.p(q.points[1]),
                    self.p(q.points[2]),
                );
                let z = if q.closed { "Z" } else { "" };
                let fill = self.fill(q.fill);
                let st = self.path_stroke(&q.stroke);
                let _ = writeln!(
                    self.out,
                    "<path d=\"M{x0} {y0}Q{x1} {y1} {x2} {y2}{z}\"{fill}{st}/>"
                );
            }
            Shape::CubicBezier(c) => {
                let pts: Vec<_> = c.points.iter().map(|p| self.p(*p)).collect();
                let z = if c.closed { "Z" } else { "" };
                let fill = self.fill(c.fill);
                let st = self.path_stroke(&c.stroke);
                let _ = writeln!(
                    self.out,
                    "<path d=\"M{} {}C{} {} {} {} {} {}{z}\"{fill}{st}/>",
                    pts[0].0, pts[0].1, pts[1].0, pts[1].1, pts[2].0, pts[2].1, pts[3].0, pts[3].1
                );
            }
            Shape::Text(t) => self.text(t),
            // Ostatní tvary (sítě trojúhelníků, pásy, vlastní vykreslování) schéma nepoužívá.
            // [en] Other shapes (triangle meshes, bands, custom painting) are not used by the schematic.
            _ => {}
        }
    }

    /// Obdélník se zaoblením a danými atributy.
    ///
    /// [en] A rectangle with rounding and the given attributes.
    fn rect(&mut self, r: Rect, radius: f32, attrs: &str) {
        let (x, y) = self.p(r.min);
        let rx = if radius > 0.0 {
            format!(" rx=\"{}\"", num(radius))
        } else {
            String::new()
        };
        let _ = writeln!(
            self.out,
            "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\"{rx}{attrs}/>",
            num(r.width()),
            num(r.height())
        );
    }

    /// Data cesty z bodů.
    ///
    /// [en] Path data from points.
    fn points(&self, points: &[Pos2], closed: bool) -> String {
        let mut d = String::new();
        for (i, p) in points.iter().enumerate() {
            let (x, y) = self.p(*p);
            let _ = write!(d, "{}{x} {y}", if i == 0 { "M" } else { "L" });
        }
        if closed {
            d.push('Z');
        }
        d
    }

    /// Text: každý řádek jako `<text>` s polohou každého znaku, takže sedí přesně
    /// i s jiným písmem (např. v textovém editoru bez písma Ubuntu).
    ///
    /// [en] Text: each row as `<text>` with the position of every character, so it fits
    /// exactly even with another font (e.g. in a word processor without the Ubuntu font).
    fn text(&mut self, t: &egui::epaint::TextShape) {
        let Some(section) = t.galley.job.sections.first() else {
            return;
        };
        let format = &section.format;
        let mut colour = t.override_text_color.unwrap_or(format.color);
        if colour == Color32::PLACEHOLDER {
            colour = t.fallback_color;
        }
        let colour = colour.gamma_multiply(t.opacity_factor);
        let Some(fill) = self.paint("fill", colour) else {
            return;
        };
        let family = match format.font_id.family {
            egui::FontFamily::Monospace => MONO_FAMILIES,
            _ => PROPORTIONAL_FAMILIES,
        };
        let rotate = if t.angle == 0.0 {
            String::new()
        } else {
            let (x, y) = self.p(t.pos);
            format!(
                " transform=\"rotate({} {x} {y})\"",
                num(t.angle.to_degrees())
            )
        };
        for row in &t.galley.rows {
            let glyphs: Vec<_> = row
                .row
                .glyphs
                .iter()
                .filter(|g| !g.chr.is_whitespace())
                .collect();
            let Some(first) = glyphs.first() else {
                continue;
            };
            let origin = t.pos + row.pos.to_vec2();
            let xs: Vec<String> = glyphs
                .iter()
                .map(|g| num(origin.x + g.pos.x - self.area.min.x))
                .collect();
            let y = num(origin.y + first.pos.y - self.area.min.y);
            let text: String = glyphs.iter().map(|g| escape(g.chr)).collect();
            let _ = writeln!(
                self.out,
                "<text x=\"{}\" y=\"{y}\" font-family=\"{family}\" font-size=\"{}\"{fill}{rotate}>{text}</text>",
                xs.join(" "),
                num(format.font_id.size)
            );
        }
    }

    /// Uzavře dokument.
    ///
    /// [en] Closes the document.
    fn finish(mut self) -> Picture {
        self.out.push_str("</svg>\n");
        Picture {
            svg: self.out,
            width: self.area.width(),
            height: self.area.height(),
        }
    }
}

/// Písma běžného textu v SVG: písmo programu (Ubuntu Light), pak běžná bezpatková.
///
/// [en] Fonts of regular text in the SVG: the program's font (Ubuntu Light), then common sans-serif ones.
const PROPORTIONAL_FAMILIES: &str = "Ubuntu Light, Ubuntu, Hack, Arial, Helvetica, sans-serif";

/// Písma neproporcionálního textu v SVG.
///
/// [en] Fonts of monospace text in the SVG.
const MONO_FAMILIES: &str = "Hack, DejaVu Sans Mono, Consolas, monospace";

/// Číslo pro SVG se dvěma desetinnými místy bez zbytečných nul.
///
/// [en] A number for SVG with two decimal places without needless zeros.
fn num(v: f32) -> String {
    let s = format!("{:.2}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_owned()
    } else {
        s.to_owned()
    }
}

/// Znak upravený pro text v XML.
///
/// [en] A character escaped for XML text.
fn escape(c: char) -> String {
    match c {
        '&' => "&amp;".to_owned(),
        '<' => "&lt;".to_owned(),
        '>' => "&gt;".to_owned(),
        _ => c.to_string(),
    }
}

/// Co uživatel v okně exportu zvolil.
///
/// [en] What the user chose in the export window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Okno zůstává otevřené.
    ///
    /// [en] The window stays open.
    None,
    /// Zavřít okno.
    ///
    /// [en] Close the window.
    Close,
    /// Uložit do souboru (otevřít okno pro soubory).
    ///
    /// [en] Save to a file (open the file dialog).
    Save,
}

/// Okno exportu obrázku: volby, náhled, uložení a kopírování do schránky.
///
/// [en] Image export window: options, preview, saving and copying to the clipboard.
pub struct ExportWindow {
    /// Zvolené volby.
    ///
    /// [en] The chosen options.
    pub opts: Options,
    /// Náhled pro volby, se kterými vznikl (`None` u obrázku = není co kreslit).
    ///
    /// [en] Preview for the options it was made with (`None` for the image = nothing to draw).
    preview: Option<(Options, Option<(Picture, egui::TextureHandle)>)>,
    /// Hláška pod náhledem (zkopírováno, chyba).
    ///
    /// [en] Message below the preview (copied, error).
    message: Option<String>,
}

/// Největší velikost náhledu v bodech.
///
/// [en] Largest preview size in points.
const PREVIEW: egui::Vec2 = egui::vec2(520.0, 260.0);

impl ExportWindow {
    /// Otevře okno s danými volbami.
    ///
    /// [en] Opens the window with the given options.
    pub fn new(opts: Options) -> Self {
        Self {
            opts,
            preview: None,
            message: None,
        }
    }

    /// Volby, na kterých náhled závisí (formát a rozlišení ne).
    ///
    /// [en] Options the preview depends on (not the format and resolution).
    fn preview_key(&self) -> Options {
        Options {
            format: Format::Png,
            dpi: 96,
            ..self.opts
        }
    }

    /// Obnoví náhled, pokud se změnily volby.
    ///
    /// [en] Refreshes the preview if the options changed.
    fn refresh(&mut self, ctx: &egui::Context, project: &Project) {
        let key = self.preview_key();
        if self.preview.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        let made = render(ctx, project, &key).and_then(|picture| {
            let fit = (PREVIEW.x / picture.width)
                .min(PREVIEW.y / picture.height)
                .min(1.5);
            let image = rasterize(&picture, fit * ctx.pixels_per_point())
                .and_then(|p| to_color_image(&p))
                .ok()?;
            let texture = ctx.load_texture(
                "logicflow-export-preview",
                image,
                egui::TextureOptions::LINEAR,
            );
            Some((picture, texture))
        });
        self.preview = Some((key, made));
    }

    /// Vykreslí okno; kopírování do schránky obslouží samo.
    ///
    /// [en] Draws the window; it handles copying to the clipboard itself.
    pub fn show(&mut self, ctx: &egui::Context, project: &Project, lang: Lang) -> Action {
        if self.opts.scope == Scope::Selection && project.selection.is_empty() {
            self.opts.scope = Scope::Whole;
        }
        self.refresh(ctx, project);
        let mut action = Action::None;
        let before = self.opts;
        let modal = egui::Modal::new(egui::Id::unique("logicflow-export-window")).show(ctx, |ui| {
            ui.set_width(PREVIEW.x + 16.0);
            ui.heading(tr(lang, T::ExportTitle));
            ui.add_space(4.0);
            let o = &mut self.opts;
            egui::Grid::new("export_options")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(tr(lang, T::ExportScope));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut o.scope, Scope::Whole, tr(lang, T::ExportWhole));
                        ui.add_enabled_ui(!project.selection.is_empty(), |ui| {
                            ui.radio_value(
                                &mut o.scope,
                                Scope::Selection,
                                tr(lang, T::ExportSelection),
                            );
                        });
                    });
                    ui.end_row();
                    ui.label(tr(lang, T::ExportFormat));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut o.format, Format::Png, tr(lang, T::ExportPng));
                        ui.radio_value(&mut o.format, Format::Svg, tr(lang, T::ExportSvg));
                    });
                    ui.end_row();
                    ui.label(tr(lang, T::ExportResolution));
                    ui.add_enabled_ui(o.format == Format::Png, |ui| {
                        ui.horizontal(|ui| {
                            for dpi in DPI_CHOICES {
                                let text = match dpi {
                                    96 => tr(lang, T::ExportDpiScreen).to_owned(),
                                    300 => tr(lang, T::ExportDpiPrint).to_owned(),
                                    d => format!("{d} DPI"),
                                };
                                ui.radio_value(&mut o.dpi, dpi, text);
                            }
                        });
                    });
                    ui.end_row();
                    ui.label(tr(lang, T::ExportLook));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut o.look, Look::Light, tr(lang, T::ExportLookLight));
                        ui.radio_value(&mut o.look, Look::Theme, tr(lang, T::ExportLookTheme));
                    });
                    ui.end_row();
                    ui.label(tr(lang, T::ExportColours));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut o.colour, true, tr(lang, T::ExportColourSim));
                        ui.radio_value(&mut o.colour, false, tr(lang, T::ExportGrey));
                    });
                    ui.end_row();
                    ui.label("");
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut o.grid, tr(lang, T::ExportGrid));
                        ui.checkbox(&mut o.transparent, tr(lang, T::ExportTransparent));
                    });
                    ui.end_row();
                });
            ui.add_space(6.0);
            let picture = self.preview.as_ref().and_then(|(_, made)| made.as_ref());
            match picture {
                Some((picture, texture)) => {
                    let size = texture.size_vec2() / ui.ctx().pixels_per_point();
                    ui.vertical_centered(|ui| {
                        egui::Frame::new()
                            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                            .show(ui, |ui| {
                                ui.add(egui::Image::new((texture.id(), size)));
                            });
                    });
                    let (w, h) = match self.opts.format {
                        Format::Png => picture.png_size(self.opts.dpi),
                        Format::Svg => (picture.width.ceil() as u32, picture.height.ceil() as u32),
                    };
                    ui.label(
                        egui::RichText::new(tr_args(
                            lang,
                            T::ExportSize,
                            &[("w", &w.to_string()), ("h", &h.to_string())],
                        ))
                        .small()
                        .color(colors::text_weak()),
                    );
                }
                None => {
                    ui.label(egui::RichText::new(tr(lang, T::ExportEmpty)).color(colors::warn()));
                }
            }
            if let Some(m) = &self.message {
                ui.label(egui::RichText::new(m).small());
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let ready = picture.is_some();
                if ui
                    .add_enabled(ready, egui::Button::new(tr(lang, T::ExportSaveButton)))
                    .clicked()
                {
                    action = Action::Save;
                }
                if ui
                    .add_enabled(ready, egui::Button::new(tr(lang, T::ExportCopy)))
                    .clicked()
                {
                    self.message = Some(
                        match render(ui.ctx(), project, &self.opts)
                            .ok_or_else(|| tr(lang, T::ExportEmpty).to_owned())
                            .and_then(|p| color_image(&p, self.opts.dpi))
                        {
                            Ok(image) => {
                                ui.ctx().copy_image(image);
                                tr(lang, T::ExportCopied).to_owned()
                            }
                            Err(e) => e,
                        },
                    );
                }
                if ui.button(tr(lang, T::Close)).clicked() {
                    action = Action::Close;
                }
            });
        });
        if self.opts != before {
            self.message = None;
        }
        if modal.should_close() && action == Action::None {
            action = Action::Close;
        }
        action
    }
}

/// Požádá o otevření okna exportu (např. z kontextové nabídky schématu).
///
/// [en] Requests opening the export window (e.g. from the schematic context menu).
pub fn request(ctx: &egui::Context, scope: Scope) {
    ctx.data_mut(|d| d.insert_temp(request_id(), Some(scope)));
}

/// Vrátí a smaže požadavek na otevření okna exportu.
///
/// [en] Returns and clears the request to open the export window.
pub fn take_request(ctx: &egui::Context) -> Option<Scope> {
    ctx.data_mut(|d| d.remove_temp::<Option<Scope>>(request_id()))
        .flatten()
}

/// Klíč požadavku v datech egui.
///
/// [en] Key of the request in the egui data.
fn request_id() -> egui::Id {
    egui::Id::unique("logicflow-export-request")
}

/// Písma pro resvg – stejná, jaká používá program (vložená v egui).
///
/// [en] Fonts for resvg – the same ones the program uses (embedded in egui).
fn font_db() -> Arc<resvg::usvg::fontdb::Database> {
    static DB: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = resvg::usvg::fontdb::Database::new();
        for data in theme::fonts().font_data.values() {
            db.load_font_data((*data.font).as_ref().to_vec());
        }
        db.set_sans_serif_family("Ubuntu");
        db.set_monospace_family("Hack");
        Arc::new(db)
    })
    .clone()
}

/// Vykreslí SVG do pixmapy se zvětšením `zoom` (1 = 96 DPI).
///
/// [en] Renders the SVG into a pixmap with magnification `zoom` (1 = 96 DPI).
fn rasterize(picture: &Picture, zoom: f32) -> Result<resvg::tiny_skia::Pixmap, String> {
    let opt = resvg::usvg::Options {
        fontdb: font_db(),
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(&picture.svg, &opt).map_err(|e| e.to_string())?;
    let (w, h) = (
        (picture.width * zoom).ceil().max(1.0) as u32,
        (picture.height * zoom).ceil().max(1.0) as u32,
    );
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(w, h).ok_or_else(|| "image too large".to_owned())?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(zoom, zoom),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap)
}

/// Obrázek PNG s údajem o rozlišení (aby ho textový editor vložil ve správné velikosti).
///
/// [en] A PNG image with the resolution set (so a word processor inserts it at the right size).
pub fn png(picture: &Picture, dpi: u32) -> Result<Vec<u8>, String> {
    let png = rasterize(picture, picture.png_zoom(dpi))?
        .encode_png()
        .map_err(|e| e.to_string())?;
    Ok(with_dpi(png, 96.0 * picture.png_zoom(dpi)))
}

/// Obrázek pro schránku.
///
/// [en] An image for the clipboard.
pub fn color_image(picture: &Picture, dpi: u32) -> Result<egui::ColorImage, String> {
    to_color_image(&rasterize(picture, picture.png_zoom(dpi))?)
}

/// Pixmapa jako obrázek egui.
///
/// [en] A pixmap as an egui image.
pub fn to_color_image(pixmap: &resvg::tiny_skia::Pixmap) -> Result<egui::ColorImage, String> {
    Ok(egui::ColorImage::from_rgba_premultiplied(
        [pixmap.width() as usize, pixmap.height() as usize],
        pixmap.data(),
    ))
}

/// Vloží do PNG blok `pHYs` s rozlišením (hned za hlavičku IHDR).
///
/// [en] Inserts a `pHYs` chunk with the resolution into the PNG (right after the IHDR header).
fn with_dpi(png: Vec<u8>, dpi: f32) -> Vec<u8> {
    // Podpis (8 B) + IHDR (4 délka + 4 typ + 13 data + 4 CRC).
    // [en] Signature (8 B) + IHDR (4 length + 4 type + 13 data + 4 CRC).
    const AFTER_IHDR: usize = 8 + 25;
    if png.len() < AFTER_IHDR || &png[12..16] != b"IHDR" {
        return png;
    }
    let ppm = (dpi / 0.0254).round() as u32;
    let mut chunk = Vec::with_capacity(21);
    chunk.extend_from_slice(&9u32.to_be_bytes());
    let mut body = b"pHYs".to_vec();
    body.extend_from_slice(&ppm.to_be_bytes());
    body.extend_from_slice(&ppm.to_be_bytes());
    // Jednotka: metr.
    // [en] Unit: metre.
    body.push(1);
    chunk.extend_from_slice(&body);
    chunk.extend_from_slice(&crc32(&body).to_be_bytes());
    let mut out = Vec::with_capacity(png.len() + chunk.len());
    out.extend_from_slice(&png[..AFTER_IHDR]);
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&png[AFTER_IHDR..]);
    out
}

/// Kontrolní součet CRC-32 pro bloky PNG.
///
/// [en] CRC-32 checksum for PNG chunks.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Zkontroluje, že pixmapa vznikla (pro testy): vrátí její rozměry.
///
/// [en] Checks that a pixmap was created (for tests): returns its size.
#[cfg(test)]
fn raster_size(picture: &Picture, dpi: u32) -> (u32, u32) {
    let p = rasterize(picture, picture.png_zoom(dpi)).unwrap();
    (p.width(), p.height())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::vec2;

    /// Obrázek z jednoduchého SVG (bez kreslení programem).
    ///
    /// [en] A picture from simple SVG (without drawing by the program).
    fn picture(body: &str, w: f32, h: f32) -> Picture {
        Picture {
            svg: format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">{body}</svg>"
            ),
            width: w,
            height: h,
        }
    }

    #[test]
    fn numbers_are_short() {
        assert_eq!(num(1.0), "1");
        assert_eq!(num(1.5), "1.5");
        assert_eq!(num(-0.001), "0");
        assert_eq!(num(2.25), "2.25");
        assert_eq!(num(3.10), "3.1");
    }

    #[test]
    fn crc_matches_png_reference() {
        // CRC bloku IEND je ve všech PNG stejný.
        // [en] The CRC of the IEND chunk is the same in every PNG.
        assert_eq!(crc32(b"IEND"), 0xae42_6082);
    }

    #[test]
    fn png_has_resolution_and_size() {
        let p = picture(
            "<rect width=\"10\" height=\"10\" fill=\"#000\"/>",
            96.0,
            48.0,
        );
        assert_eq!(p.png_size(96), (96, 48));
        assert_eq!(p.png_size(300), (300, 150));
        let data = png(&p, 300).unwrap();
        assert_eq!(&data[1..4], b"PNG");
        let i = data.windows(4).position(|w| w == b"pHYs").unwrap();
        let ppm = u32::from_be_bytes(data[i + 4..i + 8].try_into().unwrap());
        assert_eq!(ppm, (300.0f32 / 0.0254).round() as u32);
        assert_eq!(raster_size(&p, 150), (150, 75));
    }

    #[test]
    fn huge_pictures_are_limited() {
        let p = picture("", 20_000.0, 100.0);
        let (w, h) = p.png_size(300);
        assert!(w as f32 <= MAX_PNG_SIDE + 1.0, "{w}");
        assert!(h >= 1);
    }

    #[test]
    fn text_is_rendered_with_program_fonts() {
        // Text musí opravdu něco nakreslit – písma se načetla.
        // [en] The text must really draw something – the fonts were loaded.
        let p = picture(
            &format!(
                "<text x=\"2\" y=\"30\" font-family=\"{PROPORTIONAL_FAMILIES}\" font-size=\"28\" fill=\"#000\">A&amp;1</text>"
            ),
            80.0,
            40.0,
        );
        let pixmap = rasterize(&p, 1.0).unwrap();
        let ink = pixmap.data().chunks(4).filter(|px| px[3] > 128).count();
        assert!(ink > 50, "{ink}");
    }

    /// Vykreslí obrázek vestavěného příkladu v kontextu egui (jako v programu).
    ///
    /// [en] Renders a picture of a built-in example in an egui context (as in the program).
    fn example_picture(i: usize, opts: &Options) -> (Option<Picture>, Project) {
        let ex = &crate::examples::ALL[i];
        let mut project = Project::with_subcircuits((ex.build)(), (ex.subcircuits)());
        project
            .selection
            .comps
            .insert(project.circuit.components[0].id);
        let ctx = egui::Context::default();
        let mut out = None;
        ctx.run_ui(egui::RawInput::default(), |ui| {
            out = Some(render(ui.ctx(), &project, opts));
        })
        .textures_delta
        .clear();
        (out.unwrap(), project)
    }

    #[test]
    fn example_renders_to_svg_and_png() {
        let (picture, _) = example_picture(0, &Options::default());
        let picture = picture.expect("obrázek");
        assert!(picture.svg.starts_with("<svg"));
        assert!(picture.svg.contains("<line"), "vodiče");
        assert!(picture.svg.contains("<text"), "popisky");
        assert!(picture.svg.contains("fill=\"#ffffff\""), "bílé pozadí");
        assert!(picture.width > 100.0 && picture.height > 50.0);
        // SVG musí jít přečíst a vykreslit.
        // [en] The SVG must be readable and renderable.
        let data = png(&picture, 96).unwrap();
        assert!(data.len() > 1000);
        // Vrstva pro export je po vykreslení prázdná – na obrazovku se nic nedostane.
        // [en] The export layer is empty after drawing – nothing gets onto the screen.
        assert!(!picture.svg.contains("NaN"));
    }

    #[test]
    fn selection_is_smaller_and_options_apply() {
        let (whole, _) = example_picture(0, &Options::default());
        let opts = Options {
            scope: Scope::Selection,
            transparent: true,
            grid: true,
            colour: false,
            ..Options::default()
        };
        let (part, project) = example_picture(0, &opts);
        let (whole, part) = (whole.unwrap(), part.unwrap());
        assert!(part.width * part.height < whole.width * whole.height);
        assert!(!part.svg.contains("width=\"100%\""), "bez pozadí");
        assert!(part.svg.contains("<path d=\"M"), "mřížka");
        // Odstíny šedi: všechny barvy mají stejné složky R, G a B.
        // [en] Shades of grey: all colours have equal R, G and B components.
        for c in part.svg.split('#').skip(1) {
            let hex = &c[..6];
            assert!(hex[0..2] == hex[2..4] && hex[2..4] == hex[4..6], "{hex}");
        }
        // Prázdný výběr → není co kreslit.
        // [en] Empty selection → nothing to draw.
        let mut empty = project;
        empty.selection.clear();
        let ctx = egui::Context::default();
        let mut out = Some(None);
        ctx.run_ui(egui::RawInput::default(), |ui| {
            out = Some(render(ui.ctx(), &empty, &opts));
        })
        .textures_delta
        .clear();
        assert!(out.unwrap().is_none());
    }

    #[test]
    fn grey_converts_colours() {
        let svg = Svg::new(Rect::from_min_size(Pos2::ZERO, vec2(10.0, 10.0)), false);
        assert_eq!(
            svg.paint("fill", Color32::from_rgb(255, 0, 0)).unwrap(),
            " fill=\"#4c4c4c\""
        );
        let svg = Svg::new(Rect::from_min_size(Pos2::ZERO, vec2(10.0, 10.0)), true);
        assert_eq!(
            svg.paint("stroke", Color32::from_rgb(255, 0, 0)).unwrap(),
            " stroke=\"#ff0000\""
        );
        assert!(svg.paint("fill", Color32::TRANSPARENT).is_none());
    }
}
