//! Nápověda v programu (F1 nebo oblast typu „Nápověda“) přímo ze souborů
//! Markdownu v `docs/napoveda/<jazyk>/src` – stejný text jako nápověda na webu.
//!
//! Soubory vloží do programu `build.rs` při sestavení (funguje tak i webová verze).
//! Při prvním zobrazení se Markdown přečte knihovnou pulldown-cmark do jednoduchých
//! bloků (nadpis, odstavec, odrážky, postup, tabulka, tip, obrázek) a ty se vykreslí
//! v egui. Pořadí a názvy kapitol určuje `SUMMARY.md`. Odkazy mezi kapitolami
//! otevřou kapitolu v programu, odkazy na web prohlížeč. Povolená podmnožina
//! Markdownu je popsaná v `docs/napoveda/README.md`.
//!
//! [en] In-program help (F1 or an area of type “Help”) straight from the Markdown files
//! in `docs/napoveda/<language>/src` – the same text as the help on the web.
//!
//! `build.rs` embeds the files into the program at build time (so the web version works
//! too). On first display the Markdown is read by the pulldown-cmark library into
//! simple blocks (heading, paragraph, bullets, steps, table, tip, image) which are
//! drawn with egui. The order and names of the chapters come from `SUMMARY.md`. Links
//! between chapters open the chapter in the program, web links the browser. The
//! allowed subset of Markdown is described in `docs/napoveda/README.md`.

use std::sync::OnceLock;

use egui::text::LayoutJob;
use egui::{RichText, TextureHandle, Ui};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::i18n::{Lang, T, tr};
use logicflow_vzhled::colors;

/// Soubory nápovědy vložené při sestavení (`build.rs`).
///
/// [en] Help files embedded at build time (`build.rs`).
mod files {
    include!(concat!(env!("OUT_DIR"), "/napoveda.rs"));
}

/// Úsek textu v odstavci.
///
/// [en] A piece of text in a paragraph.
#[derive(Clone, Debug, PartialEq)]
pub enum Inline {
    /// Text s řezem písma.
    ///
    /// [en] Text with a font style.
    Text {
        /// Text.
        ///
        /// [en] Text.
        text: String,
        /// Tučně.
        ///
        /// [en] Bold.
        bold: bool,
        /// Kurzívou.
        ///
        /// [en] Italic.
        italic: bool,
        /// Jako kód (název souboru, příkaz).
        ///
        /// [en] As code (file name, command).
        code: bool,
    },
    /// Odkaz na kapitolu (`soubor.md`) nebo na web.
    ///
    /// [en] Link to a chapter (`file.md`) or to the web.
    Link {
        /// Text odkazu.
        ///
        /// [en] Link text.
        text: String,
        /// Cíl odkazu.
        ///
        /// [en] Link target.
        target: String,
    },
    /// Obrázek uvnitř odstavce.
    ///
    /// [en] An image inside a paragraph.
    Image {
        /// Cesta k obrázku vůči kapitole.
        ///
        /// [en] Path to the image relative to the chapter.
        src: String,
        /// Popis obrázku.
        ///
        /// [en] Image description.
        alt: String,
    },
}

/// Blok kapitoly nápovědy.
///
/// [en] A block of a help chapter.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// Nadpis úrovně 2 nebo 3 (nadpis kapitoly je zvlášť).
    ///
    /// [en] Heading of level 2 or 3 (the chapter heading is separate).
    Heading(u8, Vec<Inline>),
    /// Odstavec.
    ///
    /// [en] Paragraph.
    Para(Vec<Inline>),
    /// Odrážky (`start` = `None`) nebo číslovaný postup.
    ///
    /// [en] Bullets (`start` = `None`) or numbered steps.
    List {
        /// Číslo první položky postupu.
        ///
        /// [en] Number of the first step.
        start: Option<u64>,
        /// Položky; každá může mít víc bloků (i vnořené odrážky).
        ///
        /// [en] Items; each may have several blocks (nested bullets too).
        items: Vec<Vec<Block>>,
    },
    /// Tabulka se záhlavím.
    ///
    /// [en] A table with a header.
    Table {
        /// Buňky záhlaví.
        ///
        /// [en] Header cells.
        head: Vec<Vec<Inline>>,
        /// Řádky s buňkami.
        ///
        /// [en] Rows of cells.
        rows: Vec<Vec<Vec<Inline>>>,
    },
    /// Tip nebo upozornění (`> …`).
    ///
    /// [en] A tip or warning (`> …`).
    Tip(Vec<Block>),
    /// Obrázek na samostatném řádku.
    ///
    /// [en] An image on its own line.
    Image {
        /// Cesta k obrázku vůči kapitole.
        ///
        /// [en] Path to the image relative to the chapter.
        src: String,
        /// Popis obrázku.
        ///
        /// [en] Image description.
        alt: String,
    },
    /// Blok kódu.
    ///
    /// [en] A code block.
    Code(String),
}

