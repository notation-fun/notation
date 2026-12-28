use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;

use notation_model::prelude as model;
use notation_proto::prelude::*;

#[derive(Clone, Debug)]
pub struct SongbookOptions {
    pub title: String,
    pub artist: String,
    pub source: String,
    pub cols: usize,
    pub back_href: Option<String>,
}

impl Default for SongbookOptions {
    fn default() -> Self {
        Self {
            title: "Untitled Song".to_string(),
            artist: String::new(),
            source: String::new(),
            cols: 4,
            back_href: None,
        }
    }
}

/// Exact chromesthesia syllable palette from `tab_viewer::theme::theme_colors::SyllableColors`.
/// Colors belong EXCLUSIVELY to harmony & notes — never to round numbers or UI chrome.
const SYLLABLE_HEX: [&str; 12] = [
    "#EF7071", // 0: Do (Red)
    "#99572C", // 1: Di / Ra
    "#EECB16", // 2: Re (Yellow)
    "#558C7F", // 3: Ri / Me
    "#94D8FF", // 4: Mi (Cyan)
    "#F65EBA", // 5: Fa (Purple/Pink)
    "#992D42", // 6: Fi / Se
    "#F4A963", // 7: So (Orange)
    "#A17C2B", // 8: Si / Le
    "#A3DC5B", // 9: La (Green)
    "#5F785A", // 10: Li / Te
    "#8E99FF", // 11: Ti (Blue)
];

/// Soft ribbon background tints (18–22% visual weight on warm paper).
const SYLLABLE_TINT: [&str; 12] = [
    "rgba(239, 112, 113, 0.17)", // 0: Do
    "rgba(153,  87,  44, 0.16)", // 1: Di / Ra
    "rgba(238, 203,  22, 0.22)", // 2: Re
    "rgba( 85, 140, 127, 0.17)", // 3: Ri / Me
    "rgba(148, 216, 255, 0.26)", // 4: Mi
    "rgba(246,  94, 186, 0.16)", // 5: Fa
    "rgba(153,  45,  66, 0.16)", // 6: Fi / Se
    "rgba(244, 169,  99, 0.22)", // 7: So
    "rgba(161, 124,  43, 0.17)", // 8: Si / Le
    "rgba(163, 220,  91, 0.22)", // 9: La
    "rgba( 95, 120,  90, 0.17)", // 10: Li / Te
    "rgba(142, 153, 255, 0.20)", // 11: Ti
];

/// Darker text-safe shade for chord labels on light paper.
const SYLLABLE_INK: [&str; 12] = [
    "#A92B2D", // 0: Do
    "#7A3F1A", // 1: Di / Ra
    "#8A6E00", // 2: Re
    "#2A5C51", // 3: Ri / Me
    "#186399", // 4: Mi
    "#A61F73", // 5: Fa
    "#7A1D30", // 6: Fi / Se
    "#AD560D", // 7: So
    "#785814", // 8: Si / Le
    "#447314", // 9: La
    "#3E543A", // 10: Li / Te
    "#3E48B8", // 11: Ti
];

fn syllable_idx(s: Syllable) -> usize {
    Semitones::from(s).0.rem_euclid(12) as usize
}

pub(crate) fn syllable_bg(s: Option<Syllable>) -> &'static str {
    match s {
        Some(syl) => SYLLABLE_HEX[syllable_idx(syl)],
        None => "#999999",
    }
}

pub(crate) fn syllable_tint(s: Option<Syllable>) -> &'static str {
    match s {
        Some(syl) => SYLLABLE_TINT[syllable_idx(syl)],
        None => "rgba(140, 130, 120, 0.10)",
    }
}

pub(crate) fn syllable_ink(s: Option<Syllable>) -> &'static str {
    match s {
        Some(syl) => SYLLABLE_INK[syllable_idx(syl)],
        None => "#4A433D",
    }
}

pub(crate) fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub(crate) fn shape_label(entry: &model::LaneEntry) -> String {
    if let Some(m) = entry.prev_as_mark() {
        return ProtoEntry::trim_comments(&m);
    }
    if let SliceBegin::Mark(m) = &entry.props.slice.begin {
        return ProtoEntry::trim_comments(m);
    }
    String::new()
}

fn syllable_num_label(s: Syllable) -> &'static str {
    match s {
        Syllable::Do => "1",
        Syllable::Di => "♯1",
        Syllable::Ra => "♭2",
        Syllable::Re => "2",
        Syllable::Ri => "♯2",
        Syllable::Me => "♭3",
        Syllable::Mi => "3",
        Syllable::Fa => "4",
        Syllable::Fi => "♯4",
        Syllable::Se => "♭5",
        Syllable::So => "5",
        Syllable::Si => "♯5",
        Syllable::Le => "♭6",
        Syllable::La => "6",
        Syllable::Li => "♯6",
        Syllable::Te => "♭7",
        Syllable::Ti => "7",
    }
}

pub(crate) fn format_chord_degree_html(chord: &Chord) -> String {
    let root = syllable_num_label(chord.root);
    let intervals = chord.intervals.get_intervals();
    let has_minor3 = intervals.contains(&Interval::Minor3nd);
    let has_dim5 = intervals.contains(&Interval::Diminished5th);
    let has_min7 = intervals.contains(&Interval::Minor7th);
    let has_maj7 = intervals.contains(&Interval::Major7th);
    let has_maj6 = intervals.contains(&Interval::Major6th);
    let mut qual = String::new();
    if has_minor3 {
        qual.push('m');
    }
    if has_dim5 {
        qual.push('°');
    }
    let ext = if has_maj7 {
        "<sup>M7</sup>"
    } else if has_min7 {
        "<sup>7</sup>"
    } else if has_maj6 {
        "<sup>6</sup>"
    } else {
        ""
    };
    let bass = match chord.bass {
        Some(Interval::Major7th) => "/7",
        Some(Interval::Minor7th) => "/♭7",
        Some(Interval::Perfect5th) => "/5",
        Some(Interval::Perfect4th) => "/4",
        Some(Interval::Major3nd) => "/3",
        Some(Interval::Minor3nd) => "/♭3",
        Some(Interval::Major2nd) => "/2",
        _ => "",
    };
    format!("{root}{qual}{ext}{bass}")
}

/// Render a crisp 6-string guitar chord diagram as inline SVG.
fn render_chord_svg(shape: &HandShape6, accent: &str, ink: &str) -> String {
    let w = 60.0f32;
    let h = 60.0f32;
    let left = 16.0f32;
    let top = 14.0f32;
    let grid_w = 32.0f32;
    let grid_h = 36.0f32;
    let frets_shown = 4usize;
    let dx = grid_w / 5.0;
    let dy = grid_h / (frets_shown as f32);

    let barre = shape.barre();
    let mut min_nonzero = u8::MAX;
    let mut max_fret = 0u8;
    for s in 1..=6u8 {
        if let Some(f) = shape.string_fret(s) {
            if f > 0 && f < min_nonzero {
                min_nonzero = f;
            }
            if f > max_fret {
                max_fret = f;
            }
        }
    }
    let base_fret: u8 = if barre > 0 {
        barre
    } else if max_fret > 4 && min_nonzero != u8::MAX {
        min_nonzero
    } else {
        1
    };

    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg class="chord-svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" xmlns="http://www.w3.org/2000/svg">"#
    );

    if base_fret == 1 && barre == 0 {
        let _ = write!(
            svg,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#2B231D" stroke-width="2.2" stroke-linecap="square"/>"##,
            left, top, left + grid_w, top
        );
    } else {
        let _ = write!(
            svg,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#9C8A7A" stroke-width="1"/>"##,
            left, top, left + grid_w, top
        );
        let _ = write!(
            svg,
            r##"<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="700" fill="{ink}" text-anchor="end">{base_fret}f</text>"##,
            left - 4.0,
            top + dy * 0.85
        );
    }

    for f in 1..=frets_shown {
        let y = top + (f as f32) * dy;
        let _ = write!(
            svg,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#BCAE9F" stroke-width="0.9"/>"##,
            left, y, left + grid_w, y
        );
    }

    for idx in 0..6 {
        let x = left + (idx as f32) * dx;
        let sw = if idx < 2 { 1.1 } else { 0.85 };
        let _ = write!(
            svg,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#7A6A5C" stroke-width="{sw}"/>"##,
            x, top, x, top + grid_h
        );
    }

    let mut barre_span: Option<(usize, usize)> = None;
    if barre > 0 {
        let mut first_idx = None;
        let mut last_idx = None;
        for idx in 0..6usize {
            let string_num = (6 - idx) as u8;
            if shape.string_fret(string_num) == Some(0) {
                if first_idx.is_none() {
                    first_idx = Some(idx);
                }
                last_idx = Some(idx);
            }
        }
        if let (Some(a), Some(b)) = (first_idx, last_idx) {
            if b > a {
                barre_span = Some((a, b));
                let x1 = left + (a as f32) * dx;
                let x2 = left + (b as f32) * dx;
                let y = top + dy * 0.5;
                let bh = 5.0f32;
                let _ = write!(
                    svg,
                    r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="{accent}" stroke="{ink}" stroke-width="0.8"/>"##,
                    x1 - 2.2,
                    y - bh / 2.0,
                    (x2 - x1) + 4.4,
                    bh,
                    bh / 2.0
                );
            }
        }
    }

    let dot_r = 3.1f32;
    let mark_y = top - 4.2;
    for idx in 0..6usize {
        let string_num = (6 - idx) as u8;
        let x = left + (idx as f32) * dx;
        match shape.string_fret(string_num) {
            None => {
                let r = 2.4f32;
                let _ = write!(
                    svg,
                    r##"<path d="M{:.1},{:.1} L{:.1},{:.1} M{:.1},{:.1} L{:.1},{:.1}" stroke="#8C7B6B" stroke-width="1.0" stroke-linecap="round"/>"##,
                    x - r,
                    mark_y - r,
                    x + r,
                    mark_y + r,
                    x + r,
                    mark_y - r,
                    x - r,
                    mark_y + r
                );
            }
            Some(rel_fret) => {
                if barre == 0 && rel_fret == 0 {
                    let _ = write!(
                        svg,
                        r##"<circle cx="{:.1}" cy="{:.1}" r="2.3" fill="none" stroke="#6E5D4F" stroke-width="1.0"/>"##,
                        x, mark_y
                    );
                } else {
                    if barre > 0 && rel_fret == 0 {
                        if let Some((a, b)) = barre_span {
                            if idx >= a && idx <= b {
                                continue;
                            }
                        }
                    }
                    let display_slot = if barre > 0 {
                        rel_fret as usize + 1
                    } else {
                        (rel_fret.saturating_sub(base_fret) + 1) as usize
                    };
                    if display_slot >= 1 && display_slot <= frets_shown {
                        let y = top + ((display_slot as f32) - 0.5) * dy;
                        let _ = write!(
                            svg,
                            r#"<circle cx="{:.1}" cy="{:.1}" r="{dot_r}" fill="{accent}" stroke="{ink}" stroke-width="0.9"/>"#,
                            x, y
                        );
                    }
                }
            }
        }
    }

    svg.push_str("</svg>");
    svg
}

