pub mod render;

use crate::data::{DataSource, Record};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Align {
    Left,
    #[default]
    Center,
    Right,
}

/// Text direction, clockwise. 90°/270° run the lines across the tape (top to bottom /
/// bottom to top), which suits narrow tape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Rotation {
    #[default]
    R0,
    R90,
    R180,
    R270,
}

impl Rotation {
    pub const ALL: [Rotation; 4] = [Self::R0, Self::R90, Self::R180, Self::R270];
    /// Clockwise quarter turns (0..=3).
    pub fn quarters(self) -> u8 {
        self as u8
    }
    pub fn degrees(self) -> u16 {
        self.quarters() as u16 * 90
    }
    pub fn from_degrees(d: u16) -> Option<Self> {
        d.is_multiple_of(90).then(|| Self::ALL[(d / 90 % 4) as usize])
    }
    /// Next clockwise step (270° wraps to 0°).
    pub fn next(self) -> Self {
        Self::ALL[(self.quarters() as usize + 1) % 4]
    }
}

/// Automatic line wrapping for a [`TextBlock`], keeping long values (such as spreadsheet
/// row names) compact instead of stretching into one huge line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum TextWrap {
    /// Keep explicit line breaks only.
    #[default]
    None,
    /// Balance text across up to `n` lines of roughly equal width (`2..=12`).
    Lines(u8),
    /// Wrap text so lines stay within this width in millimetres.
    MaxWidthMm(f32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextBlock {
    pub text: String,
    /// Font family; empty = system sans-serif.
    pub font: String,
    /// `None` = auto-fit to the tape height.
    pub size_pt: Option<f32>,
    pub bold: bool,
    /// Optional per-character bold ranges `[start, end)` in char indices into `text`
    /// (used when only part of the text block is bold).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bold_spans: Vec<(usize, usize)>,
    pub italic: bool,
    /// Optional per-character italic ranges `[start, end)` in char indices into `text`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub italic_spans: Vec<(usize, usize)>,
    pub underline: bool,
    /// Optional per-character underline ranges `[start, end)` in char indices into `text`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub underline_spans: Vec<(usize, usize)>,
    pub align: Align,
    /// Baseline-to-baseline distance as a multiple of the font's line box.
    pub line_spacing: f32,
    /// Missing in files saved before rotation existed: upright.
    #[serde(default)]
    pub rotation: Rotation,
    /// Automatic line wrapping; missing in older files: off.
    #[serde(default)]
    pub wrap: TextWrap,
}

impl Default for TextBlock {
    fn default() -> Self {
        Self {
            text: String::new(),
            font: String::new(),
            size_pt: None,
            bold: false,
            bold_spans: Vec::new(),
            italic: false,
            italic_spans: Vec::new(),
            underline: false,
            underline_spans: Vec::new(),
            align: Align::Center,
            line_spacing: 1.0,
            rotation: Rotation::R0,
            wrap: TextWrap::None,
        }
    }
}

impl TextBlock {
    pub fn style_channel(&self, kind: StyleKind) -> (bool, &[(usize, usize)]) {
        match kind {
            StyleKind::Bold => (self.bold, &self.bold_spans),
            StyleKind::Italic => (self.italic, &self.italic_spans),
            StyleKind::Underline => (self.underline, &self.underline_spans),
        }
    }

    pub fn style_channel_mut(&mut self, kind: StyleKind) -> (&mut bool, &mut Vec<(usize, usize)>) {
        match kind {
            StyleKind::Bold => (&mut self.bold, &mut self.bold_spans),
            StyleKind::Italic => (&mut self.italic, &mut self.italic_spans),
            StyleKind::Underline => (&mut self.underline, &mut self.underline_spans),
        }
    }

    pub fn clear_inline_spans(&mut self) {
        self.bold_spans.clear();
        self.italic_spans.clear();
        self.underline_spans.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Ec {
    L,
    #[default]
    M,
    Q,
    H,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct QrBlock {
    pub data: String,
    pub ec: Ec,
}

/// Data Matrix symbol shape. Rectangles (8/12/16 modules high) give bigger
/// modules on narrow tape; Auto picks whichever prints larger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DmShape {
    #[default]
    Auto,
    Square,
    Rectangle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DataMatrixBlock {
    pub data: String,
    pub shape: DmShape,
}

/// Numbered labels: prefix + zero-padded number + suffix, one value per label.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SequenceBlock {
    pub prefix: String,
    pub start: i64,
    pub step: i64,
    /// How many labels the sequence prints (ignored when spreadsheet rows drive the job).
    pub count: u32,
    /// Zero-pad the number to this many digits (0 = no padding).
    pub digits: u8,
    pub suffix: String,
    /// Font and style (its `text` is unused).
    pub style: TextBlock,
}

impl Default for SequenceBlock {
    fn default() -> Self {
        Self {
            prefix: String::new(),
            start: 1,
            step: 1,
            count: 10,
            digits: 3,
            suffix: String::new(),
            style: TextBlock { text: String::new(), bold: true, ..Default::default() },
        }
    }
}

impl SequenceBlock {
    pub fn number(&self, i: u64) -> i64 {
        self.start.saturating_add((i as i64).saturating_mul(self.step))
    }

    /// The value printed on label `i` (prefix/suffix may use placeholders).
    pub fn format(&self, i: u64, v: &Vars) -> String {
        let n = self.number(i);
        let w = self.digits as usize;
        let num = if n < 0 { format!("-{:0w$}", n.unsigned_abs()) } else { format!("{n:0w$}") };
        format!("{}{num}{}", expand(&self.prefix, v), expand(&self.suffix, v))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BarKind {
    #[default]
    Code128,
    Code39,
    Ean13,
    Ean8,
    UpcA,
}

impl BarKind {
    pub const ALL: [BarKind; 5] = [Self::Code128, Self::Code39, Self::Ean13, Self::Ean8, Self::UpcA];
    pub fn name(self) -> &'static str {
        match self {
            Self::Code128 => "Code 128",
            Self::Code39 => "Code 39",
            Self::Ean13 => "EAN-13",
            Self::Ean8 => "EAN-8",
            Self::UpcA => "UPC-A",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BarcodeBlock {
    pub kind: BarKind,
    pub data: String,
    pub show_text: bool,
    /// Narrow bar width in dots (1 dot = 0.14 mm).
    pub module: u8,
}

impl Default for BarcodeBlock {
    fn default() -> Self {
        Self { kind: BarKind::Code128, data: String::new(), show_text: true, module: 2 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImageBlock {
    pub path: String,
    pub threshold: u8,
    pub dither: bool,
    pub invert: bool,
}

impl Default for ImageBlock {
    fn default() -> Self {
        Self { path: String::new(), threshold: 128, dither: false, invert: false }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Block {
    Text(TextBlock),
    Qr(QrBlock),
    DataMatrix(DataMatrixBlock),
    Barcode(BarcodeBlock),
    Sequence(SequenceBlock),
    Image(ImageBlock),
    Spacer { mm: f32 },
}

impl Block {
    pub fn kind_name(&self) -> &'static str {
        match self {
            Block::Text(_) => "Text",
            Block::Qr(_) => "QR code",
            Block::DataMatrix(_) => "Data Matrix",
            Block::Sequence(_) => "Sequence",
            Block::Barcode(_) => "Barcode",
            Block::Image(_) => "Image",
            Block::Spacer { .. } => "Spacer",
        }
    }

    fn templates(&self) -> Vec<&str> {
        match self {
            Block::Text(t) => vec![&t.text],
            Block::Qr(q) => vec![&q.data],
            Block::DataMatrix(d) => vec![&d.data],
            Block::Sequence(q) => vec![&q.prefix, &q.suffix],
            Block::Barcode(b) => vec![&b.data],
            _ => vec![],
        }
    }
}

/// A label = blocks laid out left to right along the tape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Label {
    pub blocks: Vec<Block>,
    pub gap_mm: f32,
    pub frame: bool,
    pub invert: bool,
    pub fixed_length: bool,
    /// Total label length incl. margins when `fixed_length`.
    pub length_mm: f32,
    pub align: Align,
    /// Spreadsheet whose selected rows fill `{Column}` placeholders.
    pub data: Option<DataSource>,
}

impl Default for Label {
    fn default() -> Self {
        Self {
            blocks: vec![Block::Text(TextBlock { text: "Label".into(), ..Default::default() })],
            gap_mm: 2.0,
            frame: false,
            invert: false,
            fixed_length: false,
            length_mm: 50.0,
            align: Align::Center,
            data: None,
        }
    }
}

impl Label {
    /// True when labels differ from page to page (placeholders or a sequence).
    pub fn uses_vars(&self) -> bool {
        self.sequence().is_some() || self.blocks.iter().flat_map(|b| b.templates()).any(|t| t.contains('{'))
    }
    pub fn sequence(&self) -> Option<&SequenceBlock> {
        self.sequences().next()
    }
    pub fn sequences(&self) -> impl Iterator<Item = &SequenceBlock> {
        self.blocks.iter().filter_map(|b| if let Block::Sequence(q) = b { Some(q) } else { None })
    }
    /// True when a `Text` block references the `index`-th sequence (`{seq}` / `{seq1}` for 0,
    /// `{seq2}` for 1, `{seq3}` for 2, …). In that case the sequence block doesn't render a
    /// duplicate of itself on the label.
    pub fn sequence_in_text(&self, index: usize) -> bool {
        let ph = sequence_placeholder(index);
        self.blocks.iter().any(|b| match b {
            Block::Text(t) => t.text.contains(&ph) || (index == 0 && t.text.contains("{seq1}")),
            _ => false,
        })
    }
    pub fn uses(&self, key: &str) -> bool {
        // `{key}` or `{key:fmt}`, not `{keyword}`.
        let (exact, fmt) = (format!("{{{key}}}"), format!("{{{key}:"));
        self.blocks.iter().flat_map(|b| b.templates()).any(|t| t.contains(&exact) || t.contains(&fmt))
    }
}

/// Placeholder for the `index`-th sequence block: `{seq}`, `{seq2}`, `{seq3}`, …
pub fn sequence_placeholder(index: usize) -> String {
    if index == 0 { "{seq}".into() } else { format!("{{seq{}}}", index + 1) }
}

/// Per-label substitution values.
#[derive(Clone, Debug, Default, PartialEq, Hash)]
pub struct Vars {
    pub n: i64,
    /// Record index: which sequence value / spreadsheet row this label shows.
    pub index: u64,
    /// Values of the label's sequence blocks in order (`{seq}` / `{seq1}`, `{seq2}`, `{seq3}`, …).
    pub seqs: Vec<String>,
    pub row: Option<Arc<Record>>,
}

/// Per-character inline formatting flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CharStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

/// Which inline style channel to query or toggle on a [`TextBlock`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleKind {
    Bold,
    Italic,
    Underline,
}

impl StyleKind {
    pub const ALL: [StyleKind; 3] = [Self::Bold, Self::Italic, Self::Underline];
}

/// Expanded text paired with per-character formatting flags (1:1 with `text.chars()`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyledText {
    pub text: String,
    pub style: Vec<CharStyle>,
}

impl StyledText {
    pub fn uniform(text: String, style: CharStyle) -> Self {
        let n = text.chars().count();
        Self { text, style: vec![style; n] }
    }
}

/// Clamp, sort, and coalesce character spans to `0..max_len`.
pub fn normalize_spans(spans: &mut Vec<(usize, usize)>, max_len: usize) {
    spans.retain_mut(|(s, e)| {
        *s = (*s).min(max_len);
        *e = (*e).min(max_len);
        *s < *e
    });
    spans.sort_unstable();
    let mut out: Vec<(usize, usize)> = Vec::with_capacity(spans.len());
    for (s, e) in spans.drain(..) {
        if let Some(last) = out.last_mut()
            && s <= last.1
        {
            last.1 = last.1.max(e);
        } else {
            out.push((s, e));
        }
    }
    *spans = out;
}

pub fn char_has_style(default_on: bool, spans: &[(usize, usize)], idx: usize) -> bool {
    default_on || spans.iter().any(|&(s, e)| idx >= s && idx < e)
}

/// True if every character in `start..end` has the style enabled.
pub fn is_range_styled(default_on: bool, spans: &[(usize, usize)], start: usize, end: usize) -> bool {
    if start >= end {
        return default_on;
    }
    if default_on {
        return true;
    }
    (start..end).all(|i| spans.iter().any(|&(s, e)| i >= s && i < e))
}

/// Toggle bold, italic, or underline on the character range `[start, end)` of a [`TextBlock`].
pub fn toggle_style_range(t: &mut TextBlock, kind: StyleKind, start: usize, end: usize) {
    let len = t.text.chars().count();
    let (a, b) = (start.min(len), end.min(len));
    if a >= b {
        return;
    }
    let (flag, spans) = t.style_channel_mut(kind);
    if *flag {
        *flag = false;
        *spans = vec![(0, len)];
    }
    normalize_spans(spans, len);
    if is_range_styled(false, spans, a, b) {
        let mut next = Vec::with_capacity(spans.len() + 1);
        for &(s, e) in spans.iter() {
            if e <= a || s >= b {
                next.push((s, e));
            } else {
                if s < a {
                    next.push((s, a));
                }
                if e > b {
                    next.push((b, e));
                }
            }
        }
        *spans = next;
    } else {
        spans.push((a, b));
        normalize_spans(spans, len);
    }
}

/// Keep character-index `spans` aligned after a single-site text edit (`old` -> `new`).
pub fn sync_spans_on_edit(
    old: &str,
    new: &str,
    spans: &mut Vec<(usize, usize)>,
    cursor_hint: Option<usize>,
    insert_on: Option<bool>,
) {
    if old == new {
        return;
    }
    let old_c: Vec<char> = old.chars().collect();
    let new_c: Vec<char> = new.chars().collect();
    let (old_len, new_len) = (old_c.len(), new_c.len());

    let max_pref = old_len.min(new_len).min(cursor_hint.unwrap_or(usize::MAX));
    let mut prefix = 0;
    while prefix < max_pref && old_c[prefix] == new_c[prefix] {
        prefix += 1;
    }
    let max_suf = (old_len - prefix)
        .min(new_len - prefix)
        .min(cursor_hint.map(|c| new_len.saturating_sub(c)).unwrap_or(usize::MAX));
    let mut suffix = 0;
    while suffix < max_suf && old_c[old_len - 1 - suffix] == new_c[new_len - 1 - suffix] {
        suffix += 1;
    }

    let old_end = old_len - suffix;
    let new_end = new_len - suffix;
    let ins_len = new_end - prefix;

    let ins_on = match insert_on {
        Some(b) => b,
        None if ins_len == 0 => false,
        None => {
            if old_end > prefix && is_range_styled(false, spans, prefix, old_end) {
                true
            } else if ins_len == 1 && new_c[prefix] == '\n' && !char_has_style(false, spans, prefix) {
                false
            } else if prefix > 0 && old_c[prefix - 1] != '\n' {
                char_has_style(false, spans, prefix - 1)
            } else {
                false
            }
        }
    };

    let mut next = Vec::with_capacity(spans.len() + 2);
    for &(s, e) in spans.iter() {
        if s < prefix {
            next.push((s, e.min(prefix)));
        }
        if e > old_end {
            next.push((s.max(old_end) - old_end + new_end, e - old_end + new_end));
        }
    }
    if ins_len > 0 && ins_on {
        next.push((prefix, new_end));
    }
    normalize_spans(&mut next, new_len);
    *spans = next;
}

fn resolve_key(key: &str, v: &Vars, now: &chrono::DateTime<chrono::Local>) -> Option<String> {
    match key {
        "n" => Some(v.n.to_string()),
        "date" => Some(now.format("%Y-%m-%d").to_string()),
        "time" => Some(now.format("%H:%M").to_string()),
        "seq" => Some(v.seqs.first().cloned().unwrap_or_default()),
        k if k.starts_with("seq")
            && k.len() > 3
            && !k[3..].starts_with('0')
            && k[3..].bytes().all(|b| b.is_ascii_digit()) =>
        {
            k[3..]
                .parse::<usize>()
                .ok()
                .and_then(|idx| v.seqs.get(idx - 1).cloned())
                .or_else(|| v.row.as_ref().and_then(|r| r.get(k)).map(String::from))
        }
        // Width capped: i64 has at most 20 chars, and a typo must not allocate gigabytes.
        k if k.starts_with("n:") => k[2..]
            .parse::<usize>()
            .ok()
            .filter(|&w| w <= 32)
            .map(|w| format!("{:0w$}", v.n, w = w)),
        k => v.row.as_ref().and_then(|r| r.get(k)).map(String::from),
    }
}

/// Expand `{n}`, `{n:03}`, `{seq}`, `{seq2}`, …, `{date}`, `{time}` and `{Column}` (spreadsheet);
/// unknown keys stay verbatim.
pub fn expand(s: &str, v: &Vars) -> String {
    if !s.contains('{') {
        return s.to_string();
    }
    let now = chrono::Local::now();
    let mut out = String::with_capacity(s.len() + 8);
    let mut rest = s;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let Some(j) = after.find('}') else {
            out.push_str(&rest[i..]);
            return out;
        };
        let key = &after[..j];
        // A stray `{` before a placeholder is literal text.
        if let Some(k) = key.rfind('{') {
            out.push_str(&rest[i..i + 1 + k]);
            rest = &after[k..];
            continue;
        }
        match resolve_key(key, v, &now) {
            Some(r) => out.push_str(&r),
            None => {
                out.push('{');
                out.push_str(key);
                out.push('}');
            }
        }
        rest = &after[j + 1..];
    }
    out.push_str(rest);
    out
}

/// Like [`expand`], while preserving per-character inline bold, italic, and underline spans
/// (including across expanded placeholders — styling `{Col}` or `Col` inside it styles the value).
pub fn expand_styled(t: &TextBlock, v: &Vars) -> StyledText {
    let base = CharStyle { bold: t.bold, italic: t.italic, underline: t.underline };
    let has_inline = (!t.bold && !t.bold_spans.is_empty())
        || (!t.italic && !t.italic_spans.is_empty())
        || (!t.underline && !t.underline_spans.is_empty());
    if !has_inline {
        return StyledText::uniform(expand(&t.text, v), base);
    }
    let char_style = |c: usize| CharStyle {
        bold: char_has_style(t.bold, &t.bold_spans, c),
        italic: char_has_style(t.italic, &t.italic_spans, c),
        underline: char_has_style(t.underline, &t.underline_spans, c),
    };
    let now = chrono::Local::now();
    let s = t.text.as_str();
    let mut text = String::with_capacity(s.len() + 8);
    let mut style = Vec::with_capacity(s.len() + 8);
    let push_lit = |lit: &str, start_c: usize, text: &mut String, style: &mut Vec<CharStyle>| -> usize {
        text.push_str(lit);
        let mut c = start_c;
        for _ in lit.chars() {
            style.push(char_style(c));
            c += 1;
        }
        c
    };
    let mut rest = s;
    let mut pos = 0usize;
    while let Some(i) = rest.find('{') {
        pos = push_lit(&rest[..i], pos, &mut text, &mut style);
        let after = &rest[i + 1..];
        let Some(j) = after.find('}') else {
            let _ = push_lit(&rest[i..], pos, &mut text, &mut style);
            return StyledText { text, style };
        };
        let key = &after[..j];
        if let Some(k) = key.rfind('{') {
            pos = push_lit(&rest[i..i + 1 + k], pos, &mut text, &mut style);
            rest = &after[k..];
            continue;
        }
        let ph_len = 1 + key.chars().count() + 1;
        let ph_end = pos + ph_len;
        match resolve_key(key, v, &now) {
            Some(r) => {
                let ph_style = CharStyle {
                    bold: (pos..ph_end).any(|c| char_has_style(t.bold, &t.bold_spans, c)),
                    italic: (pos..ph_end).any(|c| char_has_style(t.italic, &t.italic_spans, c)),
                    underline: (pos..ph_end).any(|c| char_has_style(t.underline, &t.underline_spans, c)),
                };
                text.push_str(&r);
                style.extend(std::iter::repeat_n(ph_style, r.chars().count()));
            }
            None => {
                let _ = push_lit(&rest[i..i + 1 + j + 1], pos, &mut text, &mut style);
            }
        }
        pos = ph_end;
        rest = &after[j + 1..];
    }
    let _ = push_lit(rest, pos, &mut text, &mut style);
    StyledText { text, style }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_values() {
        let q = SequenceBlock { prefix: "A-".into(), start: 8, step: 2, digits: 3, suffix: "/{n}".into(), ..Default::default() };
        let v = Vars { n: 5, ..Default::default() };
        assert_eq!(q.format(0, &v), "A-008/5");
        assert_eq!(q.format(2, &v), "A-012/5");
        let neg = SequenceBlock { start: -1, digits: 2, ..Default::default() };
        assert_eq!(neg.format(0, &v), "-01");
    }

    #[test]
    fn expands() {
        let row = Record { headers: Arc::new(vec!["Part".into(), "Bin".into()]), values: vec!["R1".into(), "A-12".into()] };
        let v = Vars {
            n: 7,
            seqs: vec!["S-01".into(), "B-02".into(), "C-03".into()],
            row: Some(Arc::new(row)),
            ..Default::default()
        };
        assert_eq!(expand("Box {n:03} / {bin} / {Part} {seq}", &v), "Box 007 / A-12 / R1 S-01");
        assert_eq!(expand("{seq}|{seq1}|{seq2}|{seq3}|{seq4}|{seq0}", &v), "S-01|S-01|B-02|C-03|{seq4}|{seq0}");
        assert_eq!(expand("{n}{x}{", &v), "7{x}{");
        assert_eq!(expand("plain", &v), "plain");
    }

    #[test]
    fn sequence_in_text_tracks_each_sequence() {
        let label = Label {
            blocks: vec![
                Block::Text(TextBlock { text: "A {seq} C {seq3}".into(), ..Default::default() }),
                Block::Qr(QrBlock { data: "{seq2}".into(), ..Default::default() }),
                Block::Sequence(SequenceBlock::default()),
                Block::Sequence(SequenceBlock::default()),
                Block::Sequence(SequenceBlock::default()),
            ],
            ..Default::default()
        };
        assert!(label.sequence_in_text(0));
        assert!(!label.sequence_in_text(1), "QR alone must not hide the sequence block");
        assert!(label.sequence_in_text(2));

        let alias = Label {
            blocks: vec![Block::Text(TextBlock { text: "{seq1}".into(), ..Default::default() })],
            ..Default::default()
        };
        assert!(alias.sequence_in_text(0));
        assert!(!alias.sequence_in_text(1));
        assert_eq!(sequence_placeholder(0), "{seq}");
        assert_eq!(sequence_placeholder(1), "{seq2}");
        assert_eq!(sequence_placeholder(2), "{seq3}");
    }

    #[test]
    fn rotation_is_optional_in_files() {
        let t: TextBlock = serde_json::from_str(r#"{"text": "A", "bold": true, "align": "Left"}"#).unwrap();
        assert_eq!(t.rotation, Rotation::R0);
        assert_eq!(t.wrap, TextWrap::None);
        let l: Label = serde_json::from_str(include_str!("../../examples/asset-tag.ptlabel")).unwrap();
        assert!(matches!(&l.blocks[1], Block::Text(t) if t.rotation == Rotation::R0 && t.wrap == TextWrap::None && t.bold));
        for wrap in [TextWrap::None, TextWrap::Lines(3), TextWrap::MaxWidthMm(35.0)] {
            let r = TextBlock { rotation: Rotation::R270, wrap, ..Default::default() };
            let back: TextBlock = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
            assert_eq!(back, r);
        }
        assert_eq!(Rotation::from_degrees(450), Some(Rotation::R90));
        assert_eq!(Rotation::from_degrees(45), None);
        assert_eq!(Rotation::R270.next(), Rotation::R0);
    }

    #[test]
    fn expand_edge_cases() {
        let v = Vars { n: -5, ..Default::default() };
        assert_eq!(expand("{n:0}|{n:00}|{n:3}|{n}", &v), "-5|-5|-05|-5");
        assert_eq!(expand("{n:99999999999}", &v), "{n:99999999999}");
        assert_eq!(expand("{{n}} {a {n}", &v), "{-5} {a -5");
        assert_eq!(expand("ä{ö}{n}ü{", &v), "ä{ö}-5ü{");
        assert_eq!(expand("}{n", &v), "}{n");
    }

    #[test]
    fn uses_matches_whole_keys() {
        let mk = |t: &str| Label { blocks: vec![Block::Text(TextBlock { text: t.into(), ..Default::default() })], ..Default::default() };
        assert!(mk("{n:03}").uses("n") && mk("{n}").uses("n"));
        assert!(!mk("{name}").uses("n"));
        assert!(!mk("{PartNo}").uses("Part") && mk("{PartNo}").uses("PartNo"));
    }

    #[test]
    fn inline_style_spans_toggle_sync_and_expand() {
        let mut t = TextBlock { text: "Sample A\n2026".into(), ..Default::default() };
        toggle_style_range(&mut t, StyleKind::Bold, 0, 6);
        toggle_style_range(&mut t, StyleKind::Italic, 7, 8);
        toggle_style_range(&mut t, StyleKind::Underline, 0, 8);
        assert_eq!(t.bold_spans, vec![(0, 6)]);
        assert_eq!(t.italic_spans, vec![(7, 8)]);
        assert_eq!(t.underline_spans, vec![(0, 8)]);
        assert!(!t.bold && !t.italic && !t.underline);
        assert!(is_range_styled(t.bold, &t.bold_spans, 0, 6));
        assert!(!is_range_styled(t.bold, &t.bold_spans, 0, 8));
        assert!(is_range_styled(t.italic, &t.italic_spans, 7, 8));
        assert!(is_range_styled(t.underline, &t.underline_spans, 0, 8));

        // Un-styling a sub-range splits cleanly; whole-block style materializes spans when partially unstyled.
        toggle_style_range(&mut t, StyleKind::Bold, 2, 4);
        assert_eq!(t.bold_spans, vec![(0, 2), (4, 6)]);
        let mut all = TextBlock { text: "Hello world".into(), italic: true, underline: true, ..Default::default() };
        toggle_style_range(&mut all, StyleKind::Italic, 6, 11);
        toggle_style_range(&mut all, StyleKind::Underline, 0, 5);
        assert!(!all.italic && !all.underline);
        assert_eq!(all.italic_spans, vec![(0, 6)]);
        assert_eq!(all.underline_spans, vec![(5, 11)]);

        // Sync across insertion, deletion, newline at end, and UTF-8.
        let mut spans = vec![(0, 6)];
        sync_spans_on_edit("Sample A", "Samples A", &mut spans, Some(7), None);
        assert_eq!(spans, vec![(0, 7)]);
        sync_spans_on_edit("Samples A", "Sam A", &mut spans, Some(3), None);
        assert_eq!(spans, vec![(0, 3)]);
        sync_spans_on_edit("Sam A", "Sam A\n", &mut spans, Some(6), None);
        assert_eq!(spans, vec![(0, 3)]);
        let mut title = vec![(0, 5)];
        sync_spans_on_edit("Title", "Title\n", &mut title, Some(6), None);
        sync_spans_on_edit("Title\n", "Title\nsub", &mut title, Some(9), None);
        assert_eq!(title, vec![(0, 5)]);

        // Expanding placeholders preserves independent bold/italic/underline flags.
        let row = Record { headers: Arc::new(vec!["Sample".into(), "Bin".into()]), values: vec!["B16".into(), "A2".into()] };
        let v = Vars { row: Some(Arc::new(row)), ..Default::default() };
        let tb = TextBlock {
            text: "{Sample} {Bin}".into(),
            bold_spans: vec![(1, 7)],
            italic_spans: vec![(9, 14)],
            underline_spans: vec![(0, 8)],
            ..Default::default()
        };
        let styled = expand_styled(&tb, &v);
        assert_eq!(styled.text, "B16 A2");
        let b_u = CharStyle { bold: true, italic: false, underline: true };
        let plain = CharStyle::default();
        let ital = CharStyle { bold: false, italic: true, underline: false };
        assert_eq!(styled.style, vec![b_u, b_u, b_u, plain, ital, ital]);

        // Round-trip serde preserves all inline spans and omits them when empty.
        let json_plain = serde_json::to_string(&TextBlock::default()).unwrap();
        assert!(!json_plain.contains("bold_spans"));
        assert!(!json_plain.contains("italic_spans"));
        assert!(!json_plain.contains("underline_spans"));
        let back: TextBlock = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back, t);
    }
}