/// Kapitola nápovědy.
///
/// [en] A help chapter.
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    /// Soubor kapitoly (`zaciname.md`).
    ///
    /// [en] The chapter file (`zaciname.md`).
    pub file: String,
    /// Název v obsahu (z `SUMMARY.md`).
    ///
    /// [en] Name in the contents (from `SUMMARY.md`).
    pub title: String,
    /// Nadpis kapitoly (`# …`).
    ///
    /// [en] The chapter heading (`# …`).
    pub heading: String,
    /// Obsah kapitoly.
    ///
    /// [en] The chapter content.
    pub blocks: Vec<Block>,
    /// Prvky Markdownu, které nápověda v programu neumí zobrazit (hlídá test).
    ///
    /// [en] Markdown elements the in-program help cannot show (checked by a test).
    pub unsupported: Vec<String>,
}

/// Text vloženého souboru nápovědy (`cs/zaciname.md`).
///
/// [en] Text of an embedded help file (`cs/zaciname.md`).
fn text(path: &str) -> Option<&'static str> {
    files::TEXTS
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, t)| *t)
}

/// Obsah vloženého obrázku pro kapitolu v jazyce `lang`; když v daném jazyce chybí,
/// použije se český (anglická nápověda zatím snímky nemá).
///
/// [en] Content of an embedded image for a chapter in the language `lang`; when it is
/// missing in that language, the Czech one is used (the English help has no
/// screenshots yet).
pub fn image(lang: &str, src: &str) -> Option<&'static [u8]> {
    let src = src.trim_start_matches("./");
    [lang, "cs"].iter().find_map(|l| {
        let path = format!("{l}/{src}");
        files::IMAGES
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, b)| *b)
    })
}

/// Čtenář událostí pulldown-cmark, který skládá bloky.
///
/// [en] A reader of pulldown-cmark events that assembles blocks.
struct Reader<'a> {
    /// Události Markdownu.
    ///
    /// [en] Markdown events.
    events: Parser<'a>,
    /// Nepodporované prvky.
    ///
    /// [en] Unsupported elements.
    unsupported: Vec<String>,
    /// Hloubka tučného písma.
    ///
    /// [en] Depth of bold.
    bold: u32,
    /// Hloubka kurzívy.
    ///
    /// [en] Depth of italics.
    italic: u32,
}

/// Přidá text na konec úseků; navazuje-li na text stejného řezu, spojí je.
///
/// [en] Appends text to the pieces; if it follows text of the same style, joins them.
fn push_text(acc: &mut Vec<Inline>, text: &str, bold: bool, italic: bool, code: bool) {
    if let Some(Inline::Text {
        text: last,
        bold: b,
        italic: i,
        code: c,
    }) = acc.last_mut()
        && (*b, *i, *c) == (bold, italic, code)
    {
        last.push_str(text);
        return;
    }
    acc.push(Inline::Text {
        text: text.to_owned(),
        bold,
        italic,
        code,
    });
}

/// Prostý text úseků (pro text odkazu a popis obrázku).
///
/// [en] Plain text of the pieces (for link text and image description).
fn plain(inlines: &[Inline]) -> String {
    inlines
        .iter()
        .map(|i| match i {
            Inline::Text { text, .. } | Inline::Link { text, .. } => text.as_str(),
            Inline::Image { alt, .. } => alt.as_str(),
        })
        .collect()
}

impl<'a> Reader<'a> {
    /// Čtenář textu Markdownu (s tabulkami).
    ///
    /// [en] A reader of Markdown text (with tables).
    fn new(markdown: &'a str) -> Self {
        Self {
            events: Parser::new_ext(markdown, Options::ENABLE_TABLES),
            unsupported: Vec::new(),
            bold: 0,
            italic: 0,
        }
    }