/// Render a compact 6-line SVG TAB strip for a single bar that has `Pick` entries.
fn render_tab_svg(
    bar: &model::TabBar,
    strings_lane: &model::BarLane,
    meta: &TabMeta,
) -> String {
    let w = 220.0f32;
    let h = 66.0f32;
    let pad_l = 10.0f32;
    let pad_r = 10.0f32;
    let top = 8.0f32;
    let line_gap = 10.0f32;
    let inner_w = w - pad_l - pad_r;
    let bar_units = bar.bar_units().0.max(0.001);

    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg class="tab-svg" viewBox="0 0 {w} {h}" preserveAspectRatio="none" xmlns="http://www.w3.org/2000/svg">"#
    );

    let beats = meta.signature.bar_beats.max(1) as usize;
    for b in 1..beats {
        let bx = pad_l + (b as f32 / beats as f32) * inner_w;
        let _ = write!(
            svg,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#ECE2D7" stroke-width="0.8" stroke-dasharray="2,2"/>"##,
            bx,
            top,
            bx,
            top + 5.0 * line_gap
        );
    }

    for s in 0..6 {
        let y = top + (s as f32) * line_gap;
        let sw = if s >= 3 { 1.0 } else { 0.75 };
        let _ = write!(
            svg,
            r##"<line x1="0" y1="{:.1}" x2="{w}" y2="{:.1}" stroke="#C9B7A5" stroke-width="{sw}"/>"##,
            y, y
        );
    }

    for entry in &strings_lane.entries {
        if let Some(pick) = entry
            .proto()
            .as_fretted6()
            .and_then(|fe| fe.as_pick())
        {
            let notes = pick.get_notes();
            if notes.is_empty() {
                continue;
            }
            let frac = (entry.props.in_bar_pos.0 / bar_units).clamp(0.0, 0.96);
            let x = pad_l + frac * inner_w;
            let fb_shape = bar.get_fretted_shape6(entry);

            if notes.len() >= 2 {
                let min_s = notes.iter().map(|n| n.string).min().unwrap_or(1).clamp(1, 6);
                let max_s = notes.iter().map(|n| n.string).max().unwrap_or(6).clamp(1, 6);
                let y1 = top + ((min_s - 1) as f32) * line_gap;
                let y2 = top + ((max_s - 1) as f32) * line_gap;
                let _ = write!(
                    svg,
                    r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#B89F8A" stroke-width="1.0"/>"##,
                    x, y1, x, y2
                );
            }

            for pn in notes {
                if pn.string < 1 || pn.string > 6 {
                    continue;
                }
                let y = top + ((pn.string - 1) as f32) * line_gap;
                let (fret_str, syl) = if let Some((fb, shape)) = fb_shape {
                    match fb.shape_pick_fret_note(&meta.scale, &meta.key, &shape, pn) {
                        Some((fret, note)) => (fret.to_string(), Some(note.syllable)),
                        None => (
                            pn.fret.map(|f| f.to_string()).unwrap_or_else(|| "x".to_string()),
                            None,
                        ),
                    }
                } else {
                    (
                        pn.fret.map(|f| f.to_string()).unwrap_or_else(|| "x".to_string()),
                        None,
                    )
                };
                let bg = syllable_bg(syl);
                let ink = syllable_ink(syl);
                let pill_w = if fret_str.len() > 1 { 13.5 } else { 10.5 };
                let _ = write!(
                    svg,
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="9.6" rx="3" fill="{bg}" fill-opacity="0.30" stroke="{ink}" stroke-width="0.7"/>"#,
                    x - pill_w / 2.0,
                    y - 4.8,
                    pill_w
                );
                let _ = write!(
                    svg,
                    r##"<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="700" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" fill="#1E1915" text-anchor="middle">{fret_str}</text>"##,
                    x,
                    y + 2.9
                );
            }
        }
    }

    svg.push_str("</svg>");
    svg
}

struct PaletteChord {
    label: String,
    shape: HandShape6,
    syllable: Option<Syllable>,
    degree: String,
}

#[derive(Clone, PartialEq, Eq)]
struct ChordSlotData {
    label: String,
    degree_html: String,
    syllable: Option<Syllable>,
    dur_key: i32,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct LyricTokenData {
    pub text: Option<String>,
    pub dur_key: i32,
}

#[derive(Clone)]
struct FormStep {
    ordinal: usize,
    section_id: String,
    section_kind: SectionKind,
    round: usize,
    total_rounds: usize,
}

fn friendly_kind_name<'a>(id: &'a str, kind: &SectionKind) -> &'a str {
    match kind {
        SectionKind::Intro => "Intro",
        SectionKind::Verse => "Verse",
        SectionKind::PreChorus => "Pre-Chorus",
        SectionKind::Chorus => "Chorus",
        SectionKind::Bridge => "Bridge",
        SectionKind::Outro => "Outro",
        _ => id,
    }
}

fn friendly_section_name(id: &str, kind: &SectionKind) -> String {
    let base = friendly_kind_name(id, kind);
    let norm = |s: &str| s.replace(['_', '-', ' '], "").to_lowercase();
    if norm(id) == norm(base) {
        base.to_string()
    } else {
        format!("{} ({})", base, id)
    }
}

fn extract_chords(bar: &model::TabBar) -> Vec<ChordSlotData> {
    let mut out = Vec::new();
    if let Some(shapes_lane) = bar.get_lane_of_kind(model::LaneKind::Shapes, None) {
        for entry in &shapes_lane.entries {
            if entry
                .proto()
                .as_fretted6()
                .and_then(|fe| fe.as_shape())
                .is_some()
            {
                let dur = Units::from(entry.proto().duration()).0.max(0.05);
                let label = shape_label(entry);
                let chord = bar.get_chord_of_entry(entry);
                let syl = chord.map(|c| c.root);
                let degree_html = chord
                    .map(|c| format_chord_degree_html(&c))
                    .unwrap_or_default();
                out.push(ChordSlotData {
                    label,
                    degree_html,
                    syllable: syl,
                    dur_key: (dur * 1000.0).round() as i32,
                });
            }
        }
    } else if let Some(chord_lane) = bar.get_lane_of_kind(model::LaneKind::Chord, None) {
        for entry in &chord_lane.entries {
            if let Some(chord) = entry.proto().as_core().and_then(|c| c.as_chord()) {
                let dur = Units::from(entry.proto().duration()).0.max(0.05);
                let degree_html = format_chord_degree_html(chord);
                out.push(ChordSlotData {
                    label: String::new(),
                    degree_html,
                    syllable: Some(chord.root),
                    dur_key: (dur * 1000.0).round() as i32,
                });
            }
        }
    }
    out
}

pub(crate) fn extract_lyrics(bar: &model::TabBar) -> Vec<LyricTokenData> {
    let mut out = Vec::new();
    if let Some(lyrics_lane) = bar.get_lane_of_kind(model::LaneKind::Lyrics, None) {
        for entry in &lyrics_lane.entries {
            let dur = Units::from(entry.proto().duration()).0;
            if dur <= 0.0001 {
                continue;
            }
            let text = match entry.proto() {
                ProtoEntry::Lyric(LyricEntry::Word(word, _)) if !word.text.is_empty() => {
                    Some(word.text.clone())
                }
                _ => None,
            };
            out.push(LyricTokenData {
                text,
                dur_key: (dur * 1000.0).round() as i32,
            });
        }
    }
    out
}

/// Join lyric tokens into natural readable text (respecting hyphenated English syllables and CJK).
pub(crate) fn join_lyrics_natural(tokens: &[LyricTokenData]) -> String {
    let mut out = String::new();
    let mut prev_hyphen = false;
    let mut prev_cjk = false;
    for tok in tokens {
        let Some(ref word) = tok.text else { continue };
        let is_cjk = word.chars().next().map(|c| c as u32 > 0x2E7F).unwrap_or(false);
        if !out.is_empty() && !prev_hyphen && !(prev_cjk && is_cjk) {
            out.push(' ');
        }
        if let Some(stripped) = word.strip_suffix('-') {
            out.push_str(stripped);
            prev_hyphen = true;
        } else {
            out.push_str(word);
            prev_hyphen = false;
        }
        prev_cjk = is_cjk;
    }
    out
}

