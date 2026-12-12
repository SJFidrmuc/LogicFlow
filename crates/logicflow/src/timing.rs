//! Časový diagram (logický analyzátor) vstupů a výstupů obvodu.
//!
//! [en] Timing diagram (logic analyser) of the circuit's inputs and outputs.

use crate::i18n::{Lang, T, tr};
use crate::project::Project;
use egui::{Align2, FontId, Rect, Sense, Stroke, Ui, pos2};
use logicflow_core::LogicValue;
use logicflow_vzhled::{colors, signal_color};

/// Kolik sekund historie je vidět.
///
/// [en] How many seconds of history are visible.
const WINDOW: f64 = 20.0;
/// Šířka sloupce s názvy signálů.
///
/// [en] Width of the column with signal names.
const NAME_W: f32 = 70.0;
/// Výška řádku jednoho signálu.
///
/// [en] Height of one signal row.
const ROW_H: f32 = 30.0;

/// Vykreslí časový diagram zaznamenaných signálů projektu.
///
/// [en] Draws the timing diagram of the project's recorded signals.
pub fn ui(ui: &mut Ui, project: &Project, lang: Lang) {
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, colors::panel());

    if project.signals.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            tr(lang, T::TimingEmpty),
            FontId::proportional(13.0),
            colors::text_weak(),
        );
        return;
    }

    let now = project.time;
    let t0 = (now - WINDOW).max(0.0);
    let t1 = t0 + WINDOW;
    let plot = Rect::from_min_max(
        pos2(rect.left() + NAME_W, rect.top() + 8.0),
        pos2(rect.right() - 12.0, rect.bottom() - 24.0),
    );
    if plot.width() < 20.0 || plot.height() < 20.0 {
        return;
    }
    let x_of = |t: f64| plot.left() + ((t - t0) / WINDOW) as f32 * plot.width();

    // Svislé čáry po sekundách, popisky po pěti.
    // [en] Vertical lines every second, labels every five.
    for s in t0.ceil() as i64..=t1.floor() as i64 {
        let x = x_of(s as f64);
        let major = s % 5 == 0;
        let c = if major {
            colors::grid_major()
        } else {
            colors::grid_minor()
        };
        painter.line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(1.0, c),
        );
        if major {
            painter.text(
                pos2(x, plot.bottom() + 4.0),
                Align2::CENTER_TOP,
                format!("{s}"),
                FontId::proportional(11.0),
                colors::text_weak(),
            );
        }
    }
    painter.text(
        pos2(rect.left() + 12.0, rect.bottom() - 4.0),
        Align2::LEFT_BOTTOM,
        tr(lang, T::TimeAxis),
        FontId::proportional(11.0),
        colors::text_weak(),
    );

    // Řádky diagramu: jednobitový signál má jeden řádek, sběrnice pruh s hex hodnotou a po
    // kliknutí na název navíc řádek pro každý bit.
    // [en] Rows of the diagram: a one-bit signal has one row, a bus a strip with a hex value
    // and, after a click on the name, one more row per bit.
    let mut row = 0usize;
    for signal in &project.signals {
        let key = ui.scope_id().with(("timing-expanded", signal.id));
        let mut expanded =
            signal.width > 1 && ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
        let top = plot.top() + row as f32 * ROW_H;
        if top + ROW_H > plot.bottom() + 1.0 {
            break;
        }
        if signal.width > 1 {
            // Název sběrnice je tlačítko: rozbalí nebo sbalí řádky bitů.
            // [en] The bus name is a button: it expands or collapses the bit rows.
            let name_rect = Rect::from_min_max(
                pos2(rect.left(), top),
                pos2(rect.left() + NAME_W, top + ROW_H),
            );
            let r = ui
                .interact(name_rect, key.with("click"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if r.clicked() {
                expanded = !expanded;
                ui.data_mut(|d| d.insert_temp(key, expanded));
            }
            draw_strip(
                &painter,
                &plot,
                &x_of,
                top,
                signal,
                (t0, now),
                rect.left() + 12.0,
                expanded,
            );
        } else {
            let changes: Vec<(f64, LogicValue)> = signal
                .changes
                .iter()
                .map(|&(t, s)| (t, s.scalar_or_x()))
                .collect();
            draw_bit(
                &painter,
                &plot,
                &x_of,
                top,
                &signal.label,
                &changes,
                (t0, now),
                rect.left() + 12.0,
            );
        }
        row += 1;
        if expanded {
            for i in 0..signal.width {
                let top = plot.top() + row as f32 * ROW_H;
                if top + ROW_H > plot.bottom() + 1.0 {
                    break;
                }
                let changes: Vec<(f64, LogicValue)> = signal
                    .changes
                    .iter()
                    .filter(|(_, s)| s.width() > i)
                    .map(|&(t, s)| (t, s.bit(i)))
                    .collect();
                draw_bit(
                    &painter,
                    &plot,
                    &x_of,
                    top,
                    &format!("  [{i}]"),
                    &changes,
                    (t0, now),
                    rect.left() + 12.0,
                );
                row += 1;
            }
        }
    }

    // Kurzor „teď“.
    // [en] The “now” cursor.
    let x = x_of(now);
    painter.line_segment(
        [pos2(x, plot.top()), pos2(x, plot.bottom())],
        Stroke::new(1.0, colors::accent()),
    );
}

/// Nakreslí řádek jednoho bitu: úroveň, přechody a barevné podbarvení.
///
/// [en] Draws the row of one bit: the level, the transitions and the colour tint.
#[allow(clippy::too_many_arguments)]
fn draw_bit(
    painter: &egui::Painter,
    plot: &Rect,
    x_of: &dyn Fn(f64) -> f32,
    top: f32,
    label: &str,
    changes: &[(f64, LogicValue)],
    (t0, now): (f64, f64),
    label_x: f32,
) {
    let hi = top + 7.0;
    let lo = top + ROW_H - 7.0;
    painter.text(
        pos2(label_x, (hi + lo) / 2.0),
        Align2::LEFT_CENTER,
        label,
        FontId::monospace(13.0),
        colors::text(),
    );
    let mut prev_y: Option<f32> = None;
    for (i, &(from, v)) in changes.iter().enumerate() {
        let to = changes.get(i + 1).map_or(now, |n| n.0);
        if to < t0 {
            continue;
        }
        let (x0, x1) = (x_of(from.max(t0)), x_of(to));
        let y = match v {
            LogicValue::One => hi,
            LogicValue::Zero => lo,
            _ => (hi + lo) / 2.0,
        };
        if let Some(py) = prev_y
            && (py - y).abs() > 0.5
        {
            painter.line_segment(
                [pos2(x0, py), pos2(x0, y)],
                Stroke::new(1.5, colors::text_weak()),
            );
        }
        if matches!(v, LogicValue::One | LogicValue::X) {
            let alpha = if v == LogicValue::One { 0.12 } else { 0.25 };
            painter.rect_filled(
                Rect::from_min_max(pos2(x0, hi), pos2(x1, lo)),
                0.0,
                signal_color(v).gamma_multiply(alpha),
            );
        }
        painter.line_segment(
            [pos2(x0, y), pos2(x1, y)],
            Stroke::new(2.0, signal_color(v)),
        );
        prev_y = Some(y);
    }
    painter.line_segment(
        [
            pos2(plot.left(), top + ROW_H),
            pos2(plot.right(), top + ROW_H),
        ],
        Stroke::new(1.0, colors::gap()),
    );
}

/// Nakreslí pruh sběrnice: šestiúhelníky s hodnotou v hex, přechody jako zkřížené hrany.
/// Barva podle `Signal::tint` (neurčitý bit = X, samá Z = prostřední čára).
///
/// [en] Draws a bus strip: hexagons with the value in hex, transitions as crossing edges.
/// The colour follows `Signal::tint` (an undefined bit = X, all Z = a middle line).
#[allow(clippy::too_many_arguments)]
fn draw_strip(
    painter: &egui::Painter,
    plot: &Rect,
    x_of: &dyn Fn(f64) -> f32,
    top: f32,
    signal: &crate::project::Signal,
    (t0, now): (f64, f64),
    label_x: f32,
    expanded: bool,
) {
    let hi = top + 7.0;
    let lo = top + ROW_H - 7.0;
    let mid = (hi + lo) / 2.0;
    let arrow = if expanded { "▾ " } else { "▸ " };
    painter.text(
        pos2(label_x, mid),
        Align2::LEFT_CENTER,
        format!("{arrow}{}", signal.label),
        FontId::monospace(13.0),
        colors::text(),
    );
    for (i, &(from, v)) in signal.changes.iter().enumerate() {
        let to = signal.changes.get(i + 1).map_or(now, |n| n.0);
        if to < t0 {
            continue;
        }
        let (x0, x1) = (x_of(from.max(t0)), x_of(to));
        if x1 - x0 < 0.5 {
            continue;
        }
        let tint = v.tint();
        let color = signal_color(tint);
        let all_z = (0..v.width()).all(|b| v.bit(b) == LogicValue::Z);
        if all_z {
            painter.line_segment([pos2(x0, mid), pos2(x1, mid)], Stroke::new(2.0, color));
            continue;
        }
        let slant = ((x1 - x0) / 3.0).min(5.0);
        let points = vec![
            pos2(x0, mid),
            pos2(x0 + slant, hi),
            pos2(x1 - slant, hi),
            pos2(x1, mid),
            pos2(x1 - slant, lo),
            pos2(x0 + slant, lo),
        ];
        let alpha = if tint == LogicValue::X { 0.25 } else { 0.12 };
        painter.add(egui::Shape::convex_polygon(
            points,
            color.gamma_multiply(alpha),
            Stroke::new(1.5, color),
        ));
        let text = v.hex();
        let font = FontId::monospace(12.0);
        let galley = painter.layout_no_wrap(text.clone(), font.clone(), colors::text());
        if galley.size().x + 4.0 * slant < x1 - x0 {
            painter.text(
                pos2((x0 + x1) / 2.0, mid),
                Align2::CENTER_CENTER,
                text,
                font,
                colors::text(),
            );
        }
    }
    painter.line_segment(
        [
            pos2(plot.left(), top + ROW_H),
            pos2(plot.right(), top + ROW_H),
        ],
        Stroke::new(1.0, colors::gap()),
    );
}