    /// Bloky až do konce dokumentu nebo do konce, který pozná `is_end`.
    ///
    /// [en] Blocks up to the end of the document or the end recognised by `is_end`.
    fn blocks(&mut self, is_end: &dyn Fn(&TagEnd) -> bool) -> Vec<Block> {
        let mut out = Vec::new();
        let mut loose = Vec::new();
        while let Some(event) = self.events.next() {
            match event {
                Event::End(end) if is_end(&end) => break,
                Event::Start(tag) if is_block(&tag) => {
                    if !loose.is_empty() {
                        out.push(Block::Para(std::mem::take(&mut loose)));
                    }
                    if let Some(b) = self.block(tag) {
                        out.push(b);
                    }
                }
                Event::Rule => {}
                other => self.inline(other, &mut loose),
            }
        }
        if !loose.is_empty() {
            out.push(Block::Para(loose));
        }
        out
    }

    /// Jeden blok začínající značkou `tag`.
    ///
    /// [en] One block starting with the tag `tag`.
    fn block(&mut self, tag: Tag<'a>) -> Option<Block> {
        match tag {
            Tag::Paragraph => {
                let inl = self.inlines(&|e| matches!(e, TagEnd::Paragraph));
                // Obrázek sám na řádku je samostatný blok.
                // [en] An image alone on a line is a block of its own.
                Some(match inl.as_slice() {
                    [Inline::Image { src, alt }] => Block::Image {
                        src: src.clone(),
                        alt: alt.clone(),
                    },
                    _ => Block::Para(inl),
                })
            }
            Tag::Heading { level, .. } => {
                let inl = self.inlines(&|e| matches!(e, TagEnd::Heading(_)));
                let n = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    _ => 3,
                };
                Some(Block::Heading(n, inl))
            }
            Tag::List(start) => {
                let mut items = Vec::new();
                while let Some(event) = self.events.next() {
                    match event {
                        Event::Start(Tag::Item) => {
                            items.push(self.blocks(&|e| matches!(e, TagEnd::Item)));
                        }
                        Event::End(TagEnd::List(_)) => break,
                        _ => {}
                    }
                }
                Some(Block::List { start, items })
            }
            Tag::BlockQuote(_) => Some(Block::Tip(
                self.blocks(&|e| matches!(e, TagEnd::BlockQuote(_))),
            )),
            Tag::Table(_) => Some(self.table()),
            Tag::CodeBlock(_) => {
                let mut code = String::new();
                for event in self.events.by_ref() {
                    match event {
                        Event::Text(t) => code.push_str(&t),
                        Event::End(TagEnd::CodeBlock) => break,
                        _ => {}
                    }
                }
                Some(Block::Code(code.trim_end().to_owned()))
            }
            other => {
                self.unsupported.push(format!("{other:?}"));
                None
            }
        }
    }

    /// Tabulka: záhlaví a řádky.
    ///
    /// [en] A table: header and rows.
    fn table(&mut self) -> Block {
        let mut head = Vec::new();
        let mut rows = Vec::new();
        let mut row = Vec::new();
        while let Some(event) = self.events.next() {
            match event {
                Event::Start(Tag::TableCell) => {
                    row.push(self.inlines(&|e| matches!(e, TagEnd::TableCell)));
                }
                Event::End(TagEnd::TableHead) => head = std::mem::take(&mut row),
                Event::End(TagEnd::TableRow) => rows.push(std::mem::take(&mut row)),
                Event::End(TagEnd::Table) => break,
                _ => {}
            }
        }
        Block::Table { head, rows }
    }

    /// Úseky textu až do konce, který pozná `is_end`.
    ///
    /// [en] Pieces of text up to the end recognised by `is_end`.
    fn inlines(&mut self, is_end: &dyn Fn(&TagEnd) -> bool) -> Vec<Inline> {
        let mut acc = Vec::new();
        while let Some(event) = self.events.next() {
            match event {
                Event::End(end) if is_end(&end) => break,
                other => self.inline(other, &mut acc),
            }
        }
        acc
    }

    /// Zpracuje jednu událost uvnitř odstavce.
    ///
    /// [en] Handles one event inside a paragraph.
    fn inline(&mut self, event: Event<'a>, acc: &mut Vec<Inline>) {
        let (bold, italic) = (self.bold > 0, self.italic > 0);
        match event {
            Event::Text(t) => push_text(acc, &t, bold, italic, false),
            Event::Code(t) => push_text(acc, &t, bold, italic, true),
            Event::SoftBreak => push_text(acc, " ", bold, italic, false),
            Event::HardBreak => push_text(acc, "\n", bold, italic, false),
            Event::Start(Tag::Strong) => self.bold += 1,
            Event::End(TagEnd::Strong) => self.bold = self.bold.saturating_sub(1),
            Event::Start(Tag::Emphasis) => self.italic += 1,
            Event::End(TagEnd::Emphasis) => self.italic = self.italic.saturating_sub(1),
            Event::Start(Tag::Link { dest_url, .. }) => {
                let inner = self.inlines(&|e| matches!(e, TagEnd::Link));
                acc.push(Inline::Link {
                    text: plain(&inner),
                    target: dest_url.to_string(),
                });
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                let inner = self.inlines(&|e| matches!(e, TagEnd::Image));
                acc.push(Inline::Image {
                    src: dest_url.to_string(),
                    alt: plain(&inner),
                });
            }
            other => self.unsupported.push(format!("{other:?}")),
        }
    }
}