/// Render a single harmonic ribbon cell (chromesthesia-colored strip with chord name + degree).
fn render_ribbon_segments(slots: &[ChordSlotData], compact_deg: bool) -> String {
    let mut s = String::new();
    for slot in slots {
        let dur = (slot.dur_key as f32) / 1000.0;
        let accent = syllable_bg(slot.syllable);
        let tint = syllable_tint(slot.syllable);
        let ink = syllable_ink(slot.syllable);
        let name_html = if slot.label.is_empty() {
            slot.degree_html.clone()
        } else {
            escape_html(&slot.label)
        };
        let deg_span = if !compact_deg && !slot.label.is_empty() && !slot.degree_html.is_empty() {
            format!(r#"<span class="rib-deg">{}</span>"#, slot.degree_html)
        } else {
            String::new()
        };
        let _ = write!(
            s,
            r#"<div class="rib-seg" style="flex:{dur:.4} 1 0;background:{tint};border-top-color:{accent};color:{ink}"><span class="rib-name">{name_html}</span>{deg_span}</div>"#
        );
    }
    s
}

fn render_lyric_flex(tokens: &[LyricTokenData]) -> String {
    let mut s = String::new();
    for tok in tokens {
        let dur = (tok.dur_key as f32) / 1000.0;
        match &tok.text {
            Some(word) => {
                let _ = write!(
                    s,
                    r#"<span class="l-word" style="flex:{dur:.4} 0 auto">{}</span>"#,
                    escape_html(word)
                );
            }
            None => {
                let _ = write!(s, r#"<span class="l-rest" style="flex:{dur:.4} 1 0"></span>"#);
            }
        }
    }
    s
}

/// Render the 3-concept static + interactive Songbook HTML document.
pub fn render_songbook_html(tab: &Tab, opts: &SongbookOptions) -> anyhow::Result<String> {
    let model_tab = model::Tab::try_parse_arc(tab.clone(), false, None)
        .map_err(|e| anyhow::anyhow!("Tab::try_parse_arc failed: {}", e))?;

    let meta = &model_tab.meta;
    let capo = model_tab
        .get_track_of_kind(TrackKind::Guitar)
        .and_then(|t| t.get_fretboard6())
        .map(|f| f.capo)
        .unwrap_or(0);

    let mut section_totals: HashMap<String, usize> = HashMap::new();
    for s in &tab.form.sections {
        *section_totals.entry(s.clone()).or_insert(0) += 1;
    }

    // Build Form steps & unrolled section groups
    let mut form_steps: Vec<FormStep> = Vec::new();
    let mut unrolled_groups: Vec<(FormStep, Vec<Arc<model::TabBar>>)> = Vec::new();
    {
        let mut i = 0;
        while i < model_tab.bars.len() {
            let ord = model_tab.bars[i].props.section_ordinal;
            let start = i;
            while i < model_tab.bars.len() && model_tab.bars[i].props.section_ordinal == ord {
                i += 1;
            }
            let bars: Vec<Arc<model::TabBar>> = model_tab.bars[start..i].to_vec();
            let fb = &bars[0];
            let total_rounds = *section_totals.get(&fb.section.id).unwrap_or(&1);
            let step = FormStep {
                ordinal: ord,
                section_id: fb.section.id.clone(),
                section_kind: fb.section.kind.clone(),
                round: fb.props.section_round,
                total_rounds,
            };
            form_steps.push(step.clone());
            unrolled_groups.push((step, bars));
        }
    }

    // Unique sections in first-appearance order
    let mut unique_section_ids: Vec<String> = Vec::new();
    let mut section_rounds_bars: HashMap<String, Vec<(usize, Vec<Arc<model::TabBar>>)>> =
        HashMap::new();
    for (step, bars) in &unrolled_groups {
        if !section_rounds_bars.contains_key(&step.section_id) {
            unique_section_ids.push(step.section_id.clone());
        }
        section_rounds_bars
            .entry(step.section_id.clone())
            .or_default()
            .push((step.round, bars.clone()));
    }

    // Unique chord palette (hidden by default behind toggle!)
    let mut palette: Vec<PaletteChord> = Vec::new();
    for bar in &model_tab.bars {
        if let Some(shapes_lane) = bar.get_lane_of_kind(model::LaneKind::Shapes, None) {
            for entry in &shapes_lane.entries {
                if let Some(shape) = entry.proto().as_fretted6().and_then(|fe| fe.as_shape()) {
                    let label = shape_label(entry);
                    if !palette.iter().any(|p| p.label == label && p.shape == *shape) {
                        let chord = bar.get_chord_of_entry(entry);
                        let syl = chord.map(|c| c.root);
                        let degree = chord
                            .map(|c| format_chord_degree_html(&c))
                            .unwrap_or_default();
                        palette.push(PaletteChord {
                            label,
                            shape: *shape,
                            syllable: syl,
                            degree,
                        });
                    }
                }
            }
        }
    }

    let has_any_tab = model_tab
        .bars
        .iter()
        .any(|b| b.get_lane_of_kind(model::LaneKind::Strings, None).is_some());

    let cols = opts.cols.max(1);
    let title_esc = escape_html(&opts.title);
    let artist_esc = escape_html(&opts.artist);
    let source_esc = escape_html(&opts.source);
    let key_str = format!("{} {}", meta.key, meta.scale);
    let sig_str = format!("{}", meta.signature);
    let tempo_str = format!("{:?}", meta.tempo)
        .replace("Bpm(", "")
        .replace(')', " BPM");

    let mut html = String::with_capacity(96 * 1024);
    let _ = write!(
        html,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>{title_esc}{artist_title}</title>
<style>
  :root {{
    --paper: #FCF9F4;
    --surface: #FFFFFF;
    --hairline: rgba(90, 72, 56, 0.14);
    --hairline-strong: rgba(90, 72, 56, 0.28);
    --ink: #201B17;
    --muted: #7C6E62;
    --quiet: #A6988B;
    --cols: {cols};
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    padding: 18px 24px 36px;
    background: var(--paper);
    color: var(--ink);
    font-family: -apple-system, BlinkMacSystemFont, "PingFang SC", "Noto Sans SC", "Segoe UI", Roboto, sans-serif;
    line-height: 1.35;
  }}
  .sheet {{
    max-width: 1120px;
    margin: 0 auto;
    transition: max-width 0.15s ease;
  }}
  body[data-view="hybrid"] .sheet {{
    max-width: 1320px;
  }}

  /* Header */
  .header {{
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 6px 16px;
    padding-bottom: 10px;
    border-bottom: 1.5px solid var(--hairline-strong);
    margin-bottom: 10px;
  }}
  .title-block h1 {{
    margin: 0;
    font-size: 22px;
    font-weight: 800;
    letter-spacing: -0.02em;
    display: inline;
  }}
  .back-link {{
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-right: 10px;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--hairline-strong);
    background: #FFFFFF;
    color: var(--muted);
    text-decoration: none;
    font-size: 11.5px;
    font-weight: 700;
    vertical-align: 2px;
    transition: color 0.12s ease, border-color 0.12s ease;
  }}
  .back-link:hover {{
    color: var(--ink);
    border-color: var(--ink);
  }}
  .artist {{
    margin-left: 10px;
    font-size: 14px;
    font-weight: 500;
    color: var(--muted);
  }}
  .source {{
    font-size: 11px;
    color: var(--quiet);
    margin-top: 2px;
  }}
  .meta-row {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    color: var(--muted);
    font-weight: 600;
  }}
  .meta-capo-on {{
    color: var(--ink);
    background: #EFE5D8;
    padding: 1px 7px;
    border-radius: 999px;
  }}

  /* Top Mode & Controls Bar (strictly monochrome so colors stay pure for harmony!) */
  .controls {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 12px;
    margin-bottom: 10px;
  }}
  .mode-tabs {{
    display: inline-flex;
    background: #EFE9E1;
    padding: 3px;
    border-radius: 8px;
    gap: 2px;
  }}
  .mode-tab {{
    appearance: none;
    border: none;
    background: transparent;
    padding: 5px 12px;
    border-radius: 6px;
    font-size: 12.5px;
    font-weight: 700;
    color: var(--muted);
    cursor: pointer;
    transition: all 0.12s ease;
  }}
  .mode-tab:hover {{ color: var(--ink); }}
  .mode-tab.active {{
    background: #FFFFFF;
    color: var(--ink);
    box-shadow: 0 1px 3px rgba(0,0,0,0.09);
  }}
  .util-btns {{
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }}
  .util-btn {{
    appearance: none;
    background: #FFFFFF;
    border: 1px solid var(--hairline-strong);
    border-radius: 6px;
    padding: 4px 10px;
    font-size: 12px;
    font-weight: 600;
    color: var(--ink);
    cursor: pointer;
  }}
  .util-btn:hover {{ background: #F5EFE7; }}
  .util-btn.active {{
    background: #2C2520;
    color: #FCF9F4;
    border-color: #2C2520;
  }}

  /* Quiet Monochrome Form Roadmap (always at top) */
  .form-strip {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 5px;
    padding: 6px 0 9px;
    border-bottom: 1px solid var(--hairline);
    margin-bottom: 12px;
  }}
  .form-kicker {{
    font-size: 10.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--quiet);
    margin-right: 6px;
  }}
  .form-pill {{
    appearance: none;
    background: transparent;
    border: 1px solid var(--hairline);
    border-radius: 5px;
    padding: 2px 8px;
    font-size: 12px;
    font-weight: 600;
    color: var(--muted);
    cursor: pointer;
    transition: all 0.12s ease;
  }}
  .form-pill:hover {{
    border-color: var(--hairline-strong);
    color: var(--ink);
    background: rgba(255,255,255,0.7);
  }}
  .form-pill.active {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}
  .form-pill .p-num {{
    font-size: 10.5px;
    opacity: 0.7;
    margin-left: 3px;
  }}
  .form-sep {{
    color: #C7B9AC;
    font-size: 11px;
    user-select: none;
  }}
  .form-stepper {{
    margin-left: auto;
    display: inline-flex;
    gap: 4px;
  }}
  .form-stepper button {{
    appearance: none;
    background: transparent;
    border: 1px solid var(--hairline-strong);
    border-radius: 5px;
    padding: 2px 7px;
    font-size: 11px;
    font-weight: 700;
    color: var(--muted);
    cursor: pointer;
  }}
  .form-stepper button:hover {{ color: var(--ink); background: #FFFFFF; }}

  /* Collapsible Chord Chart (HIDDEN BY DEFAULT!) */
  .palette {{
    display: none;
    flex-wrap: wrap;
    gap: 6px;
    padding: 8px 10px;
    background: #FFFFFF;
    border: 1px solid var(--hairline);
    border-radius: 8px;
    margin-bottom: 14px;
  }}
  body.show-chords .palette {{ display: flex; }}
  .palette-item {{
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 4px 5px 2px;
    min-width: 62px;
  }}
  .palette-head {{
    display: flex;
    align-items: baseline;
    gap: 4px;
  }}
  .palette-name {{ font-size: 12.5px; font-weight: 800; }}
  .palette-deg {{ font-size: 10px; color: var(--muted); font-weight: 600; }}

  /* View visibility */
  .view-panel {{ display: none; }}
  body[data-view="hybrid"] .view-hybrid {{ display: block; }}
  body[data-view="ribbons"] .view-ribbons {{ display: block; }}
  body[data-view="deck"] .view-deck {{ display: block; }}
  body[data-view="skeleton"] .view-skeleton {{ display: block; }}

  /* Shared Harmonic Ribbon Styling (pure chromesthesia color language!) */
  .rib-bar {{
    display: flex;
    flex-direction: column;
    min-width: 0;
    border-right: 1px solid var(--hairline);
  }}
  .rib-bar:last-child {{ border-right: none; }}
  .rib-row {{
    display: flex;
    flex: 1;
    width: 100%;
    min-height: 25px;
  }}
  .rib-seg {{
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 3px 7px 2px;
    border-top: 3px solid;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }}
  .rib-name {{
    font-size: 13px;
    font-weight: 800;
    letter-spacing: -0.01em;
  }}
  .rib-deg {{
    font-size: 10px;
    font-weight: 600;
    opacity: 0.65;
  }}
  .tab-svg {{
    display: block;
    width: 100%;
    height: 60px;
  }}
  body.hide-tabs .tab-strip,
  body.hide-tabs .riff-card {{ display: none !important; }}

  /* =========================================================
     VIEW A: FLOWING HARMONIC RIBBONS (Clean 2D / Print)
     ========================================================= */
  .rib-section {{
    margin-bottom: 18px;
    break-inside: avoid;
  }}
  .rib-section.focused {{
    background: rgba(255, 255, 255, 0.7);
    border-radius: 8px;
    padding: 8px 10px;
    margin-left: -10px;
    margin-right: -10px;
    box-shadow: 0 0 0 1.5px var(--hairline-strong);
  }}
  .sec-heading {{
    display: flex;
    align-items: baseline;
    gap: 8px;
    margin-bottom: 6px;
  }}
  .sec-heading h2 {{
    margin: 0;
    font-size: 11.5px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.09em;
    color: var(--muted);
  }}
  .sec-meta {{
    font-size: 11px;
    color: var(--quiet);
    font-weight: 600;
  }}
  .phrase {{
    margin-bottom: 10px;
    break-inside: avoid;
  }}
  .phrase-grid-row {{
    display: grid;
    grid-template-columns: 20px repeat(var(--cols), minmax(0, 1fr));
    align-items: stretch;
  }}
  .gutter {{
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding-right: 7px;
    font-size: 10.5px;
    font-weight: 700;
    color: var(--quiet);
    user-select: none;
  }}
  .phrase-ribbon {{
    border-radius: 5px;
    overflow: hidden;
    background: #FFFFFF;
    border-bottom: 1px solid var(--hairline);
  }}
  .rib-var-stack {{
    display: flex;
    flex-direction: column;
    width: 100%;
  }}
  .rib-var-line {{
    display: flex;
    align-items: stretch;
    width: 100%;
  }}
  .rib-var-line + .rib-var-line {{
    border-top: 1px dashed rgba(90, 72, 56, 0.22);
  }}
  .rib-var-tag {{
    font-size: 9px;
    font-weight: 700;
    color: var(--muted);
    background: rgba(255,255,255,0.75);
    padding: 0 3px;
    display: inline-flex;
    align-items: center;
  }}
  .tab-strip {{
    background: #FFFFFF;
    border-bottom: 1px solid var(--hairline);
  }}
  .tab-cell {{
    border-right: 1px solid var(--hairline);
    padding: 2px 3px;
  }}
  .tab-cell:last-child {{ border-right: none; }}
  .lyric-band {{
    padding: 3px 0 2px;
  }}
  .lyric-band + .lyric-band {{
    border-top: 1px dotted rgba(90, 72, 56, 0.12);
  }}
  .lyric-band.dimmed {{ opacity: 0.22; }}
  .lyric-cell {{
    display: flex;
    align-items: baseline;
    padding: 0 7px;
    border-right: 1px solid rgba(90, 72, 56, 0.08);
    min-width: 0;
    gap: 1px;
  }}
  .lyric-cell:last-child {{ border-right: none; }}
  .l-word {{
    font-size: 13.5px;
    font-weight: 450;
    color: var(--ink);
    white-space: nowrap;
    min-width: fit-content;
    padding-right: 2px;
  }}
  .l-rest {{ min-width: 0; }}
  .volta-phrase {{
    margin-top: 6px;
    padding-top: 4px;
    border-top: 1.5px solid var(--hairline-strong);
    position: relative;
  }}
  .volta-label {{
    font-size: 10px;
    font-weight: 800;
    color: var(--muted);
    margin-bottom: 3px;
    padding-left: 20px;
    letter-spacing: 0.04em;
  }}

  /* =========================================================
     VIEW B: LAYERED Z-DECK (3rd Dimension — Interactive Stack)
     ========================================================= */
  .deck-toolbar {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
    font-size: 12px;
    color: var(--muted);
  }}
  .deck-section {{
    margin-bottom: 22px;
    position: relative;
  }}
  .deck-header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }}
  .deck-title-group {{
    display: flex;
    align-items: baseline;
    gap: 8px;
  }}
  .deck-title-group h2 {{
    margin: 0;
    font-size: 12px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.09em;
    color: var(--muted);
  }}
  .deck-tabs {{
    display: inline-flex;
    gap: 4px;
  }}
  .deck-layer-btn {{
    appearance: none;
    background: transparent;
    border: 1px solid var(--hairline);
    border-radius: 5px;
    padding: 2px 9px;
    font-size: 11.5px;
    font-weight: 700;
    color: var(--muted);
    cursor: pointer;
  }}
  .deck-layer-btn:hover {{ color: var(--ink); border-color: var(--hairline-strong); }}
  .deck-layer-btn.active {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}

  /* The physical Z-stack container */
  .deck-stage {{
    position: relative;
    perspective: 1100px;
  }}
  .deck-stage.multi-layer {{
    padding-right: 16px;
    padding-bottom: 12px;
  }}
  /* Peeking back sheets behind the active card */
  .deck-peek {{
    position: absolute;
    inset: 0;
    border-radius: 10px;
    background: #F4EFE8;
    border: 1px solid var(--hairline-strong);
    cursor: pointer;
    transition: transform 0.22s ease, opacity 0.22s ease;
  }}
  .deck-peek.depth-1 {{
    transform: translate(7px, 6px);
    z-index: 1;
    background: #F7F3EC;
  }}
  .deck-peek.depth-2 {{
    transform: translate(14px, 12px);
    z-index: 0;
    background: #EFE9E0;
  }}
  .deck-peek:hover {{
    background: #FFFFFF;
  }}
  .deck-card {{
    position: relative;
    z-index: 5;
    background: #FFFFFF;
    border: 1px solid var(--hairline-strong);
    border-radius: 10px;
    padding: 10px 12px 12px;
    box-shadow: 0 4px 16px rgba(40, 28, 18, 0.07);
    transition: transform 0.22s ease, box-shadow 0.22s ease;
  }}
  .deck-section.focused .deck-card {{
    box-shadow: 0 6px 24px rgba(40, 28, 18, 0.14), 0 0 0 1.5px #26201C;
  }}
  .deck-layer-pane {{ display: none; }}
  .deck-layer-pane.active {{ display: block; }}
  /* 3D Fan-Out mode: show all layers cascaded in depth! */
  body.deck-fanout .deck-peek {{ display: none; }}
  body.deck-fanout .deck-stage.multi-layer {{ padding: 0; }}
  body.deck-fanout .deck-card {{
    background: transparent;
    border: none;
    box-shadow: none;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }}
  body.deck-fanout .deck-layer-pane {{
    display: block !important;
    background: #FFFFFF;
    border: 1px solid var(--hairline-strong);
    border-radius: 10px;
    padding: 10px 12px;
    box-shadow: 0 3px 12px rgba(40, 28, 18, 0.06);
    transform: rotateX(2deg);
    transform-origin: top center;
  }}
  body.deck-fanout .deck-layer-pane.active {{
    border-color: #26201C;
    transform: none;
  }}
  .fanout-badge {{
    display: none;
    font-size: 10.5px;
    font-weight: 800;
    color: var(--muted);
    margin-bottom: 5px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }}
  body.deck-fanout .fanout-badge {{ display: block; }}
  .deck-phrase {{
    margin-bottom: 8px;
  }}
  .deck-phrase:last-child {{ margin-bottom: 0; }}
  .deck-phrase-grid {{
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
  }}
  .deck-flow-footer {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 8px;
    padding-top: 6px;
    border-top: 1px dashed var(--hairline);
    font-size: 11px;
    color: var(--quiet);
  }}
  .deck-step-meta {{
    font-weight: 600;
  }}
  .deck-next-btn {{
    appearance: none;
    background: #F5EFE6;
    border: 1px solid var(--hairline-strong);
    border-radius: 999px;
    padding: 2px 10px;
    font-size: 11.5px;
    font-weight: 700;
    color: var(--ink);
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease;
  }}
  .deck-next-btn:hover {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}
  .deck-end-badge {{
    font-size: 11px;
    font-weight: 700;
    color: var(--muted);
    letter-spacing: 0.04em;
  }}

  /* =========================================================
     VIEW C: HARMONIC SKELETON + AIRY STANZAS (Pattern-First)
     ========================================================= */
  .skel-layout {{
    display: grid;
    grid-template-columns: minmax(290px, 38%) 1fr;
    gap: 24px;
    align-items: start;
  }}
  .skel-rail {{
    position: sticky;
    top: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }}
  .skel-card {{
    background: #FFFFFF;
    border: 1px solid var(--hairline);
    border-radius: 8px;
    padding: 10px 12px;
    transition: box-shadow 0.15s ease, border-color 0.15s ease;
  }}
  .skel-card.hl {{
    border-color: #26201C;
    box-shadow: 0 3px 12px rgba(40, 28, 18, 0.10);
  }}
  .skel-card-head {{
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin-bottom: 6px;
  }}
  .skel-tag {{
    font-size: 11px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--ink);
  }}
  .skel-bars-meta {{
    font-size: 10.5px;
    color: var(--quiet);
    font-weight: 600;
  }}
  .skel-prog-row {{
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    border-radius: 4px;
    overflow: hidden;
    margin-bottom: 4px;
  }}
  .skel-prog-row:last-child {{ margin-bottom: 0; }}
  .skel-prog-row .rib-seg {{
    padding: 3px 5px 2px;
  }}
  .skel-prog-row .rib-name {{ font-size: 11.5px; }}
  .skel-var-note {{
    font-size: 10.5px;
    color: var(--muted);
    margin-top: 4px;
  }}
  .riff-card {{
    margin-top: 6px;
    padding-top: 6px;
    border-top: 1px solid var(--hairline);
  }}
  .riff-grid {{
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px;
  }}
  .stanzas-col {{
    display: flex;
    flex-direction: column;
    gap: 16px;
  }}
  .stanza {{
    padding: 4px 10px 6px 14px;
    border-left: 2px solid var(--hairline);
    transition: border-color 0.15s ease, background 0.15s ease;
    border-radius: 0 6px 6px 0;
  }}
  .stanza:hover,
  .stanza.focused {{
    border-left-color: #26201C;
    background: rgba(255, 255, 255, 0.72);
  }}
  .stanza-head {{
    display: flex;
    align-items: baseline;
    gap: 8px;
    margin-bottom: 6px;
  }}
  .stanza-title {{
    font-size: 11px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--muted);
  }}
  .stanza-lines {{
    display: flex;
    flex-direction: column;
    gap: 8px;
  }}
  .stanza-line {{
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 4px 10px;
  }}
  .stanza-chunk {{
    display: inline-flex;
    flex-direction: column;
    align-items: flex-start;
  }}
  .inline-chords {{
    display: inline-flex;
    gap: 4px;
    margin-bottom: 1px;
  }}
  .ic-chip {{
    font-size: 11px;
    font-weight: 800;
    padding: 0 5px;
    border-radius: 3px;
    line-height: 1.45;
  }}
  .stanza-words {{
    font-size: 14.5px;
    color: var(--ink);
    letter-spacing: 0.01em;
  }}

  /* =========================================================
     VIEW D: RIBBON SKELETON (LEFT) + LAYERED Z-DECK (RIGHT)
     ========================================================= */
  .hybrid-layout {{
    display: grid;
    grid-template-columns: minmax(235px, 26%) 1fr;
    gap: 18px;
    align-items: start;
  }}
  .hybrid-rail {{
    position: sticky;
    top: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: calc(100vh - 24px);
    overflow-y: auto;
    padding-right: 2px;
  }}
  .hybrid-rail-head {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 10.5px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--quiet);
    padding: 0 2px;
  }}
  .hskel-card {{
    background: #FFFFFF;
    border: 1px solid var(--hairline);
    border-radius: 8px;
    padding: 8px 10px 9px;
    cursor: pointer;
    transition: border-color 0.14s ease, box-shadow 0.14s ease;
  }}
  .hskel-card:hover {{
    border-color: var(--hairline-strong);
  }}
  .hskel-card.hl {{
    border-color: #26201C;
    box-shadow: 0 3px 12px rgba(40, 28, 18, 0.10);
  }}
  .hskel-card-head {{
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin-bottom: 5px;
  }}
  .hskel-phrase {{
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    border-radius: 4px;
    overflow: hidden;
    background: #FFFFFF;
    border: 1px solid var(--hairline);
    margin-bottom: 4px;
  }}
  .hskel-phrase:last-child {{ margin-bottom: 0; }}
  .hskel-phrase .rib-row {{ min-height: 21px; }}
  .hskel-phrase .rib-seg {{ padding: 2px 4px 2px; gap: 3px; }}
  .hskel-phrase .rib-name {{ font-size: 11px; }}
  .hskel-phrase .rib-var-line .rib-name {{ font-size: 9.8px; letter-spacing: -0.02em; }}
  .hskel-phrase .rib-var-line .rib-seg {{ padding: 2px 2.5px; }}
  .hskel-phrase .rib-var-line {{ cursor: pointer; transition: opacity 0.14s ease; }}
  .hskel-phrase .rib-var-line:hover {{ filter: brightness(0.95); }}
  .hskel-phrase .rib-var-line.dimmed {{ opacity: 0.34; }}
  .hskel-phrase .rib-var-line.active-var .rib-var-tag {{
    background: #26201C;
    color: #FCF9F4;
    border-radius: 2px;
  }}
  .hskel-phrase .rib-var-tag {{ font-size: 8.5px; padding: 0 2.5px; }}
  .hskel-volta {{
    margin-top: 4px;
    padding-top: 3px;
    border-top: 1px dashed var(--hairline-strong);
    transition: opacity 0.14s ease;
  }}
  .hskel-volta.dimmed {{ opacity: 0.36; }}
  .hskel-order {{
    font-size: 9.5px;
    font-weight: 700;
    color: var(--quiet);
    margin-left: 5px;
    letter-spacing: 0.02em;
  }}

  /* Stand Mode (distraction-free play-along) */
  body.stand-mode {{
    padding: 10px 18px 24px;
  }}
  body.stand-mode .controls,
  body.stand-mode .deck-toolbar,
  body.stand-mode .source,
  body.stand-mode .footer {{
    display: none !important;
  }}
  body.stand-mode .header {{
    padding-bottom: 6px;
    margin-bottom: 6px;
  }}
  .stand-exit-btn {{
    display: none;
    position: fixed;
    right: 14px;
    bottom: 14px;
    z-index: 50;
    appearance: none;
    background: rgba(38, 32, 28, 0.88);
    color: #FCF9F4;
    border: none;
    border-radius: 999px;
    padding: 6px 13px;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.18);
  }}
  body.stand-mode .stand-exit-btn {{ display: inline-flex; align-items: center; gap: 5px; }}
  .hskel-volta-lbl {{
    font-size: 9.5px;
    font-weight: 700;
    color: var(--muted);
    margin-bottom: 2px;
    display: inline-block;
    cursor: pointer;
  }}
  .hskel-volta-lbl:hover {{ color: var(--ink); text-decoration: underline; }}
  .hybrid-stage {{
    min-width: 0;
  }}
  .hybrid-stage .deck-section {{
    margin-bottom: 18px;
  }}
  .hybrid-stage .lyric-cell {{
    padding: 0 5px;
    flex-wrap: wrap;
    row-gap: 1px;
  }}
  .hybrid-stage .l-word {{
    font-size: 12.2px;
  }}

  .footer {{
    margin-top: 18px;
    padding-top: 8px;
    border-top: 1px solid var(--hairline);
    font-size: 11px;
    color: var(--quiet);
    display: flex;
    justify-content: space-between;
  }}

  @media (max-width: 900px) {{
    body {{ padding: 12px; }}
    .skel-layout, .hybrid-layout {{ grid-template-columns: 1fr; }}
    .skel-rail, .hybrid-rail {{ position: static; max-height: none; }}
  }}
  @media print {{
    @page {{ size: auto; margin: 9mm; }}
    body {{
      background: #FFFFFF;
      padding: 0;
      -webkit-print-color-adjust: exact;
      print-color-adjust: exact;
    }}
    .controls, .form-stepper, .deck-toolbar, .deck-tabs, .deck-peek, .back-link, .deck-flow-footer, .stand-exit-btn {{ display: none !important; }}
    .sheet {{ max-width: none; }}
    .rib-section, .phrase, .stanza, .skel-card {{ break-inside: avoid; }}
    .l-word {{ font-size: 11.5px; }}
    .rib-name {{ font-size: 11.5px; }}
    .tab-svg {{ height: 50px; }}
  }}