/// Začíná značkou blok (a ne úsek textu)?
///
/// [en] Does the tag start a block (and not a piece of text)?
fn is_block(tag: &Tag) -> bool {
    matches!(
        tag,
        Tag::Paragraph
            | Tag::Heading { .. }
            | Tag::List(_)
            | Tag::BlockQuote(_)
            | Tag::Table(_)
            | Tag::CodeBlock(_)
            | Tag::HtmlBlock
            | Tag::FootnoteDefinition(_)
            | Tag::DefinitionList
    )
}

/// Přečte kapitolu: nadpis `# …`, bloky a nepodporované prvky.
///
/// [en] Reads a chapter: the `# …` heading, blocks and unsupported elements.
pub fn parse(markdown: &str) -> (String, Vec<Block>, Vec<String>) {
    let mut reader = Reader::new(markdown);
    let mut blocks = reader.blocks(&|_| false);
    let heading = match blocks.first() {
        Some(Block::Heading(1, inl)) => {
            let h = plain(inl);
            blocks.remove(0);
            h
        }
        _ => String::new(),
    };
    (heading, blocks, reader.unsupported)
}

/// Kapitoly v pořadí obsahu `SUMMARY.md` (odkazy `[Název](soubor.md)`).
///
/// [en] Chapters in the order of the contents `SUMMARY.md` (links `[Name](file.md)`).
fn load(code: &str) -> Vec<Chapter> {
    let Some(summary) = text(&format!("{code}/SUMMARY.md")) else {
        return Vec::new();
    };
    let (_, blocks, _) = parse(summary);
    let mut links = Vec::new();
    collect_links(&blocks, &mut links);
    links
        .into_iter()
        .filter_map(|(title, file)| {
            let (heading, blocks, unsupported) = parse(text(&format!("{code}/{file}"))?);
            Some(Chapter {
                file,
                title,
                heading,
                blocks,
                unsupported,
            })
        })
        .collect()
}

/// Posbírá odkazy z bloků (pro obsah `SUMMARY.md`).
///
/// [en] Collects links from blocks (for the `SUMMARY.md` contents).
fn collect_links(blocks: &[Block], out: &mut Vec<(String, String)>) {
    for b in blocks {
        match b {
            Block::Para(inl) => {
                for i in inl {
                    if let Inline::Link { text, target } = i {
                        out.push((text.clone(), target.clone()));
                    }
                }
            }
            Block::List { items, .. } => {
                for item in items {
                    collect_links(item, out);
                }
            }
            _ => {}
        }
    }
}

/// Kapitoly nápovědy v jazyce `lang` (přečtou se jednou).
///
/// [en] Help chapters in the language `lang` (read once).
pub fn chapters(lang: Lang) -> &'static [Chapter] {
    static CS: OnceLock<Vec<Chapter>> = OnceLock::new();
    static EN: OnceLock<Vec<Chapter>> = OnceLock::new();
    match lang.base() {
        Lang::Cs | Lang::Ext(_) => CS.get_or_init(|| load("cs")),
        Lang::En => EN.get_or_init(|| load("en")),
    }
}

/// Pořadí kapitoly podle souboru (`klavesove-zkratky.md`).
///
/// [en] Index of a chapter by its file (`klavesove-zkratky.md`).
pub fn chapter_index(lang: Lang, file: &str) -> Option<usize> {
    chapters(lang).iter().position(|c| c.file == file)
}

/// Soubor kapitoly, na kterou vede odkaz (`soubor.md#kotva` → `soubor.md`); `None`
/// u odkazu na web nebo jinam.
///
/// [en] The chapter file a link leads to (`file.md#anchor` → `file.md`); `None` for a
/// web link or a link elsewhere.
fn chapter_link(target: &str) -> Option<&str> {
    let file = target.split('#').next().unwrap_or("");
    (file.ends_with(".md") && !file.contains("://")).then_some(file)
}

/// Co si kliknutí v kapitole vyžádalo.
///
/// [en] What a click in a chapter asked for.
#[derive(Default)]
struct Nav {
    /// Otevřít kapitolu (soubor).
    ///
    /// [en] Open a chapter (file).
    goto: Option<String>,
}

/// Kam vede odkaz v textu: kapitola nápovědy, nebo web.
///
/// [en] Where a link in the text leads: a help chapter or the web.
#[derive(Clone, Debug, PartialEq)]
enum Target {
    /// Kapitola (soubor).
    ///
    /// [en] A chapter (file).
    Chapter(String),
    /// Adresa na webu.
    ///
    /// [en] A web address.
    Web(String),
}

/// Kam vede cíl odkazu z Markdownu; `None` = odkaz jen pro web nápovědy (např. jiný
/// jazyk), v programu se ukáže jako text.
///
/// [en] Where a Markdown link target leads; `None` = a link only for the help website
/// (e.g. another language), shown as text in the program.
fn link_target(target: &str) -> Option<Target> {
    if let Some(file) = chapter_link(target) {
        Some(Target::Chapter(file.to_owned()))
    } else if target.starts_with("http://") || target.starts_with("https://") {
        Some(Target::Web(target.to_owned()))
    } else {
        None
    }
}

/// Úseky jako jeden text s řezy písma; odkazy mají barvu a podtržení a jejich rozsah
/// (ve znacích) se zapíše do `links`.
///
/// [en] The pieces as one text with font styles; links have a colour and underline and
/// their range (in characters) is written into `links`.
fn job(
    ui: &Ui,
    inlines: &[Inline],
    size: Option<f32>,
    mut links: Option<&mut Vec<(std::ops::Range<usize>, Target)>>,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    let style = ui.style();
    for i in inlines {
        let mut target = None;
        let rt = match i {
            Inline::Text {
                text,
                bold,
                italic,
                code,
            } => {
                let mut rt = RichText::new(text);
                if *code {
                    rt = rt.code();
                }
                if *bold {
                    rt = rt.strong();
                }
                if *italic {
                    rt = rt.italics();
                }
                rt
            }
            Inline::Link { text, target: t } => {
                target = link_target(t);
                if target.is_some() {
                    RichText::new(text)
                        .color(ui.visuals().hyperlink_color)
                        .underline()
                } else {
                    RichText::new(text)
                }
            }
            Inline::Image { alt, .. } => RichText::new(alt).italics(),
        };
        let rt = match size {
            Some(s) => rt.size(s),
            None => rt,
        };
        let from = job.text.chars().count();
        rt.append_to(
            &mut job,
            style,
            egui::FontSelection::Default,
            egui::Align::LEFT,
        );
        if let (Some(t), Some(links)) = (target, links.as_deref_mut()) {
            links.push((from..job.text.chars().count(), t));
        }
    }
    job
}

/// Vykreslí úseky textu jako jeden zalomený text; odkaz se pozná podle místa kliknutí
/// (nad odkazem se ukáže ruka).
///
/// [en] Draws pieces of text as one wrapped text; a link is recognised by the place of
/// the click (a hand is shown over a link).
fn inlines_ui(ui: &mut Ui, inlines: &[Inline], nav: &mut Nav) {
    let mut links = Vec::new();
    let job = job(ui, inlines, None, Some(&mut links));
    if links.is_empty() {
        ui.add(egui::Label::new(job).wrap());
        return;
    }
    let (pos, galley, response) = egui::Label::new(job)
        .wrap()
        .sense(egui::Sense::click())
        .layout_in_ui(ui);
    ui.painter()
        .galley(pos, galley.clone(), ui.visuals().text_color());
    let Some(pointer) = response.hover_pos() else {
        return;
    };
    let at = galley.cursor_from_pos(pointer - pos).index.0;
    // Kurzor za posledním znakem řádku by ukazoval na další znak – bere se i předchozí.
    // [en] A cursor after the last character of a row would point to the next one – the previous one counts too.
    let hit = links
        .iter()
        .find(|(r, _)| r.contains(&at) || (at > 0 && r.contains(&(at - 1)) && at == r.end));
    if let Some((_, target)) = hit {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if response.clicked() {
            match target {
                Target::Chapter(file) => nav.goto = Some(file.clone()),
                Target::Web(url) => ui.ctx().open_url(egui::OpenUrl::new_tab(url)),
            }
        }
    }
}