</style>
</head>
<body data-view="hybrid">
<div class="sheet">
  <header class="header">
    <div class="title-block">
      {back_html}<h1>{title_esc}</h1>{artist_html}{source_html}
    </div>
    <div class="meta-row">
      <span>{key_str}</span>
      <span class="{capo_cls}">Capo {capo}</span>
      <span>{sig_str}</span>
      <span>{tempo_str}</span>
    </div>
  </header>

  <div class="controls">
    <div class="mode-tabs" role="tablist">
      <button type="button" class="mode-tab active" data-mode="hybrid" onclick="setView('hybrid')">D · Ribbon Skeleton + Z-Deck</button>
      <button type="button" class="mode-tab" data-mode="ribbons" onclick="setView('ribbons')">A · Flowing Ribbons</button>
      <button type="button" class="mode-tab" data-mode="deck" onclick="setView('deck')">B · Layered Z-Deck</button>
      <button type="button" class="mode-tab" data-mode="skeleton" onclick="setView('skeleton')">C · Skeleton + Stanzas</button>
    </div>
    <div class="util-btns">
      <button type="button" class="util-btn" id="btn-chords" onclick="toggleChords()">Chord Chart</button>
      {tab_btn}
      <button type="button" class="util-btn" id="btn-stand" title="Distraction-free play-along mode (F)" onclick="toggleStandMode()">Stand Mode</button>
      <button type="button" class="util-btn" onclick="window.print()">Print / PDF</button>
    </div>
  </div>