/// Obrázek nápovědy jako textura (načte se jednou a pamatuje se v egui).
///
/// [en] A help image as a texture (loaded once and kept in egui).
fn texture(ctx: &egui::Context, lang: Lang, src: &str) -> Option<TextureHandle> {
    let id = egui::Id::unique(("logicflow-help-image", lang.code(), src));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(t);
    }
    let bytes = image(lang.code(), src)?;
    let pixmap = resvg::tiny_skia::Pixmap::decode_png(bytes).ok()?;
    let img = crate::export::to_color_image(&pixmap).ok()?;
    let handle = ctx.load_texture(format!("help:{src}"), img, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    Some(handle)
}

/// Vykreslí bloky.
///
/// [en] Draws blocks.
fn blocks_ui(ui: &mut Ui, blocks: &[Block], lang: Lang, nav: &mut Nav) {
    for block in blocks {
        match block {
            Block::Heading(level, inl) => {
                ui.add_space(8.0);
                let size = if *level <= 2 { 15.0 } else { 13.5 };
                let mut job = job(ui, inl, Some(size), None);
                for s in &mut job.sections {
                    s.format.color = ui.visuals().strong_text_color();
                }
                ui.add(egui::Label::new(job).wrap());
            }
            Block::Para(inl) => {
                inlines_ui(ui, inl, nav);
                ui.add_space(4.0);
            }
            Block::List { start, items } => {
                for (i, item) in items.iter().enumerate() {
                    let marker = match start {
                        Some(s) => RichText::new(format!("{}.", s + i as u64))
                            .strong()
                            .color(colors::accent()),
                        None => RichText::new("•").color(colors::accent()),
                    };
                    ui.horizontal_top(|ui| {
                        ui.label(marker);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            blocks_ui(ui, item, lang, nav);
                        });
                    });
                }
                ui.add_space(4.0);
            }
            Block::Table { head, rows } => {
                let cols = head.len().max(rows.iter().map(Vec::len).max().unwrap_or(0));
                egui::Grid::new(("help_table", ui.next_auto_id()))
                    .striped(true)
                    .num_columns(cols)
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        for cell in head {
                            let mut j = job(ui, cell, None, None);
                            for s in &mut j.sections {
                                s.format.color = ui.visuals().strong_text_color();
                            }
                            ui.add(egui::Label::new(j));
                        }
                        ui.end_row();
                        for row in rows {
                            for (c, cell) in row.iter().enumerate() {
                                // První sloupec (klávesa, součástka) se nezalamuje.
                                // [en] The first column (key, component) does not wrap.
                                let label = egui::Label::new(job(ui, cell, None, None));
                                ui.add(if c == 0 { label.extend() } else { label.wrap() });
                            }
                            ui.end_row();
                        }
                    });
                ui.add_space(4.0);
            }
            Block::Tip(inner) => {
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(colors::accent().gamma_multiply(0.18))
                    .stroke(egui::Stroke::new(1.0, colors::accent()))
                    .corner_radius(4)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        blocks_ui(ui, inner, lang, nav);
                    });
                ui.add_space(4.0);
            }
            Block::Image { src, alt } => {
                ui.add_space(4.0);
                match texture(ui.ctx(), lang, src) {
                    Some(t) => {
                        let size = t.size_vec2();
                        let width = size.x.min(ui.available_width());
                        ui.add(
                            egui::Image::from_texture(egui::load::SizedTexture::new(t.id(), size))
                                .fit_to_exact_size(egui::vec2(width, size.y * width / size.x)),
                        )
                        .on_hover_text(alt);
                    }
                    None => {
                        ui.label(RichText::new(alt).italics().color(colors::text_weak()));
                    }
                }
                ui.add_space(4.0);
            }
            Block::Code(code) => {
                ui.label(RichText::new(code).code());
                ui.add_space(4.0);
            }
        }
    }
}

/// Vykreslí kapitolu; když je zadaná `anchor`, posune se na nadpis, který tak začíná.
///
/// [en] Draws a chapter; when `anchor` is given, scrolls to the heading starting with it.
fn render(ui: &mut Ui, chapter: &Chapter, lang: Lang, anchor: &mut Option<String>) -> Nav {
    let mut nav = Nav::default();
    ui.heading(&chapter.heading);
    ui.add_space(4.0);
    match anchor.take() {
        None => blocks_ui(ui, &chapter.blocks, lang, &mut nav),
        Some(a) => {
            // Bloky po jednom, aby šlo poznat nadpis, na který se má posunout.
            // [en] Blocks one by one to find the heading to scroll to.
            for block in &chapter.blocks {
                let r = ui
                    .scope(|ui| blocks_ui(ui, std::slice::from_ref(block), lang, &mut nav))
                    .response;
                if let Block::Heading(_, inl) = block
                    && plain(inl).starts_with(&a)
                {
                    r.scroll_to_me(Some(egui::Align::TOP));
                }
            }
        }
    }
    nav
}

/// Okno nápovědy (F1).
///
/// [en] Help window (F1).
pub struct HelpWindow {
    /// Je okno otevřené?
    ///
    /// [en] Is the window open?
    pub open: bool,
    /// Pořadí zobrazené kapitoly.
    ///
    /// [en] Index of the chapter shown.
    pub section: usize,
    /// Začátek nadpisu, na který se má okno posunout (jednou).
    ///
    /// [en] Start of the heading the window should scroll to (once).
    anchor: Option<String>,
}

impl HelpWindow {
    /// Zavřené okno na první kapitole.
    ///
    /// [en] Closed window at the first chapter.
    pub fn new() -> Self {
        Self {
            open: false,
            section: 0,
            anchor: None,
        }
    }

    /// Otevře nápovědu na kapitole `file` a případně na nadpisu začínajícím `anchor`.
    ///
    /// [en] Opens the help at the chapter `file` and possibly at the heading starting with `anchor`.
    pub fn show_chapter(&mut self, lang: Lang, file: &str, anchor: Option<&str>) {
        self.open = true;
        self.section = chapter_index(lang, file).unwrap_or(0);
        self.anchor = anchor.map(str::to_owned);
    }

    /// Vykreslí okno: seznam kapitol vlevo, obsah vpravo.
    ///
    /// [en] Draws the window: list of chapters on the left, content on the right.
    pub fn ui(&mut self, ctx: &egui::Context, lang: Lang) {
        if !self.open {
            return;
        }
        let chs = chapters(lang);
        let mut open = self.open;
        let mut goto = None;
        egui::Window::new(tr(lang, T::Manual))
            .open(&mut open)
            .default_size([780.0, 540.0])
            .min_size([520.0, 300.0])
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| {
                egui::Panel::left("help_nav")
                    .resizable(false)
                    .exact_size(200.0)
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("help_nav_scroll")
                            .show(ui, |ui| {
                                for (i, c) in chs.iter().enumerate() {
                                    if ui
                                        .add(
                                            egui::Button::selectable(self.section == i, &c.title)
                                                .wrap(),
                                        )
                                        .clicked()
                                    {
                                        self.section = i;
                                    }
                                }
                            });
                    });
                egui::CentralPanel::default_margins().show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(("help_body", self.section))
                        .show(ui, |ui| {
                            if let Some(c) = chs.get(self.section) {
                                goto = render(ui, c, lang, &mut self.anchor).goto;
                            }
                        });
                });
            });
        if let Some(i) = goto.and_then(|f| chapter_index(lang, &f)) {
            self.section = i;
        }
        self.open = open;
    }
}