"#,
        back_html = match &opts.back_href {
            Some(href) if !href.is_empty() => format!(
                r#"<a class="back-link" href="{}" title="Back to Songbook">← Songbook</a>"#,
                escape_html(href)
            ),
            _ => String::new(),
        },
        artist_title = if artist_esc.is_empty() {
            String::new()
        } else {
            format!(" — {}", artist_esc)
        },
        artist_html = if artist_esc.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="artist">{}</span>"#, artist_esc)
        },
        source_html = if source_esc.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="source">{}</div>"#, source_esc)
        },
        capo_cls = if capo > 0 { "meta-capo-on" } else { "" },
        tab_btn = if has_any_tab {
            r#"<button type="button" class="util-btn active" id="btn-tabs" onclick="toggleTabs()">TAB Segments</button>"#
        } else {
            ""
        },
    );

    // Top Quiet Monochrome Form Roadmap
    html.push_str(r#"  <nav class="form-strip" aria-label="Song Form"><span class="form-kicker">Form</span>"#);
    for (idx, step) in form_steps.iter().enumerate() {
        if idx > 0 {
            html.push_str(r#"<span class="form-sep">→</span>"#);
        }
        let short_name = friendly_kind_name(&step.section_id, &step.section_kind);
        let num_html = if step.total_rounds > 1 {
            format!(r#"<span class="p-num">{}</span>"#, step.round)
        } else {
            String::new()
        };
        let _ = write!(
            html,
            r#"<button type="button" class="form-pill" data-step="{idx}" data-section="{sec}" data-round="{r}" onclick="selectStep({idx})">{name}{num_html}</button>"#,
            sec = escape_html(&step.section_id),
            r = step.round,
            name = escape_html(short_name)
        );
    }
    html.push_str(r#"<span class="form-stepper"><button type="button" title="Previous (←)" onclick="stepForm(-1)">←</button><button type="button" title="Next (→)" onclick="stepForm(1)">→</button><button type="button" title="Clear focus (Esc)" onclick="clearStep()">All</button></span></nav>
"#);

    // Collapsible Chord Chart (hidden by default)
    if !palette.is_empty() {
        html.push_str("  <section class=\"palette\" aria-label=\"Chord Chart\">\n");
        for item in &palette {
            let accent = syllable_bg(item.syllable);
            let ink = syllable_ink(item.syllable);
            let svg = render_chord_svg(&item.shape, accent, ink);
            let _ = write!(
                html,
                r#"    <div class="palette-item"><div class="palette-head"><span class="palette-name" style="color:{ink}">{}</span><span class="palette-deg">{}</span></div>{svg}</div>
"#,
                escape_html(&item.label),
                item.degree
            );
        }
        html.push_str("  </section>\n");
    }

    // =========================================================================
    // VIEW D: RIBBON SKELETON (LEFT) + LAYERED Z-DECK (RIGHT)
    // =========================================================================
    html.push_str(
        r#"  <div class="view-panel view-hybrid">
    <div class="hybrid-layout">
      <aside class="hybrid-rail" aria-label="Harmonic Ribbon Overview">
        <div class="hybrid-rail-head"><span>Harmonic Overview</span><span>Click pass to flip</span></div>
"#,
    );
    for sec_id in &unique_section_ids {
        if let Some(rounds_list) = section_rounds_bars.get(sec_id) {
            render_hybrid_skeleton_card(&mut html, sec_id, rounds_list, &form_steps);
        }
    }
    html.push_str(
        r#"      </aside>
      <main class="hybrid-stage" aria-label="Layered Z-Deck">
        <div class="deck-toolbar">
          <span>Beat-aligned Z-Deck — click peeking cards, Pass buttons, overview variations, Next cues, or ←/→.</span>
          <button type="button" class="util-btn btn-fanout" onclick="toggleFanout()">3D Fan-Out</button>
        </div>
"#,
    );
    for sec_id in &unique_section_ids {
        if let Some(rounds_list) = section_rounds_bars.get(sec_id) {
            render_deck_section(&mut html, sec_id, rounds_list, &form_steps, meta, cols, true);
        }
    }
    html.push_str("      </main>\n    </div>\n  </div>\n");

    // =========================================================================
    // VIEW A: FLOWING HARMONIC RIBBONS (Clean 2D / Print-Friendly)
    // =========================================================================
    html.push_str("  <div class=\"view-panel view-ribbons\">\n");
    for sec_id in &unique_section_ids {
        let Some(rounds_list) = section_rounds_bars.get(sec_id) else {
            continue;
        };
        let total_rounds = rounds_list.len();
        let first_bar_ref = &rounds_list[0].1[0];
        let sec_title = friendly_section_name(sec_id, &first_bar_ref.section.kind);
        let num_bars = rounds_list[0].1.len();

        // Separate shared/body bars from volta-only tail bars (grouped by active round set)
        let mut shared_indices: Vec<usize> = Vec::new();
        let mut volta_groups: Vec<(Vec<usize>, Vec<usize>)> = Vec::new(); // (active_rounds, bar_indices)
        for bidx in 0..num_bars {
            let active_rounds: Vec<usize> = rounds_list
                .iter()
                .filter_map(|(r, bars)| {
                    bars.get(bidx)
                        .and_then(|b| if !b.lanes.is_empty() { Some(*r) } else { None })
                })
                .collect();
            if active_rounds.is_empty() {
                continue;
            }
            if active_rounds.len() == total_rounds {
                shared_indices.push(bidx);
            } else if let Some((_, idxs)) = volta_groups.iter_mut().find(|(rs, _)| *rs == active_rounds) {
                idxs.push(bidx);
            } else {
                volta_groups.push((active_rounds, vec![bidx]));
            }
        }

        let _ = write!(
            html,
            r#"    <section class="rib-section" data-rib-section="{sec_esc}">
      <div class="sec-heading"><h2>{title}</h2>{meta}</div>
"#,
            sec_esc = escape_html(sec_id),
            title = escape_html(&sec_title),
            meta = if total_rounds > 1 {
                format!(r#"<span class="sec-meta">×{}</span>"#, total_rounds)
            } else {
                String::new()
            }
        );

        // Render shared body in 4-bar horizontal phrases
        for chunk in shared_indices.chunks(cols) {
            render_ribbon_phrase(&mut html, rounds_list, chunk, &(1..=total_rounds).collect::<Vec<_>>(), meta, cols);
        }

        // Render any volta-only bar groups cleanly below the shared body
        for (active_rs, bar_idxs) in &volta_groups {
            let label = active_rs
                .iter()
                .map(|r| format!("Ending {}", r))
                .collect::<Vec<_>>()
                .join(" / ");
            let _ = write!(
                html,
                r#"      <div class="volta-phrase" data-volta-rounds="{}"><div class="volta-label">{}</div>"#,
                active_rs.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(","),
                escape_html(&label)
            );
            for chunk in bar_idxs.chunks(cols) {
                render_ribbon_phrase(&mut html, rounds_list, chunk, active_rs, meta, cols);
            }
            html.push_str("      </div>\n");
        }

        html.push_str("    </section>\n");
    }
    html.push_str("  </div>\n");

    // =========================================================================
    // VIEW B: LAYERED Z-DECK (3rd Dimension — Stacked Interactive Sheets)
    // =========================================================================
    html.push_str(r#"  <div class="view-panel view-deck">
    <div class="deck-toolbar">
      <span>Repeated sections stack along the Z-axis — click peeking edges, layer pills, or ←/→ in Form to flip passes.</span>
      <button type="button" class="util-btn btn-fanout" onclick="toggleFanout()">3D Fan-Out</button>
    </div>
"#);
    for sec_id in &unique_section_ids {
        if let Some(rounds_list) = section_rounds_bars.get(sec_id) {
            render_deck_section(&mut html, sec_id, rounds_list, &form_steps, meta, cols, false);
        }
    }
    html.push_str("  </div>\n");

    // =========================================================================
    // VIEW C: HARMONIC SKELETON + AIRY STANZAS (Pattern-First)
    // =========================================================================
    html.push_str("  <div class=\"view-panel view-skeleton\">\n    <div class=\"skel-layout\">\n");

    // Left Column: Unique Harmonic DNA Patterns + TAB Riffs
    html.push_str("      <aside class=\"skel-rail\" aria-label=\"Harmonic Skeleton\">\n");
    for sec_id in &unique_section_ids {
        let Some(rounds_list) = section_rounds_bars.get(sec_id) else {
            continue;
        };
        let total_rounds = rounds_list.len();
        let first_bar_ref = &rounds_list[0].1[0];
        let sec_title = friendly_section_name(sec_id, &first_bar_ref.section.kind);
        let sec_esc = escape_html(sec_id);

        // Primary harmonic progression (from pass 1 active bars)
        let primary_bars: Vec<&Arc<model::TabBar>> = rounds_list[0]
            .1
            .iter()
            .filter(|b| !b.lanes.is_empty())
            .collect();

        // Collect any chord deviations in later passes
        let mut alt_notes: Vec<String> = Vec::new();
        for (r, bars) in rounds_list.iter().skip(1) {
            let r_bars: Vec<&Arc<model::TabBar>> =
                bars.iter().filter(|b| !b.lanes.is_empty()).collect();
            let mut diffs = Vec::new();
            for (idx, b) in r_bars.iter().enumerate() {
                let ch = extract_chords(b);
                let p_ch = primary_bars.get(idx).map(|pb| extract_chords(pb));
                if p_ch.as_ref() != Some(&ch) {
                    let names: Vec<String> = ch
                        .iter()
                        .map(|c| {
                            if c.label.is_empty() {
                                c.degree_html.clone()
                            } else {
                                escape_html(&c.label)
                            }
                        })
                        .collect();
                    diffs.push(format!("b{}: {}", idx + 1, names.join("·")));
                }
            }
            if !diffs.is_empty() {
                alt_notes.push(format!("Pass {}: {}", r, diffs.join(", ")));
            }
        }

        let _ = write!(
            html,
            r#"        <div class="skel-card" data-skel-section="{sec_esc}">
          <div class="skel-card-head"><span class="skel-tag">{title}</span><span class="skel-bars-meta">{nb} bars{xmeta}</span></div>
"#,
            title = escape_html(&sec_title),
            nb = primary_bars.len(),
            xmeta = if total_rounds > 1 {
                format!(" · ×{}", total_rounds)
            } else {
                String::new()
            }
        );

        for chunk in primary_bars.chunks(4) {
            html.push_str(r#"          <div class="skel-prog-row">"#);
            for bar in chunk {
                let ch = extract_chords(bar);
                let _ = write!(
                    html,
                    r#"<div class="rib-bar"><div class="rib-row">{}</div></div>"#,
                    render_ribbon_segments(&ch, true)
                );
            }
            html.push_str("</div>\n");
        }

        for note in &alt_notes {
            let _ = write!(html, r#"          <div class="skel-var-note">{note}</div>"#);
        }

        // Dedicated TAB riff strips if this section has Pick entries
        let tab_bars: Vec<&Arc<model::TabBar>> = primary_bars
            .iter()
            .copied()
            .filter(|b| b.get_lane_of_kind(model::LaneKind::Strings, None).is_some())
            .collect();
        if !tab_bars.is_empty() {
            html.push_str(r#"          <div class="riff-card"><div class="riff-grid">"#);
            for bar in tab_bars {
                if let Some(lane) = bar.get_lane_of_kind(model::LaneKind::Strings, None) {
                    let _ = write!(
                        html,
                        r#"<div class="tab-cell">{}</div>"#,
                        render_tab_svg(bar, &lane, meta)
                    );
                }
            }
            html.push_str("</div></div>\n");
        }

        html.push_str("        </div>\n");
    }
    html.push_str("      </aside>\n");

    // Right Column: Flowing Airy Lyric Stanzas with soft inline chromesthesia chord chips
    html.push_str("      <main class=\"stanzas-col\" aria-label=\"Lyrics\">\n");
    for (step, bars) in &unrolled_groups {
        let active_bars: Vec<&Arc<model::TabBar>> =
            bars.iter().filter(|b| !b.lanes.is_empty()).collect();
        let has_lyrics = active_bars
            .iter()
            .any(|b| extract_lyrics(b).iter().any(|t| t.text.is_some()));
        if !has_lyrics {
            continue;
        }
        let sec_esc = escape_html(&step.section_id);
        let title = if step.total_rounds > 1 {
            format!(
                "{} {}",
                friendly_kind_name(&step.section_id, &step.section_kind),
                step.round
            )
        } else {
            friendly_kind_name(&step.section_id, &step.section_kind).to_string()
        };

        let _ = write!(
            html,
            r#"        <article class="stanza" data-stanza-step="{ord}" data-stanza-section="{sec_esc}" onmouseenter="hlSkel('{sec_esc}')" onmouseleave="hlSkel('')">
          <div class="stanza-head"><span class="stanza-title">{title}</span></div>
          <div class="stanza-lines">
"#,
            ord = step.ordinal,
            title = escape_html(&title)
        );

        // Group 2 bars per airy poetic line (natural musical phrase length!)
        for pair in active_bars.chunks(2) {
            let line_has_text = pair
                .iter()
                .any(|b| extract_lyrics(b).iter().any(|t| t.text.is_some()));
            if !line_has_text {
                continue;
            }
            html.push_str(r#"            <div class="stanza-line">"#);
            for bar in pair {
                let ch = extract_chords(bar);
                let lyr = extract_lyrics(bar);
                let text = join_lyrics_natural(&lyr);
                html.push_str(r#"<span class="stanza-chunk"><span class="inline-chords">"#);
                for slot in &ch {
                    let tint = syllable_tint(slot.syllable);
                    let ink = syllable_ink(slot.syllable);
                    let lbl = if slot.label.is_empty() {
                        slot.degree_html.clone()
                    } else {
                        escape_html(&slot.label)
                    };
                    let _ = write!(
                        html,
                        r#"<span class="ic-chip" style="background:{tint};color:{ink}">{lbl}</span>"#
                    );
                }
                let words_esc = if text.is_empty() {
                    "…".to_string()
                } else {
                    escape_html(&text)
                };
                let _ = write!(
                    html,
                    r#"</span><span class="stanza-words">{words_esc}</span></span>"#
                );
            }
            html.push_str("</div>\n");
        }
        html.push_str("          </div>\n        </article>\n");
    }
    html.push_str("      </main>\n    </div>\n  </div>\n");

    html.push_str(
        r#"  <footer class="footer">
    <span>Colors represent relative harmony (Moveable Do)</span>
    <span>Fun Notation Songbook Prototype</span>
  </footer>
</div>
<button type="button" class="stand-exit-btn" onclick="toggleStandMode()">Exit Stand Mode (Esc)</button>
<script>
  let activeStep = -1;

  function setView(mode) {
    document.body.dataset.view = mode;
    document.querySelectorAll('.mode-tab').forEach(b => {
      b.classList.toggle('active', b.dataset.mode === mode);
    });
  }

  function toggleChords() {
    document.body.classList.toggle('show-chords');
    document.getElementById('btn-chords')?.classList.toggle('active');
  }

  function toggleTabs() {
    document.body.classList.toggle('hide-tabs');
    document.getElementById('btn-tabs')?.classList.toggle('active');
  }

  function toggleFanout() {
    document.body.classList.toggle('deck-fanout');
    document.querySelectorAll('.btn-fanout').forEach(b => b.classList.toggle('active'));
  }

  function toggleStandMode() {
    document.body.classList.toggle('stand-mode');
    document.getElementById('btn-stand')?.classList.toggle('active');
  }

  function syncRailVariations(secId, layer) {
    document.querySelectorAll(`.hskel-card[data-hskel-section="${CSS.escape(secId)}"]`).forEach(card => {
      card.querySelectorAll('.rib-var-line[data-rounds]').forEach(line => {
        const rs = line.dataset.rounds.split(',').map(x => parseInt(x, 10));
        const match = rs.includes(layer);
        line.classList.toggle('active-var', match);
        line.classList.toggle('dimmed', !match);
      });
      card.querySelectorAll('.hskel-volta[data-rounds]').forEach(v => {
        const rs = v.dataset.rounds.split(',').map(x => parseInt(x, 10));
        v.classList.toggle('dimmed', !rs.includes(layer));
      });
    });
  }

  function setDeckLayer(secId, layer) {
    document.querySelectorAll(`.deck-section[data-deck-section="${CSS.escape(secId)}"]`).forEach(sec => {
      sec.dataset.activeLayer = String(layer);
      sec.querySelectorAll('.deck-layer-btn').forEach(b => {
        b.classList.toggle('active', parseInt(b.dataset.layer, 10) === layer);
      });
      sec.querySelectorAll('.deck-layer-pane').forEach(p => {
        p.classList.toggle('active', parseInt(p.dataset.layer, 10) === layer);
      });
    });
    syncRailVariations(secId, layer);
  }

  function cycleDeck(secId) {
    const sec = document.querySelector(`.deck-section[data-deck-section="${CSS.escape(secId)}"]`);
    if (!sec) return;
    const total = parseInt(sec.dataset.totalLayers || '1', 10);
    const cur = parseInt(sec.dataset.activeLayer || '1', 10);
    setDeckLayer(secId, (cur % total) + 1);
  }

  function hlSkel(secId) {
    document.querySelectorAll('.skel-card, .hskel-card').forEach(c => {
      const id = c.dataset.skelSection || c.dataset.hskelSection;
      c.classList.toggle('hl', secId !== '' && id === secId);
    });
  }

  function jumpHybrid(secId, layer, ev) {
    if (ev) ev.stopPropagation();
    if (layer && layer > 0) setDeckLayer(secId, layer);
    hlSkel(secId);
    document.querySelectorAll('.hybrid-stage .deck-section').forEach(s => {
      s.classList.toggle('focused', s.dataset.deckSection === secId);
    });
    const target = document.querySelector(`.hybrid-stage .deck-section[data-deck-section="${CSS.escape(secId)}"]`);
    target?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
  }

  function clearStep() {
    activeStep = -1;
    document.querySelectorAll('.form-pill').forEach(p => p.classList.remove('active'));
    document.querySelectorAll('.rib-section, .deck-section, .stanza').forEach(el => el.classList.remove('focused'));
    document.querySelectorAll('.lyric-band').forEach(el => el.classList.remove('dimmed'));
    hlSkel('');
  }

  function selectStep(idx) {
    const pills = Array.from(document.querySelectorAll('.form-pill'));
    if (idx < 0 || idx >= pills.length) return;
    if (activeStep === idx) { clearStep(); return; }
    activeStep = idx;
    pills.forEach((p, i) => p.classList.toggle('active', i === idx));
    const pill = pills[idx];
    const secId = pill.dataset.section;
    const round = parseInt(pill.dataset.round, 10);

    // Sync View A (Ribbons)
    document.querySelectorAll('.rib-section').forEach(s => {
      const match = s.dataset.ribSection === secId;
      s.classList.toggle('focused', match);
      s.querySelectorAll('.lyric-band[data-rounds]').forEach(lb => {
        if (!match) {
          lb.classList.remove('dimmed');
        } else {
          const rs = lb.dataset.rounds.split(',').map(x => parseInt(x, 10));
          lb.classList.toggle('dimmed', !rs.includes(round));
        }
      });
    });

    // Sync View B & D (Z-Deck): flip deck to that pass!
    document.querySelectorAll('.deck-section').forEach(s => {
      const match = s.dataset.deckSection === secId;
      s.classList.toggle('focused', match);
    });
    setDeckLayer(secId, round);

    // Sync View C & D left rail
    document.querySelectorAll('.stanza').forEach(st => {
      st.classList.toggle('focused', parseInt(st.dataset.stanzaStep, 10) === idx);
    });
    hlSkel(secId);

    // Scroll active target into view in whichever view is visible
    const view = document.body.dataset.view;
    let target = null;
    if (view === 'hybrid') target = document.querySelector(`.hybrid-stage .deck-section[data-deck-section="${CSS.escape(secId)}"]`);
    else if (view === 'ribbons') target = document.querySelector(`.rib-section[data-rib-section="${CSS.escape(secId)}"]`);
    else if (view === 'deck') target = document.querySelector(`.view-deck .deck-section[data-deck-section="${CSS.escape(secId)}"]`);
    else if (view === 'skeleton') target = document.querySelector(`.stanza[data-stanza-step="${idx}"]`);
    target?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
  }

  function stepForm(delta) {
    const pills = document.querySelectorAll('.form-pill');
    if (!pills.length) return;
    const next = activeStep === -1
      ? (delta > 0 ? 0 : pills.length - 1)
      : (activeStep + delta + pills.length) % pills.length;
    selectStep(next);
  }

  document.addEventListener('keydown', (e) => {
    if (e.target && ['INPUT', 'TEXTAREA'].includes(e.target.tagName)) return;
    if (e.key === 'ArrowRight') { e.preventDefault(); stepForm(1); }
    else if (e.key === 'ArrowLeft') { e.preventDefault(); stepForm(-1); }
    else if (e.key === 'f' || e.key === 'F') { e.preventDefault(); toggleStandMode(); }
    else if (e.key === 'Escape') {
      if (activeStep !== -1) clearStep();
      else if (document.body.classList.contains('stand-mode')) toggleStandMode();
    }
  });
</script>
</body>
</html>
"#,
    );

    Ok(html)
}

/// Helper for View A: renders one 4-bar horizontal phrase (Harmonic Ribbon + optional TAB + flowing lyric rows with quiet left-gutter numbers).
fn render_ribbon_phrase(
    html: &mut String,
    rounds_list: &[(usize, Vec<Arc<model::TabBar>>)],
    bar_indices: &[usize],
    active_rounds: &[usize],
    meta: &TabMeta,
    cols: usize,
) {
    html.push_str("      <div class=\"phrase\">\n");

    // 1. Harmonic Ribbon row
    html.push_str(r#"        <div class="phrase-grid-row"><div class="gutter"></div>"#);
    for &bidx in bar_indices {
        let mut chord_groups: Vec<(Vec<usize>, Vec<ChordSlotData>)> = Vec::new();
        for &r in active_rounds {
            if let Some((_, bars)) = rounds_list.iter().find(|(rr, _)| *rr == r) {
                if let Some(bar) = bars.get(bidx) {
                    let ch = extract_chords(bar);
                    if let Some((rs, _)) = chord_groups.iter_mut().find(|(_, ex)| *ex == ch) {
                        rs.push(r);
                    } else {
                        chord_groups.push((vec![r], ch));
                    }
                }
            }
        }
        html.push_str(r#"<div class="rib-bar phrase-ribbon">"#);
        if chord_groups.len() <= 1 {
            if let Some((_, slots)) = chord_groups.first() {
                let _ = write!(
                    html,
                    r#"<div class="rib-row">{}</div>"#,
                    render_ribbon_segments(slots, false)
                );
            }
        } else {
            html.push_str(r#"<div class="rib-var-stack">"#);
            for (rs, slots) in &chord_groups {
                let tag = rs
                    .iter()
                    .map(|r| r.to_string())
                    .collect::<Vec<_>>()
                    .join("·");
                let _ = write!(
                    html,
                    r#"<div class="rib-var-line"><span class="rib-var-tag">{tag}</span>{}</div>"#,
                    render_ribbon_segments(slots, true)
                );
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }
    for _ in bar_indices.len()..cols {
        html.push_str("<div></div>");
    }
    html.push_str("</div>\n");

    // 2. Optional TAB row (ONLY if any bar in this phrase has Pick entries!)
    let phrase_has_tab = bar_indices.iter().any(|&bidx| {
        active_rounds.iter().any(|&r| {
            rounds_list
                .iter()
                .find(|(rr, _)| *rr == r)
                .and_then(|(_, bars)| bars.get(bidx))
                .and_then(|b| b.get_lane_of_kind(model::LaneKind::Strings, None))
                .is_some()
        })
    });
    if phrase_has_tab {
        html.push_str(r#"        <div class="phrase-grid-row tab-strip"><div class="gutter"></div>"#);
        for &bidx in bar_indices {
            let tab_svg = active_rounds.iter().find_map(|&r| {
                let bar = rounds_list
                    .iter()
                    .find(|(rr, _)| *rr == r)
                    .and_then(|(_, bars)| bars.get(bidx))?;
                let lane = bar.get_lane_of_kind(model::LaneKind::Strings, None)?;
                Some(render_tab_svg(bar, &lane, meta))
            });
            if let Some(svg) = tab_svg {
                let _ = write!(html, r#"<div class="tab-cell">{svg}</div>"#);
            } else {
                html.push_str(r#"<div class="tab-cell"></div>"#);
            }
        }
        for _ in bar_indices.len()..cols {
            html.push_str("<div></div>");
        }
        html.push_str("</div>\n");
    }

    // 3. Lyric rows — group rounds that have identical lyrics across this ENTIRE 4-bar phrase!
    // Quiet monochrome number sits ONCE in the left gutter, never inside bars!
    let mut phrase_lyric_groups: Vec<(Vec<usize>, Vec<Vec<LyricTokenData>>)> = Vec::new();
    for &r in active_rounds {
        let mut row_bars: Vec<Vec<LyricTokenData>> = Vec::with_capacity(bar_indices.len());
        for &bidx in bar_indices {
            let lyr = rounds_list
                .iter()
                .find(|(rr, _)| *rr == r)
                .and_then(|(_, bars)| bars.get(bidx))
                .map(|b| extract_lyrics(b))
                .unwrap_or_default();
            row_bars.push(lyr);
        }
        if let Some((rs, _)) = phrase_lyric_groups.iter_mut().find(|(_, ex)| *ex == row_bars) {
            rs.push(r);
        } else {
            phrase_lyric_groups.push((vec![r], row_bars));
        }
    }

    let multiple_lines = phrase_lyric_groups.len() > 1;
    for (rs, row_bars) in &phrase_lyric_groups {
        let has_any_word = row_bars
            .iter()
            .any(|toks| toks.iter().any(|t| t.text.is_some()));
        if !has_any_word {
            continue;
        }
        let gutter_text = if multiple_lines {
            rs.iter()
                .map(|r| r.to_string())
                .collect::<Vec<_>>()
                .join("·")
        } else {
            String::new()
        };
        let rcsv = rs
            .iter()
            .map(|r| r.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let _ = write!(
            html,
            r#"        <div class="phrase-grid-row lyric-band" data-rounds="{rcsv}"><div class="gutter">{gutter_text}</div>"#
        );
        for toks in row_bars {
            let _ = write!(
                html,
                r#"<div class="lyric-cell">{}</div>"#,
                render_lyric_flex(toks)
            );
        }
        for _ in bar_indices.len()..cols {
            html.push_str("<div></div>");
        }
        html.push_str("</div>\n");
    }

    html.push_str("      </div>\n");
}

/// Shared Z-Deck section renderer (used by View B and View D right stage).
fn render_deck_section(
    html: &mut String,
    sec_id: &str,
    rounds_list: &[(usize, Vec<Arc<model::TabBar>>)],
    form_steps: &[FormStep],
    meta: &TabMeta,
    cols: usize,
    sync_hover_rail: bool,
) {
    let total_rounds = rounds_list.len();
    let first_bar_ref = &rounds_list[0].1[0];
    let sec_title = friendly_section_name(sec_id, &first_bar_ref.section.kind);
    let sec_esc = escape_html(sec_id);

    let hover_attrs = if sync_hover_rail {
        format!(r#" onmouseenter="hlSkel('{sec_esc}')" onmouseleave="hlSkel('')""#)
    } else {
        String::new()
    };

    let _ = write!(
        html,
        r#"        <section class="deck-section" data-deck-section="{sec_esc}" data-total-layers="{total_rounds}" data-active-layer="1"{hover_attrs}>
          <div class="deck-header">
            <div class="deck-title-group"><h2>{title}</h2>{meta}</div>"#,
        title = escape_html(&sec_title),
        meta = if total_rounds > 1 {
            format!(r#"<span class="sec-meta">{} layers</span>"#, total_rounds)
        } else {
            String::new()
        }
    );

    if total_rounds > 1 {
        html.push_str(r#"<div class="deck-tabs">"#);
        for r in 1..=total_rounds {
            let act = if r == 1 { " active" } else { "" };
            let _ = write!(
                html,
                r#"<button type="button" class="deck-layer-btn{act}" data-layer="{r}" onclick="setDeckLayer('{sec_esc}', {r})">Pass {r}</button>"#
            );
        }
        html.push_str("</div>");
    }
    html.push_str("          </div>\n");

    let multi_cls = if total_rounds > 1 { " multi-layer" } else { "" };
    let _ = write!(html, r#"          <div class="deck-stage{multi_cls}">"#);
    if total_rounds >= 3 {
        let _ = write!(
            html,
            r#"<div class="deck-peek depth-2" title="Flip to next pass" onclick="cycleDeck('{sec_esc}')"></div>"#
        );
    }
    if total_rounds >= 2 {
        let _ = write!(
            html,
            r#"<div class="deck-peek depth-1" title="Flip to next pass" onclick="cycleDeck('{sec_esc}')"></div>"#
        );
    }

    html.push_str(r#"<div class="deck-card">"#);
    for (r, bars) in rounds_list {
        let act = if *r == 1 { " active" } else { "" };
        let active_bars: Vec<&Arc<model::TabBar>> =
            bars.iter().filter(|b| !b.lanes.is_empty()).collect();
        let _ = write!(html, r#"<div class="deck-layer-pane{act}" data-layer="{r}">"#);
        if total_rounds > 1 {
            let _ = write!(html, r#"<div class="fanout-badge">Pass {r} of {total_rounds}</div>"#);
        }
        for chunk in active_bars.chunks(cols) {
            html.push_str(r#"<div class="deck-phrase"><div class="deck-phrase-grid phrase-ribbon">"#);
            for bar in chunk {
                let ch = extract_chords(bar);
                let _ = write!(
                    html,
                    r#"<div class="rib-bar"><div class="rib-row">{}</div></div>"#,
                    render_ribbon_segments(&ch, false)
                );
            }
            html.push_str("</div>");

            let chunk_has_tab = chunk
                .iter()
                .any(|b| b.get_lane_of_kind(model::LaneKind::Strings, None).is_some());
            if chunk_has_tab {
                html.push_str(r#"<div class="deck-phrase-grid tab-strip">"#);
                for bar in chunk {
                    if let Some(lane) = bar.get_lane_of_kind(model::LaneKind::Strings, None) {
                        let _ = write!(
                            html,
                            r#"<div class="tab-cell">{}</div>"#,
                            render_tab_svg(bar, &lane, meta)
                        );
                    } else {
                        html.push_str(r#"<div class="tab-cell"></div>"#);
                    }
                }
                html.push_str("</div>");
            }

            let chunk_has_lyrics = chunk
                .iter()
                .any(|b| extract_lyrics(b).iter().any(|t| t.text.is_some()));
            if chunk_has_lyrics {
                html.push_str(r#"<div class="deck-phrase-grid lyric-band">"#);
                for bar in chunk {
                    let lyr = extract_lyrics(bar);
                    let _ = write!(
                        html,
                        r#"<div class="lyric-cell">{}</div>"#,
                        render_lyric_flex(&lyr)
                    );
                }
                html.push_str("</div>");
            }
            html.push_str("</div>");
        }
        // Inline "Next →" flow cue from Form roadmap so player knows what comes next without looking up
        if let Some(step) = form_steps
            .iter()
            .find(|st| st.section_id == sec_id && st.round == *r)
        {
            let step_num = step.ordinal + 1;
            let total_steps = form_steps.len();
            html.push_str(r#"<div class="deck-flow-footer">"#);
            let _ = write!(
                html,
                r#"<span class="deck-step-meta">Step {step_num} of {total_steps}</span>"#
            );
            if let Some(next_step) = form_steps.get(step.ordinal + 1) {
                let next_name = friendly_kind_name(&next_step.section_id, &next_step.section_kind);
                let next_label = if next_step.total_rounds > 1 {
                    format!("{} {}", next_name, next_step.round)
                } else {
                    next_name.to_string()
                };
                let _ = write!(
                    html,
                    r#"<button type="button" class="deck-next-btn" onclick="selectStep({})">Next → {}</button>"#,
                    next_step.ordinal,
                    escape_html(&next_label)
                );
            } else {
                html.push_str(r#"<span class="deck-end-badge">Fin · End of song</span>"#);
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }
    html.push_str("</div></div>\n        </section>\n");
}

/// View D Left Rail: Flowing-Ribbon Harmonic Overview card (shows inline split chord variations + clickable endings).
fn render_hybrid_skeleton_card(
    html: &mut String,
    sec_id: &str,
    rounds_list: &[(usize, Vec<Arc<model::TabBar>>)],
    form_steps: &[FormStep],
) {
    let total_rounds = rounds_list.len();
    let first_bar_ref = &rounds_list[0].1[0];
    let sec_title = friendly_section_name(sec_id, &first_bar_ref.section.kind);
    let sec_esc = escape_html(sec_id);
    let num_bars = rounds_list[0].1.len();

    let mut shared_indices: Vec<usize> = Vec::new();
    let mut volta_groups: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    for bidx in 0..num_bars {
        let active_rounds: Vec<usize> = rounds_list
            .iter()
            .filter_map(|(r, bars)| {
                bars.get(bidx)
                    .and_then(|b| if !b.lanes.is_empty() { Some(*r) } else { None })
            })
            .collect();
        if active_rounds.is_empty() {
            continue;
        }
        if active_rounds.len() == total_rounds {
            shared_indices.push(bidx);
        } else if let Some((_, idxs)) = volta_groups.iter_mut().find(|(rs, _)| *rs == active_rounds) {
            idxs.push(bidx);
        } else {
            volta_groups.push((active_rounds, vec![bidx]));
        }
    }

    let order_str = form_steps
        .iter()
        .filter(|st| st.section_id == sec_id)
        .map(|st| format!("#{}", st.ordinal + 1))
        .collect::<Vec<_>>()
        .join("·");
    let order_html = if !order_str.is_empty() {
        format!(r#"<span class="hskel-order">{}</span>"#, order_str)
    } else {
        String::new()
    };

    let _ = write!(
        html,
        r#"        <div class="hskel-card" data-hskel-section="{sec_esc}" onclick="jumpHybrid('{sec_esc}', 0)">
          <div class="hskel-card-head"><span><span class="skel-tag">{title}</span>{order_html}</span><span class="skel-bars-meta">{meta}</span></div>
"#,
        title = escape_html(&sec_title),
        meta = if total_rounds > 1 {
            format!("×{}", total_rounds)
        } else {
            format!("{}b", shared_indices.len())
        }
    );

    let all_rounds: Vec<usize> = (1..=total_rounds).collect();
    for chunk in shared_indices.chunks(4) {
        render_hskel_ribbon_row(html, &sec_esc, rounds_list, chunk, &all_rounds);
    }

    for (active_rs, bar_idxs) in &volta_groups {
        let first_r = active_rs[0];
        let rcsv = active_rs
            .iter()
            .map(|r| r.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let label = active_rs
            .iter()
            .map(|r| format!("Ending {}", r))
            .collect::<Vec<_>>()
            .join(" / ");
        let _ = write!(
            html,
            r#"          <div class="hskel-volta" data-rounds="{rcsv}"><span class="hskel-volta-lbl" onclick="jumpHybrid('{sec_esc}', {first_r}, event)">{}</span>"#,
            escape_html(&label)
        );
        for chunk in bar_idxs.chunks(4) {
            render_hskel_ribbon_row(html, &sec_esc, rounds_list, chunk, active_rs);
        }
        html.push_str("</div>\n");
    }

    html.push_str("        </div>\n");
}

fn render_hskel_ribbon_row(
    html: &mut String,
    sec_esc: &str,
    rounds_list: &[(usize, Vec<Arc<model::TabBar>>)],
    bar_indices: &[usize],
    active_rounds: &[usize],
) {
    html.push_str(r#"          <div class="hskel-phrase">"#);
    for &bidx in bar_indices {
        let mut chord_groups: Vec<(Vec<usize>, Vec<ChordSlotData>)> = Vec::new();
        for &r in active_rounds {
            if let Some((_, bars)) = rounds_list.iter().find(|(rr, _)| *rr == r) {
                if let Some(bar) = bars.get(bidx) {
                    let ch = extract_chords(bar);
                    if let Some((rs, _)) = chord_groups.iter_mut().find(|(_, ex)| *ex == ch) {
                        rs.push(r);
                    } else {
                        chord_groups.push((vec![r], ch));
                    }
                }
            }
        }
        html.push_str(r#"<div class="rib-bar">"#);
        if chord_groups.len() <= 1 {
            if let Some((_, slots)) = chord_groups.first() {
                let _ = write!(
                    html,
                    r#"<div class="rib-row">{}</div>"#,
                    render_ribbon_segments(slots, true)
                );
            }
        } else {
            html.push_str(r#"<div class="rib-var-stack">"#);
            for (rs, slots) in &chord_groups {
                let target_r = rs[0];
                let tag = rs
                    .iter()
                    .map(|r| r.to_string())
                    .collect::<Vec<_>>()
                    .join("·");
                let rcsv = rs
                    .iter()
                    .map(|r| r.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                let _ = write!(
                    html,
                    r#"<div class="rib-var-line" data-rounds="{rcsv}" title="Switch to Pass {target_r}" onclick="jumpHybrid('{sec_esc}', {target_r}, event)"><span class="rib-var-tag">{tag}</span>{}</div>"#,
                    render_ribbon_segments(slots, true)
                );
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }
    html.push_str("</div>\n");
}