/// Nápověda zobrazená v oblasti (typ editoru „Nápověda“).
///
/// [en] Help shown in an area (editor type “Help”).
pub fn area(ui: &mut Ui, section: &mut usize, lang: Lang) {
    let chs = chapters(lang);
    egui::Frame::new().inner_margin(8).show(ui, |ui| {
        let current = chs.get(*section).map_or("", |c| c.title.as_str());
        egui::ComboBox::from_id_salt("help_area_section")
            .selected_text(current)
            .width(ui.available_width().min(320.0))
            .show_ui(ui, |ui| {
                for (i, c) in chs.iter().enumerate() {
                    ui.selectable_value(section, i, &c.title);
                }
            });
        ui.add_space(6.0);
        let mut goto = None;
        egui::ScrollArea::vertical()
            .id_salt(("help_area_body", *section))
            .auto_shrink(false)
            .show(ui, |ui| {
                if let Some(c) = chs.get(*section) {
                    goto = render(ui, c, lang, &mut None).goto;
                }
            });
        if let Some(i) = goto.and_then(|f| chapter_index(lang, &f)) {
            *section = i;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_follow_summary_in_both_languages() {
        let cs = chapters(Lang::Cs);
        let en = chapters(Lang::En);
        assert!(cs.len() >= 10);
        let files = |c: &[Chapter]| c.iter().map(|c| c.file.clone()).collect::<Vec<_>>();
        assert_eq!(files(cs), files(en));
        assert_eq!(cs[0].file, "uvod.md");
        for c in cs.iter().chain(en) {
            assert!(!c.title.is_empty() && !c.heading.is_empty(), "{}", c.file);
            assert!(!c.blocks.is_empty(), "{}", c.file);
            assert!(
                c.unsupported.is_empty(),
                "{}: nepodporované prvky {:?}",
                c.file,
                c.unsupported
            );
        }
        assert!(chapter_index(Lang::Cs, "klavesove-zkratky.md").is_some());
        assert!(chapter_index(Lang::En, "caste-otazky.md").is_some());
    }

    /// Projde bloky i vnořené bloky.
    ///
    /// [en] Walks the blocks and nested blocks.
    fn walk<'a>(blocks: &'a [Block], f: &mut dyn FnMut(&'a Block)) {
        for b in blocks {
            f(b);
            match b {
                Block::List { items, .. } => {
                    for i in items {
                        walk(i, f);
                    }
                }
                Block::Tip(inner) => walk(inner, f),
                _ => {}
            }
        }
    }

    #[test]
    fn images_and_links_resolve() {
        for lang in [Lang::Cs, Lang::En] {
            for c in chapters(lang) {
                walk(&c.blocks, &mut |b| {
                    let inl: &[Inline] = match b {
                        Block::Image { src, .. } => {
                            let bytes = image(lang.code(), src)
                                .unwrap_or_else(|| panic!("{}: chybí obrázek {src}", c.file));
                            assert!(resvg::tiny_skia::Pixmap::decode_png(bytes).is_ok(), "{src}");
                            &[]
                        }
                        Block::Para(i) | Block::Heading(_, i) => i,
                        _ => &[],
                    };
                    for i in inl {
                        if let Inline::Link { target, .. } = i
                            && let Some(file) = chapter_link(target)
                        {
                            assert!(
                                chapter_index(lang, file).is_some(),
                                "{}: odkaz na neexistující kapitolu {file}",
                                c.file
                            );
                        }
                    }
                });
            }
        }
    }

    #[test]
    fn markdown_blocks() {
        let md = "# Kapitola\n\nText **tučně** a `kód`, [odkaz](jina.md).\n\n\
                  ## Část\n\n- a\n  - vnořená\n- b\n\n1. první\n2. druhý\n\n\
                  | Klávesa | Akce |\n| --- | --- |\n| F1 | nápověda |\n\n\
                  > **Tip:** zkuste to.\n\n![Popis](obrazky/x.png)\n";
        let (heading, blocks, unsupported) = parse(md);
        assert_eq!(heading, "Kapitola");
        assert!(unsupported.is_empty());
        assert!(matches!(&blocks[0], Block::Para(i) if i.len() == 7));
        assert!(matches!(&blocks[1], Block::Heading(2, _)));
        let Block::List { start: None, items } = &blocks[2] else {
            panic!("odrážky");
        };
        assert_eq!(items.len(), 2);
        assert!(matches!(items[0].last(), Some(Block::List { .. })));
        assert!(matches!(&blocks[3], Block::List { start: Some(1), items } if items.len() == 2));
        let Block::Table { head, rows } = &blocks[4] else {
            panic!("tabulka");
        };
        assert_eq!((head.len(), rows.len()), (2, 1));
        assert!(matches!(&blocks[5], Block::Tip(_)));
        assert!(
            matches!(&blocks[6], Block::Image { src, alt } if src == "obrazky/x.png" && alt == "Popis")
        );
        assert_eq!(chapter_link("jina.md#cast"), Some("jina.md"));
        assert_eq!(chapter_link("https://example.com/a.md"), None);
    }
}
