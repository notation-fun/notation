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

/// Calm editorial watercolor tints (8–12% visual weight) so lyrics stay airy & readable
/// while the top accent stripe and chord labels carry crisp Moveable-Do identity.
const SYLLABLE_TINT: [&str; 12] = [
    "rgba(239, 112, 113, 0.09)", // 0: Do
    "rgba(153,  87,  44, 0.09)", // 1: Di / Ra
    "rgba(238, 203,  22, 0.12)", // 2: Re
    "rgba( 85, 140, 127, 0.09)", // 3: Ri / Me
    "rgba(148, 216, 255, 0.14)", // 4: Mi
    "rgba(246,  94, 186, 0.08)", // 5: Fa
    "rgba(153,  45,  66, 0.08)", // 6: Fi / Se
    "rgba(244, 169,  99, 0.12)", // 7: So
    "rgba(161, 124,  43, 0.09)", // 8: Si / Le
    "rgba(163, 220,  91, 0.11)", // 9: La
    "rgba( 95, 120,  90, 0.09)", // 10: Li / Te
    "rgba(142, 153, 255, 0.10)", // 11: Ti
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

fn syllable_roman(s: Syllable, lowercase: bool) -> &'static str {
    match (s, lowercase) {
        (Syllable::Do, false) => "I",
        (Syllable::Do, true) => "i",
        (Syllable::Di, false) => "♯I",
        (Syllable::Di, true) => "♯i",
        (Syllable::Ra, false) => "♭II",
        (Syllable::Ra, true) => "♭ii",
        (Syllable::Re, false) => "II",
        (Syllable::Re, true) => "ii",
        (Syllable::Ri, false) => "♯II",
        (Syllable::Ri, true) => "♯ii",
        (Syllable::Me, false) => "♭III",
        (Syllable::Me, true) => "♭iii",
        (Syllable::Mi, false) => "III",
        (Syllable::Mi, true) => "iii",
        (Syllable::Fa, false) => "IV",
        (Syllable::Fa, true) => "iv",
        (Syllable::Fi, false) => "♯IV",
        (Syllable::Fi, true) => "♯iv",
        (Syllable::Se, false) => "♭V",
        (Syllable::Se, true) => "♭v",
        (Syllable::So, false) => "V",
        (Syllable::So, true) => "v",
        (Syllable::Si, false) => "♯V",
        (Syllable::Si, true) => "♯v",
        (Syllable::Le, false) => "♭VI",
        (Syllable::Le, true) => "♭vi",
        (Syllable::La, false) => "VI",
        (Syllable::La, true) => "vi",
        (Syllable::Li, false) => "♯VI",
        (Syllable::Li, true) => "♯vi",
        (Syllable::Te, false) => "♭VII",
        (Syllable::Te, true) => "♭vii",
        (Syllable::Ti, false) => "VII",
        (Syllable::Ti, true) => "vii",
    }
}

pub(crate) fn format_chord_degree_html(chord: &Chord) -> String {
    let intervals = chord.intervals.get_intervals();
    let has_minor3 = intervals.contains(&Interval::Minor3nd);
    let has_major3 = intervals.contains(&Interval::Major3nd);
    let has_p4 = intervals.contains(&Interval::Perfect4th);
    let has_dim5 = intervals.contains(&Interval::Diminished5th);
    let has_aug5 = intervals.contains(&Interval::Augmented5th);
    let has_min7 = intervals.contains(&Interval::Minor7th);
    let has_maj7 = intervals.contains(&Interval::Major7th);
    let has_dim7 = intervals.contains(&Interval::Diminished7th);
    let has_maj6 = intervals.contains(&Interval::Major6th);

    let root = syllable_roman(chord.root, has_minor3);
    let ext = if has_minor3 && has_dim5 && has_min7 {
        "<sup>ø7</sup>"
    } else if has_minor3 && has_dim5 && has_dim7 {
        "<sup>°7</sup>"
    } else if has_dim5 {
        "<sup>°</sup>"
    } else if has_aug5 {
        "<sup>+</sup>"
    } else if has_maj7 {
        "<sup>Δ7</sup>"
    } else if has_min7 {
        "<sup>7</sup>"
    } else if has_maj6 {
        "<sup>6</sup>"
    } else if !has_minor3 && !has_major3 && has_p4 {
        "<sup>sus4</sup>"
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
    format!("{root}{ext}{bass}")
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
    let top = 8.0f32;
    let line_gap = 10.0f32;
    let bar_units = bar.bar_units().0.max(0.001);

    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg class="tab-svg" viewBox="0 0 {w} {h}" preserveAspectRatio="none" xmlns="http://www.w3.org/2000/svg">"#
    );

    let beats = meta.signature.bar_beats.max(1) as usize;
    for b in 1..beats {
        let bx = (b as f32 / beats as f32) * w;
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
            // Left-align each TAB note column on the true 0%–100% beat grid (+2.5px inset)
            // so Beat 1 has the exact same crisp left margin as Beats 2, 3, and 4!
            let x_left = frac * w + 2.5;
            let fb_shape = bar.get_fretted_shape6(entry);

            let resolved_notes: Vec<(u8, String, Option<Syllable>)> = notes
                .iter()
                .filter(|pn| pn.string >= 1 && pn.string <= 6)
                .map(|pn| {
                    let (fret_str, syl) = if let Some((fb, shape)) = fb_shape {
                        match fb.shape_pick_fret_note(&meta.scale, &meta.key, &shape, *pn) {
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
                    (pn.string, fret_str, syl)
                })
                .collect();

            if resolved_notes.is_empty() {
                continue;
            }
            let col_w: f32 = if resolved_notes.iter().any(|(_, fs, _)| fs.len() > 1) {
                13.5
            } else {
                10.5
            };
            let cx = (x_left + col_w / 2.0).min(w - col_w / 2.0 - 1.0);

            if resolved_notes.len() >= 2 {
                let min_s = resolved_notes.iter().map(|(s, _, _)| *s).min().unwrap_or(1);
                let max_s = resolved_notes.iter().map(|(s, _, _)| *s).max().unwrap_or(6);
                let y1 = top + ((min_s - 1) as f32) * line_gap;
                let y2 = top + ((max_s - 1) as f32) * line_gap;
                let _ = write!(
                    svg,
                    r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#B89F8A" stroke-width="1.0"/>"##,
                    cx, y1, cx, y2
                );
            }

            for (string, fret_str, syl) in resolved_notes {
                let y = top + ((string - 1) as f32) * line_gap;
                let bg = syllable_bg(syl);
                let ink = syllable_ink(syl);
                let pill_w = if fret_str.len() > 1 { 13.5 } else { 10.5 };
                let _ = write!(
                    svg,
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="9.6" rx="3" fill="{bg}" fill-opacity="0.30" stroke="{ink}" stroke-width="0.7"/>"#,
                    cx - pill_w / 2.0,
                    y - 4.8,
                    pill_w
                );
                let _ = write!(
                    svg,
                    r##"<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="700" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" fill="#1E1915" text-anchor="middle">{fret_str}</text>"##,
                    cx,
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

/// Render a single harmonic ribbon cell (chromesthesia-colored strip; mutually exclusive name vs Roman numeral).
fn render_ribbon_segments(slots: &[ChordSlotData], _compact_deg: bool) -> String {
    let mut s = String::new();
    for slot in slots {
        let weight = slot.dur_key.max(1);
        let accent = syllable_bg(slot.syllable);
        let tint = syllable_tint(slot.syllable);
        let ink = syllable_ink(slot.syllable);
        let name_html = if slot.label.is_empty() {
            slot.degree_html.clone()
        } else {
            escape_html(&slot.label)
        };
        let deg_html = if slot.degree_html.is_empty() {
            name_html.clone()
        } else {
            slot.degree_html.clone()
        };
        let _ = write!(
            s,
            r#"<div class="rib-seg" style="flex:{weight} 1 0;background:{tint};border-top-color:{accent};color:{ink}"><span class="rib-name">{name_html}</span><span class="rib-roman">{deg_html}</span></div>"#
        );
    }
    s
}

fn render_lyric_flex(tokens: &[LyricTokenData]) -> String {
    let mut s = String::new();
    for tok in tokens {
        let weight = tok.dur_key.max(1);
        match &tok.text {
            Some(word) => {
                let _ = write!(
                    s,
                    r#"<span class="l-word" style="flex:{weight} 0 auto">{}</span>"#,
                    escape_html(word)
                );
            }
            None => {
                let _ = write!(s, r#"<span class="l-rest" style="flex:{weight} 1 0"></span>"#);
            }
        }
    }
    s
}

/// Exact beat-positioned lyric track using each entry's true `in_bar_pos / bar_units`
/// (true 0%–100% beat grid matching `render_tab_svg` and `render_beat_grid`).
fn render_lyric_beat_positioned(bar: &model::TabBar) -> String {
    let mut s = String::new();
    let bar_units = bar.bar_units().0.max(0.001);
    if let Some(lyrics_lane) = bar.get_lane_of_kind(model::LaneKind::Lyrics, None) {
        for entry in &lyrics_lane.entries {
            let dur = Units::from(entry.proto().duration()).0;
            if dur <= 0.0001 {
                continue;
            }
            if let ProtoEntry::Lyric(LyricEntry::Word(word, _)) = entry.proto() {
                if word.text.is_empty() {
                    continue;
                }
                let frac = (entry.props.in_bar_pos.0 / bar_units).clamp(0.0, 0.94);
                let left_pct = frac * 100.0;
                let fast_cls = if (dur / bar_units) <= 0.085 {
                    " l-fast"
                } else {
                    ""
                };
                let _ = write!(
                    s,
                    r#"<span class="l-pos{fast_cls}" style="left:{left_pct:.3}%">{}</span>"#,
                    escape_html(&word.text)
                );
            }
        }
    }
    s
}

/// Subtle vertical beat guides + jazz rhythm slashes (`/ / / /`) on the true 0%–100% beat grid.
fn render_beat_grid(beats: usize) -> String {
    let beats = beats.max(1);
    let mut s = String::from(r#"<div class="deck-beat-grid" aria-hidden="true">"#);
    for b in 0..beats {
        let left_pct = (b as f32 / beats as f32) * 100.0;
        let line_cls = if b == 0 { "deck-beat-mark first" } else { "deck-beat-mark" };
        let _ = write!(
            s,
            r#"<span class="{line_cls}" style="left:{left_pct:.3}%"><span class="deck-beat-slash"></span></span>"#
        );
    }
    s.push_str("</div>");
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

    // Build Repeat / Near-Repeat Deduplication Plan across Form steps
    let unrolled_repeat_plans = compute_unrolled_repeat_plans(&unrolled_groups, meta);
    let has_any_repeat_link = unrolled_repeat_plans
        .iter()
        .any(|p| !matches!(p, UnrolledRepeatPlan::Standalone));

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
    let fonts_dir = if opts.back_href.is_some() {
        "../fonts"
    } else {
        "fonts"
    };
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
    --chord-font: "PetalumaChord", cursive, sans-serif;
  }}
  @font-face {{
    font-family: "B612Chord";
    src: url("{fonts_dir}/B612-Bold.woff2") format("woff2"),
         url("{fonts_dir}/B612-Bold.ttf") format("truetype");
    font-weight: 700;
    font-style: normal;
    font-display: swap;
  }}
  @font-face {{
    font-family: "EdwinChord";
    src: url("{fonts_dir}/Edwin-Bold.otf") format("opentype");
    font-weight: 700;
    font-style: normal;
    font-display: swap;
  }}
  @font-face {{
    font-family: "PetalumaChord";
    src: url("{fonts_dir}/PetalumaScript.otf") format("opentype");
    font-weight: 400 700;
    font-style: normal;
    font-display: swap;
  }}
  body[data-chord-font="b612"] {{ --chord-font: "B612Chord", -apple-system, sans-serif; }}
  body[data-chord-font="edwin"] {{ --chord-font: "EdwinChord", Georgia, serif; }}
  body[data-chord-font="petaluma"] {{ --chord-font: "PetalumaChord", cursive, sans-serif; }}

  .rib-name, .rib-roman, .palette-name, .palette-deg, .ic-chip {{
    font-family: var(--chord-font);
    font-synthesis: none;
  }}
  .rib-name, .rib-roman, .palette-name, .ic-chip {{
    font-weight: 700;
    letter-spacing: 0.01em;
  }}
  body[data-chord-font="petaluma"] .rib-name,
  body[data-chord-font="petaluma"] .palette-name {{
    font-weight: 400;
    letter-spacing: 0.02em;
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

  /* Quiet Monochrome Form Roadmap (sticky top bar) */
  .form-strip {{
    position: sticky;
    top: 0;
    z-index: 30;
    background: rgba(252, 249, 244, 0.96);
    backdrop-filter: blur(6px);
    -webkit-backdrop-filter: blur(6px);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 5px;
    padding: 8px 0;
    border-bottom: 1px solid var(--hairline);
    margin-bottom: 14px;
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
    align-items: center;
    gap: 4px;
    position: relative;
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
    transition: all 0.12s ease;
  }}
  .form-stepper button:hover {{ color: var(--ink); background: #FFFFFF; }}
  .form-stepper button.active {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}
  .form-stepper-sep {{
    width: 1px;
    height: 14px;
    background: var(--hairline-strong);
    margin: 0 3px;
  }}
  #btn-display-pop {{
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 3px 6px;
  }}
  #btn-display-pop svg {{
    width: 15px;
    height: 15px;
    display: block;
  }}
  /* Collapsible Display & View drawer bar (hidden by default, expands cleanly under Form!) */
  .controls-drawer {{
    display: none;
    flex-direction: column;
    gap: 8px;
    padding: 8px 12px;
    background: #FFFFFF;
    border: 1px solid var(--hairline);
    border-radius: 8px;
    margin-bottom: 12px;
  }}
  body.show-controls .controls-drawer {{
    display: flex;
  }}
  .drawer-main-row {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 12px;
    width: 100%;
  }}
  .drawer-font-row {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 14px;
    padding-top: 7px;
    border-top: 1px solid var(--hairline);
    width: 100%;
  }}
  .font-picker-group {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }}
  .drawer-kicker {{
    font-size: 10.5px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--quiet);
    margin-right: 2px;
  }}
  .controls-drawer .util-btn.partial {{
    border-color: #26201C;
    color: var(--ink);
    background: #EFE9DF;
  }}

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
  .deck-section[data-sec-tab="off"] .tab-strip {{ display: none; }}
  body.hide-tabs .view-ribbons .tab-strip,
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
    padding: 2px 0;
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
    cursor: pointer;
  }}
  .deck-title-num {{
    font-size: 11px;
    font-weight: 700;
    color: var(--quiet);
    margin-left: 4px;
    letter-spacing: 0.02em;
  }}
  .deck-section.focused .deck-title-group h2,
  .deck-section.focused .deck-title-num {{
    color: var(--ink);
  }}

  /* =========================================================
     REPEAT DEDUPLICATION & NEAR-REPEAT DIFFING (STRICT MONOCHROME)
     ========================================================= */
  .rep-sign-svg {{
    width: 10px;
    height: 17px;
    flex-shrink: 0;
    color: var(--muted);
    opacity: 0.85;
  }}
  .repeat-twins-bar {{
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-left: 4px;
    padding: 1px 6px;
    border-radius: 5px;
    background: #F4EFE7;
    border: 1px solid var(--hairline);
    font-size: 11px;
    font-weight: 700;
    color: var(--muted);
    vertical-align: 1px;
  }}
  .repeat-twins-bar .rep-sign-svg {{
    width: 8px;
    height: 13px;
  }}
  .repeat-eq-lbl {{
    font-weight: 800;
    color: var(--muted);
    letter-spacing: 0.01em;
  }}
  .repeat-twin-chip {{
    appearance: none;
    background: #FFFFFF;
    border: 1px solid var(--hairline-strong);
    border-radius: 4px;
    padding: 0 6px;
    font-size: 10.5px;
    font-weight: 700;
    line-height: 1.5;
    color: var(--ink);
    cursor: pointer;
    transition: background 0.12s ease, color 0.12s ease, border-color 0.12s ease;
  }}
  .repeat-twin-chip:hover {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}

  /* Collapsed Exact-Repeat Placeholder Card */
  .deck-section > .repeat-placeholder {{
    display: none;
  }}
  body:not(.expand-repeats) .deck-section[data-repeat-state="collapsed"] {{
    margin-bottom: 14px;
  }}
  body:not(.expand-repeats) .deck-section[data-repeat-state="collapsed"] > .deck-header,
  body:not(.expand-repeats) .deck-section[data-repeat-state="collapsed"] > .deck-stage {{
    display: none;
  }}
  body:not(.expand-repeats) .deck-section[data-repeat-state="collapsed"] > .repeat-placeholder {{
    display: flex;
  }}
  .repeat-placeholder {{
    appearance: none;
    width: 100%;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 9px 12px;
    background: #FAF6F0;
    border: 1px dashed rgba(90, 72, 56, 0.34);
    border-radius: 9px;
    color: var(--ink);
    font-family: inherit;
    text-align: left;
    cursor: pointer;
    transition: background 0.14s ease, border-color 0.14s ease, box-shadow 0.14s ease;
  }}
  .repeat-placeholder:hover {{
    background: #FFFFFF;
    border-style: solid;
    border-color: #26201C;
    box-shadow: 0 3px 12px rgba(40, 28, 18, 0.08);
  }}
  .deck-section.focused > .repeat-placeholder {{
    border-style: solid;
    border-color: #26201C;
    background: #FFFFFF;
  }}
  .rp-left {{
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 7px 9px;
    min-width: 0;
  }}
  .rp-title {{
    font-size: 12px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.09em;
    color: var(--ink);
    white-space: nowrap;
  }}
  .rp-num {{
    font-size: 11px;
    font-weight: 700;
    color: var(--muted);
    margin-left: 3px;
  }}
  .rp-badge {{
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 1px 8px;
    border-radius: 999px;
    background: #EDE6DC;
    border: 1px solid var(--hairline);
    font-size: 11px;
    font-weight: 700;
    color: var(--ink);
    white-space: nowrap;
  }}
  .rp-preview {{
    font-size: 11.5px;
    font-weight: 500;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 420px;
  }}
  .rp-right {{
    display: inline-flex;
    align-items: center;
    gap: 7px;
    flex-shrink: 0;
  }}
  .rp-action {{
    font-size: 11px;
    font-weight: 700;
    color: var(--muted);
    padding: 2px 8px;
    border-radius: 5px;
    border: 1px solid var(--hairline-strong);
    background: #FFFFFF;
    transition: background 0.12s ease, color 0.12s ease, border-color 0.12s ease;
  }}
  .repeat-placeholder:hover .rp-action {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}

  /* Near-Repeat Section Badge, Folded Identical Phrase Strips & Differing Bar Markers */
  .near-repeat-badge {{
    appearance: none;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 1px 8px;
    border-radius: 5px;
    background: #F4EFE7;
    border: 1px solid var(--hairline-strong);
    font-family: inherit;
    font-size: 11px;
    font-weight: 700;
    color: var(--ink);
    cursor: pointer;
    transition: background 0.12s ease, color 0.12s ease;
  }}
  .near-repeat-badge:hover {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}
  .deck-fold-btn {{
    appearance: none;
    background: #FFFFFF;
    border: 1px solid var(--hairline-strong);
    border-radius: 5px;
    padding: 2px 8px;
    font-size: 10.5px;
    font-weight: 700;
    color: var(--muted);
    cursor: pointer;
  }}
  .deck-fold-btn:hover {{
    color: var(--ink);
    border-color: var(--ink);
  }}
  .phrase-fold-group + .deck-phrase,
  .deck-phrase + .phrase-fold-group,
  .phrase-fold-group + .phrase-fold-group {{
    border-top: 1px solid rgba(90, 72, 56, 0.10);
  }}
  .phrase-fold-group[data-folded="true"] > .phrase-fold-body {{
    display: none;
  }}
  .phrase-fold-group[data-folded="false"] > .phrase-repeat-strip {{
    display: none;
  }}
  body.expand-repeats .phrase-fold-group > .phrase-repeat-strip,
  body.expand-repeats .deck-fold-btn {{
    display: none !important;
  }}
  body.expand-repeats .phrase-fold-group > .phrase-fold-body {{
    display: block !important;
  }}
  .phrase-repeat-strip {{
    appearance: none;
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 7px 12px;
    background: #FAF6F0;
    border: none;
    color: var(--muted);
    font-family: inherit;
    text-align: left;
    cursor: pointer;
    transition: background 0.12s ease, color 0.12s ease;
  }}
  .phrase-repeat-strip:hover {{
    background: #F2ECE2;
    color: var(--ink);
  }}
  .prs-left {{
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 8px;
    min-width: 0;
  }}
  .phrase-repeat-strip .rep-sign-svg {{
    width: 8px;
    height: 14px;
  }}
  .prs-range {{
    font-size: 11px;
    font-weight: 800;
    color: var(--ink);
    white-space: nowrap;
  }}
  .prs-cue {{
    font-size: 11.5px;
    font-weight: 500;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 440px;
  }}
  .prs-right {{
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }}
  .prs-action {{
    font-size: 10.5px;
    font-weight: 700;
    color: var(--muted);
    padding: 1px 6px;
    border-radius: 4px;
    border: 1px solid var(--hairline-strong);
    background: #FFFFFF;
  }}
  .phrase-repeat-strip:hover .prs-action {{
    color: var(--ink);
    border-color: var(--ink);
  }}
  .deck-bar-chords-above.is-diff-chords {{
    position: relative;
    align-items: center;
  }}
  .diff-bar-tag {{
    margin-left: auto;
    margin-right: 3px;
    padding: 0 4px;
    border-radius: 3px;
    background: #26201C;
    color: #FCF9F4;
    font-size: 9.5px;
    font-weight: 800;
    line-height: 1.45;
    letter-spacing: 0.02em;
    flex-shrink: 0;
  }}
  .deck-bar.is-diff-bar {{
    box-shadow: inset 0 -2.5px 0 #26201C;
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
  .deck-step-pill {{
    appearance: none;
    background: #F4EFE7;
    border: 1px solid var(--hairline);
    border-radius: 5px;
    padding: 2px 9px;
    font-size: 11.5px;
    font-weight: 700;
    color: var(--muted);
    cursor: pointer;
  }}
  .deck-step-pill:hover {{
    color: var(--ink);
    border-color: var(--hairline-strong);
    background: #ECE5DA;
  }}
  .deck-step-pill.active {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}
  .deck-tab-btn {{
    appearance: none;
    background: transparent;
    border: 1px dashed var(--hairline-strong);
    border-radius: 5px;
    padding: 2px 7px;
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.04em;
    color: var(--muted);
    cursor: pointer;
    margin-right: 4px;
  }}
  .deck-tab-btn:hover {{
    color: var(--ink);
    border-style: solid;
    border-color: var(--ink);
  }}
  .deck-tab-btn.active {{
    background: #26201C;
    color: #FCF9F4;
    border-style: solid;
    border-color: #26201C;
  }}
  body:not(.show-controls) .deck-tab-btn {{
    display: none;
  }}
  .util-btn.partial {{
    border-color: #26201C;
    color: var(--ink);
    background: #EFE9DF;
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
    overflow: hidden;
    padding: 0;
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
    overflow: hidden;
    padding: 0;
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
    padding: 7px 12px 5px;
    background: #FAF7F2;
    border-bottom: 1px solid var(--hairline);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }}
  body.deck-fanout .fanout-badge {{ display: block; }}
  .deck-unrolled {{ display: block; position: relative; }}
  .deck-unrolled.has-repeat-links {{ padding-left: 24px; }}
  body.expand-repeats .deck-unrolled.has-repeat-links {{ padding-left: 24px; }}
  .repeat-links-svg {{
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    overflow: visible;
    z-index: 8;
  }}
  .rlink-group {{
    color: rgba(58, 44, 32, 0.44);
    transition: color 0.14s ease;
  }}
  .rlink-group.rlink-active {{
    color: #26201C;
  }}
  .rlink-stroke {{
    fill: none;
    stroke: currentColor;
    stroke-width: 1.85;
    stroke-linecap: round;
    stroke-linejoin: round;
    transition: stroke-width 0.14s ease;
  }}
  .rlink-group.is-near .rlink-stroke {{
    stroke-dasharray: 5 3.5;
  }}
  .rlink-group.rlink-active .rlink-stroke {{
    stroke-width: 2.45;
  }}
  .rlink-fill {{
    fill: currentColor;
  }}
  .rlink-hit {{
    fill: none;
    stroke: transparent;
    stroke-width: 14;
    pointer-events: stroke;
    cursor: pointer;
  }}
  .deck-section.repeat-peer-hl .deck-card {{
    border-color: #26201C;
    box-shadow: 0 4px 18px rgba(40, 28, 18, 0.12);
  }}
  .deck-section.repeat-peer-hl > .repeat-placeholder {{
    border-style: solid;
    border-color: #26201C;
    background: #FFFFFF;
    box-shadow: 0 3px 12px rgba(40, 28, 18, 0.10);
  }}
  .deck-section.repeat-peer-hl .deck-title-group h2,
  .deck-section.repeat-peer-hl .deck-title-num {{
    color: var(--ink);
  }}
  .deck-phrase {{
    padding: 10px 12px;
    background: #FFFFFF;
    margin: 0;
  }}
  .deck-phrase + .deck-phrase {{
    border-top: 1px solid rgba(90, 72, 56, 0.06);
  }}
  .deck-phrase.phrase-even {{
    background: #FAF8F5;
  }}
  .deck-section[data-sec-tab="on"] .deck-phrase {{
    padding: 13px 12px 12px;
  }}
  .deck-phrase-grid {{
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
  }}
  /* Chord / Roman label row sitting cleanly ABOVE the colored bar (outside the bar!) */
  .deck-phrase-chords {{
    margin-bottom: 2px;
  }}
  body[data-chord-mode="off"] .deck-phrase-chords {{
    display: none;
  }}
  .deck-bar-chords-above {{
    display: flex;
    padding: 0;
    min-width: 0;
  }}
  .deck-phrase .tab-strip {{
    border: 1px solid var(--hairline);
    border-radius: 6px;
    overflow: hidden;
    margin-bottom: 3px;
  }}
  /* Unified color-backed bar — identical geometry in all 3 chord display modes */
  .deck-bars-row {{
    border-radius: 6px;
    overflow: hidden;
    border: 1px solid var(--hairline);
  }}
  .deck-bar {{
    position: relative;
    height: 34px;
    border-right: 1px solid rgba(90, 72, 56, 0.18);
  }}
  .deck-bars-row.no-lyrics {{
    border: none;
    border-radius: 3px;
  }}
  .deck-bars-row.no-lyrics .deck-bar {{
    height: 5px;
    border-right: 1px solid rgba(255, 255, 255, 0.85);
  }}
  .deck-bars-row.no-lyrics .deck-bg-seg {{
    border-top-width: 5px;
    border-right-color: rgba(255, 255, 255, 0.65);
  }}
  .deck-bars-row.no-lyrics .deck-beat-mark {{
    top: 0;
    border-left-color: rgba(255, 255, 255, 0.55);
  }}
  body.show-beat-slashes .deck-bars-row.no-lyrics {{
    border: 1px solid var(--hairline);
    border-radius: 5px;
  }}
  body.show-beat-slashes .deck-bars-row.no-lyrics .deck-bar {{
    height: 16px;
    border-right: 1px solid rgba(90, 72, 56, 0.18);
  }}
  body.show-beat-slashes .deck-bars-row.no-lyrics .deck-bg-seg {{
    border-top-width: 2.5px;
  }}
  .deck-bar:last-child {{ border-right: none; }}
  .deck-bar-bg {{
    position: absolute;
    inset: 0;
    display: flex;
    pointer-events: none;
    z-index: 0;
  }}
  .deck-bg-seg {{
    border-top: 2.5px solid transparent;
    border-right: 1px dashed rgba(90, 72, 56, 0.14);
  }}
  .deck-bg-seg:last-child {{ border-right: none; }}
  .deck-beat-grid {{
    position: absolute;
    inset: 0;
    pointer-events: none;
    z-index: 1;
  }}
  .deck-beat-mark {{
    position: absolute;
    top: 2.5px;
    bottom: 0;
    border-left: 1px dashed rgba(90, 72, 56, 0.18);
  }}
  .deck-beat-mark.first {{
    border-left: none;
  }}
  .deck-beat-slash {{
    display: none;
    position: absolute;
    top: 4px;
    left: 2px;
    width: 2.2px;
    height: 7px;
    background: rgba(90, 72, 56, 0.36);
    border-radius: 1px;
    transform: skewX(-24deg);
  }}
  body.show-beat-slashes .deck-beat-slash {{ display: block; }}
  /* Mutually exclusive chord name vs Jazz Roman numeral display */
  .rib-roman {{
    display: none;
    font-size: 12px;
    font-weight: 800;
    letter-spacing: -0.01em;
    white-space: nowrap;
  }}
  .hskel-phrase .rib-roman {{ font-size: 11px; }}
  .hskel-phrase .rib-var-line .rib-roman {{ font-size: 9.8px; }}
  .deck-ch-seg .rib-roman {{ font-size: 12px; }}
  body[data-chord-mode="roman"] .rib-name {{ display: none; }}
  body[data-chord-mode="roman"] .rib-roman {{ display: inline; }}
  .deck-ch-seg {{
    padding: 0 3px;
    display: flex;
    align-items: baseline;
    min-width: 0;
    overflow: hidden;
  }}
  .deck-ch-seg .rib-name {{ font-size: 12px; }}
  .deck-bar-lyrics {{
    position: relative;
    z-index: 2;
    height: 100%;
  }}
  .deck-bar-lyrics .l-pos {{
    position: absolute;
    top: 52%;
    transform: translateY(-50%);
    font-size: 12px;
    font-weight: 500;
    color: #1D1713;
    white-space: nowrap;
    line-height: 1;
    padding-left: 3px;
  }}
  body.show-beat-slashes .deck-bar-lyrics .l-pos {{
    top: 64%;
  }}
  .deck-bar-lyrics .l-pos.l-fast {{
    letter-spacing: -0.02em;
  }}
  .deck-flow-footer {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 0;
    padding: 7px 12px 8px;
    border-top: 1px solid var(--hairline);
    background: #FFFFFF;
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
    grid-template-columns: minmax(236px, 23.5%) 1fr;
    gap: 18px;
    align-items: stretch;
    min-height: calc(100vh - 150px);
  }}
  body.hide-overview .hybrid-layout {{
    grid-template-columns: 1fr;
  }}
  body.hide-overview .hybrid-rail {{
    display: none;
  }}
  .hybrid-rail {{
    min-width: 0;
    display: flex;
    flex-direction: column;
  }}
  .hybrid-rail-sticky {{
    position: sticky;
    top: 50px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: calc(100vh - 64px);
    overflow-y: auto;
    padding-right: 2px;
  }}
  .rail-empty-tail {{
    flex: 1 1 auto;
    min-height: 48px;
    cursor: pointer;
  }}
  .hybrid-stage .deck-unrolled .deck-header,
  .hybrid-stage .deck-unrolled .deck-card {{
    cursor: pointer;
  }}
  .hybrid-stage .deck-unrolled .deck-card:hover {{
    border-color: rgba(38, 32, 28, 0.45);
  }}
  .rail-controls-head {{
    font-size: 10px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--quiet);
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
    align-items: center;
    justify-content: space-between;
    margin-bottom: 5px;
    gap: 6px;
  }}
  .hskel-pills {{
    display: inline-flex;
    gap: 3px;
  }}
  .hskel-pill {{
    appearance: none;
    background: #F4EFE7;
    border: 1px solid var(--hairline);
    border-radius: 4px;
    padding: 0 5px;
    font-size: 10px;
    font-weight: 700;
    line-height: 1.55;
    color: var(--muted);
    cursor: pointer;
  }}
  .hskel-pill:hover {{
    color: var(--ink);
    border-color: var(--hairline-strong);
    background: #EAE2D6;
  }}
  .hskel-pill.active {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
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
  body.stand-mode .controls-drawer,
  body.stand-mode #btn-display-pop,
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
    appearance: none;
    background: #26201C;
    color: #FCF9F4;
    border: none;
    border-radius: 999px;
    padding: 3px 10px;
    font-size: 11px;
    font-weight: 700;
    cursor: pointer;
    margin-left: 4px;
  }}
  .stand-exit-btn:hover {{
    background: #3D342E;
  }}
  body.stand-mode .stand-exit-btn {{ display: inline-flex; align-items: center; gap: 4px; }}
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
    .skel-layout, .hybrid-layout {{ grid-template-columns: 1fr; min-height: 0; }}
    .skel-rail, .hybrid-rail-sticky {{ position: static; height: auto; max-height: none; }}
    .rail-empty-tail {{ display: none; }}
  }}
  @media print {{
    @page {{ size: auto; margin: 9mm; }}
    body {{
      background: #FFFFFF;
      padding: 0;
      -webkit-print-color-adjust: exact;
      print-color-adjust: exact;
    }}
    .controls, .controls-drawer, .form-stepper, .deck-toolbar, .deck-tabs, .deck-peek, .back-link, .deck-flow-footer, .stand-exit-btn, .rp-action, .prs-action {{ display: none !important; }}
    .sheet {{ max-width: none; }}
    .rib-section, .phrase, .stanza, .skel-card {{ break-inside: avoid; }}
    .l-word {{ font-size: 11.5px; }}
    .rib-name {{ font-size: 11.5px; }}
    .tab-svg {{ height: 50px; }}
  }}
</style>
</head>
<body data-view="hybrid" data-chord-mode="name" data-chord-font="petaluma" class="hide-tabs unroll-form">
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
      <button type="button" class="stand-exit-btn" title="Exit Stand Mode (F or Esc)" onclick="toggleStandMode()">✕ Exit Stand Mode</button>
    </div>
  </header>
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
    );

    // Top Quiet Monochrome Form Roadmap (natural musical naming: Intro, Verse 1, Verse 2, ...)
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
    let tab_btn = if has_any_tab {
        r#"<button type="button" class="util-btn" id="btn-tabs" onclick="toggleTabs()">TAB Segments</button>"#
    } else {
        ""
    };
    let _ = write!(
        html,
        r#"<span class="form-stepper">
      <button type="button" id="btn-display-pop" title="Expand Display &amp; View settings" onclick="toggleControlsDrawer()" aria-label="Display &amp; View settings"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg></button>
    </span></nav>
  <div class="controls-drawer" id="controls-drawer" aria-label="Display &amp; View Settings">
    <div class="drawer-main-row">
      <div class="drawer-left">
        <button type="button" class="util-btn active" id="btn-overview" title="Show / hide Harmonic Overview" onclick="toggleOverview()">Overview</button>
      </div>
      <div class="mode-tabs" role="group" aria-label="Chord display">
        <button type="button" class="mode-tab active" data-cmode="name" onclick="setChordMode('name')">Chords</button>
        <button type="button" class="mode-tab" data-cmode="roman" onclick="setChordMode('roman')">Roman (I–V)</button>
        <button type="button" class="mode-tab" data-cmode="off" onclick="setChordMode('off')">Colors Only</button>
      </div>
      <div class="util-btns">
        <button type="button" class="util-btn active" id="btn-dedup" title="Collapse repeated identical sections &amp; phrases into linked placeholders" onclick="toggleDedup()">Deduplicate</button>
        <button type="button" class="util-btn" id="btn-beat-slashes" onclick="toggleBeatSlashes()">Beat Slashes</button>
        <button type="button" class="util-btn" id="btn-chords" onclick="toggleChords()">Chord Chart</button>
        {tab_btn}
        <button type="button" class="util-btn" id="btn-stand" title="Distraction-free play-along mode (F)" onclick="toggleStandMode()">Stand Mode</button>
        <button type="button" class="util-btn" onclick="window.print()">Print / PDF</button>
      </div>
    </div>
    <div class="drawer-font-row">
      <div class="font-picker-group" role="group" aria-label="Chord Font">
        <span class="drawer-kicker">Chord Font</span>
        <div class="mode-tabs">
          <button type="button" class="mode-tab active" data-cfont="petaluma" onclick="setChordFont('petaluma')">Petaluma</button>
          <button type="button" class="mode-tab" data-cfont="b612" onclick="setChordFont('b612')">B612</button>
          <button type="button" class="mode-tab" data-cfont="edwin" onclick="setChordFont('edwin')">Edwin</button>
        </div>
      </div>
    </div>
  </div>
"#,
    );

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
      <aside class="hybrid-rail" aria-label="Harmonic Ribbon Overview" onclick="onRailEmptyClick(event)">
        <div class="hybrid-rail-sticky">
        <div class="hybrid-rail-head"><span>Harmonic Overview</span></div>
"#,
    );
    for sec_id in &unique_section_ids {
        if let Some(rounds_list) = section_rounds_bars.get(sec_id) {
            render_hybrid_skeleton_card(&mut html, sec_id, rounds_list, &form_steps);
        }
    }
    let unroll_link_cls = if has_any_repeat_link {
        " has-repeat-links"
    } else {
        ""
    };
    let _ = write!(
        html,
        r#"        </div>
        <div class="rail-empty-tail" title="Click empty space for next section (→)"></div>
      </aside>
      <main class="hybrid-stage" aria-label="Song Sections in Form Order">
        <div class="deck-unrolled{unroll_link_cls}">
          <svg class="repeat-links-svg" id="repeat-links-svg" aria-hidden="true"></svg>
"#
    );
    for (idx, (step, bars)) in unrolled_groups.iter().enumerate() {
        render_unrolled_step(
            &mut html,
            step,
            bars,
            &form_steps,
            &unrolled_repeat_plans[idx],
            meta,
            cols,
        );
    }
    html.push_str("        </div>\n      </main>\n    </div>\n  </div>\n");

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
      <button type="button" class="util-btn" id="btn-unroll" title="Unroll all sections top-to-bottom in Form playback order" onclick="toggleUnroll()">Unroll Form</button>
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
    scheduleRepeatLinksRedraw();
  }

  function setChordMode(mode) {
    document.body.dataset.chordMode = mode;
    document.querySelectorAll('[data-cmode]').forEach(b => {
      b.classList.toggle('active', b.dataset.cmode === mode);
    });
  }

  function setChordFont(fontKey) {
    document.body.dataset.chordFont = fontKey;
    document.querySelectorAll('[data-cfont]').forEach(b => {
      b.classList.toggle('active', b.dataset.cfont === fontKey);
    });
    try { localStorage.setItem('songbook_chord_font', fontKey); } catch (_) {}
  }

  function toggleBeatSlashes() {
    document.body.classList.toggle('show-beat-slashes');
    document.getElementById('btn-beat-slashes')?.classList.toggle('active');
  }

  function activeDeckContainer() {
    return document.body.classList.contains('unroll-form')
      ? '.hybrid-stage .deck-unrolled'
      : '.hybrid-stage .deck-grouped';
  }

  function syncGlobalTabBtn() {
    const secs = Array.from(document.querySelectorAll(`${activeDeckContainer()} .deck-section[data-sec-tab]`));
    const btn = document.getElementById('btn-tabs');
    if (!btn || !secs.length) return;
    const onCount = secs.filter(s => s.dataset.secTab === 'on').length;
    btn.classList.toggle('active', onCount === secs.length);
    btn.classList.toggle('partial', onCount > 0 && onCount < secs.length);
    document.body.classList.toggle('hide-tabs', onCount === 0);
  }

  function toggleTabs() {
    const activeSecs = Array.from(document.querySelectorAll(`${activeDeckContainer()} .deck-section[data-sec-tab]`));
    if (!activeSecs.length) return;
    const allOn = activeSecs.every(s => s.dataset.secTab === 'on');
    const nextState = allOn ? 'off' : 'on';
    document.querySelectorAll('.hybrid-stage .deck-section[data-sec-tab]').forEach(s => {
      s.dataset.secTab = nextState;
      s.querySelector('.deck-tab-btn')?.classList.toggle('active', nextState === 'on');
    });
    syncGlobalTabBtn();
    scheduleRepeatLinksRedraw();
  }

  function toggleSectionTab(secId) {
    const grpSecs = Array.from(document.querySelectorAll(`.hybrid-stage .deck-grouped .deck-section[data-deck-section="${CSS.escape(secId)}"][data-sec-tab]`));
    const nextState = (grpSecs[0]?.dataset.secTab === 'on') ? 'off' : 'on';
    document.querySelectorAll(`.hybrid-stage .deck-section[data-deck-section="${CSS.escape(secId)}"][data-sec-tab]`).forEach(sec => {
      sec.dataset.secTab = nextState;
      sec.querySelector('.deck-tab-btn')?.classList.toggle('active', nextState === 'on');
    });
    syncGlobalTabBtn();
    scheduleRepeatLinksRedraw();
  }

  function toggleUnrollTab(ord) {
    const sec = document.querySelector(`.hybrid-stage .deck-unrolled .deck-section[data-unroll-step="${ord}"][data-sec-tab]`);
    if (!sec) return;
    const nextState = sec.dataset.secTab === 'on' ? 'off' : 'on';
    sec.dataset.secTab = nextState;
    sec.querySelector('.deck-tab-btn')?.classList.toggle('active', nextState === 'on');
    syncGlobalTabBtn();
    scheduleRepeatLinksRedraw();
  }

  function toggleUnroll() {
    document.body.classList.toggle('unroll-form');
    document.getElementById('btn-unroll')?.classList.toggle('active');
    syncGlobalTabBtn();
    scheduleRepeatLinksRedraw();
  }

  function toggleOverview() {
    document.body.classList.toggle('hide-overview');
    const visible = !document.body.classList.contains('hide-overview');
    document.getElementById('btn-overview')?.classList.toggle('active', visible);
    scheduleRepeatLinksRedraw();
  }

  function toggleDedup() {
    document.body.classList.toggle('expand-repeats');
    const dedupOn = !document.body.classList.contains('expand-repeats');
    document.getElementById('btn-dedup')?.classList.toggle('active', dedupOn);
    scheduleRepeatLinksRedraw();
  }

  let activeHoverLinkKey = '';

  function setRepeatLinkHighlight(linkKey, on) {
    activeHoverLinkKey = on ? linkKey : '';
    document.querySelectorAll('#repeat-links-svg .rlink-group').forEach(g => {
      const match = (on && g.dataset.linkKey === linkKey) || g.dataset.focusedLink === 'true';
      g.classList.toggle('rlink-active', match);
    });
    document.querySelectorAll('.hybrid-stage .deck-unrolled .deck-section').forEach(sec => {
      if (!on || !linkKey) {
        sec.classList.remove('repeat-peer-hl');
        return;
      }
      const keys = (sec.dataset.linkKeys || '').split(',').filter(Boolean);
      sec.classList.toggle('repeat-peer-hl', keys.includes(linkKey));
    });
  }

  function hlRepeatPeer(ord, on) {
    const sec = document.querySelector(`.hybrid-stage .deck-unrolled .deck-section[data-unroll-step="${ord}"]`);
    if (!sec) return;
    const keys = (sec.dataset.linkKeys || '').split(',').filter(Boolean);
    if (!keys.length) return;
    setRepeatLinkHighlight(keys[0], on);
  }

  function clickRepeatConnector(linkKey) {
    if (linkKey.startsWith('exact:')) {
      const groupId = linkKey.slice(6);
      const members = Array.from(document.querySelectorAll(`.hybrid-stage .deck-unrolled .deck-section[data-repeat-group="${CSS.escape(groupId)}"]`));
      if (members.length < 2) return;
      const expIdx = members.findIndex(s => s.dataset.repeatState === 'expanded');
      const nextSec = members[(expIdx + 1) % members.length];
      const nextOrd = parseInt(nextSec.dataset.unrollStep, 10);
      swapRepeatTo(groupId, nextOrd, true, null);
    } else if (linkKey.startsWith('near:')) {
      const parts = linkKey.slice(5).split('->').map(x => parseInt(x, 10));
      const targetOrd = (activeStep === parts[1]) ? parts[0] : parts[1];
      selectStep(targetOrd);
    }
  }

  function drawRepeatConnectors() {
    const unrolled = document.querySelector('.hybrid-stage .deck-unrolled');
    const svg = document.getElementById('repeat-links-svg');
    if (!unrolled || !svg) return;
    if (unrolled.offsetParent === null) return;

    const secs = Array.from(unrolled.querySelectorAll('.deck-section'));
    secs.forEach(s => { s.dataset.linkKeys = ''; });
    const expandAll = document.body.classList.contains('expand-repeats');

    // Collect Exact-Repeat groups and Near-Repeat links
    const exactMap = new Map();
    const nearLinks = [];
    secs.forEach(sec => {
      const ord = parseInt(sec.dataset.unrollStep, 10);
      const gid = sec.dataset.repeatGroup;
      if (gid) {
        if (!exactMap.has(gid)) exactMap.set(gid, []);
        exactMap.get(gid).push(sec);
      }
      if (sec.dataset.nearRef !== undefined) {
        const refOrd = parseInt(sec.dataset.nearRef, 10);
        const refSec = secs.find(s => parseInt(s.dataset.unrollStep, 10) === refOrd);
        if (refSec) {
          nearLinks.push({ key: `near:${refOrd}->${ord}`, refSec, targetSec: sec });
        }
      }
    });

    const linkDescriptors = [];
    exactMap.forEach((members, gid) => {
      if (members.length < 2) return;
      const key = `exact:${gid}`;
      members.forEach(m => {
        m.dataset.linkKeys = m.dataset.linkKeys ? `${m.dataset.linkKeys},${key}` : key;
      });
      const sourceSec = expandAll
        ? members[0]
        : (members.find(s => s.dataset.repeatState === 'expanded') || members[0]);
      const targets = members.filter(s => s !== sourceSec);
      linkDescriptors.push({ key, kind: 'exact', members, sourceSec, targets });
    });

    nearLinks.forEach(nl => {
      [nl.refSec, nl.targetSec].forEach(m => {
        m.dataset.linkKeys = m.dataset.linkKeys ? `${m.dataset.linkKeys},${nl.key}` : nl.key;
      });
      linkDescriptors.push({
        key: nl.key,
        kind: 'near',
        members: [nl.refSec, nl.targetSec],
        sourceSec: nl.refSec,
        targets: [nl.targetSec],
      });
    });

    if (!linkDescriptors.length) {
      svg.innerHTML = '';
      unrolled.style.paddingLeft = '0px';
      return;
    }

    // First measure vertical intervals (header-to-placeholder / header-to-header) to pack lanes cleanly
    const measureSec = (sec, uRect) => {
      const collapsed = !expandAll && sec.dataset.repeatState === 'collapsed';
      if (collapsed) {
        const ph = sec.querySelector('.repeat-placeholder') || sec;
        const r = ph.getBoundingClientRect();
        const midY = (r.top + r.bottom) * 0.5 - uRect.top;
        return { collapsed: true, leftX: r.left - uRect.left, midY };
      }
      const card = sec.querySelector('.deck-card') || sec;
      const head = sec.querySelector('.deck-header h2') || sec.querySelector('.deck-header') || card;
      const cr = card.getBoundingClientRect();
      const hr = head.getBoundingClientRect();
      const midY = (hr.top + hr.bottom) * 0.5 - uRect.top;
      return { collapsed: false, leftX: cr.left - uRect.left, midY };
    };

    let uRect = unrolled.getBoundingClientRect();
    const measured = linkDescriptors.map(ld => {
      const srcM = measureSec(ld.sourceSec, uRect);
      const tgtMs = ld.targets.map(t => ({ sec: t, m: measureSec(t, uRect) }));
      let minY = srcM.midY;
      let maxY = srcM.midY;
      tgtMs.forEach(({ m }) => {
        minY = Math.min(minY, m.midY);
        maxY = Math.max(maxY, m.midY);
      });
      return { ...ld, srcM, tgtMs, minY, maxY, span: maxY - minY };
    });

    // Greedy interval lane assignment (shorter spans get inner lane 0 closest to cards)
    measured.sort((a, b) => a.span - b.span || a.minY - b.minY);
    const laneIntervals = [];
    measured.forEach(item => {
      let assigned = -1;
      for (let l = 0; l < laneIntervals.length; l++) {
        const overlaps = laneIntervals[l].some(([a, b]) => !(item.maxY + 6 < a || item.minY - 6 > b));
        if (!overlaps) {
          assigned = l;
          laneIntervals[l].push([item.minY, item.maxY]);
          break;
        }
      }
      if (assigned === -1) {
        assigned = laneIntervals.length;
        laneIntervals.push([[item.minY, item.maxY]]);
      }
      item.lane = assigned;
    });

    const numLanes = Math.max(1, laneIntervals.length);
    const desiredPad = 15 + numLanes * 9;
    if (Math.abs(parseFloat(unrolled.style.paddingLeft || '24') - desiredPad) > 0.5) {
      unrolled.style.paddingLeft = `${desiredPad}px`;
      uRect = unrolled.getBoundingClientRect();
      measured.forEach(item => {
        item.srcM = measureSec(item.sourceSec, uRect);
        item.tgtMs = item.targets.map(t => ({ sec: t, m: measureSec(t, uRect) }));
      });
    }

    const ns = 'http://www.w3.org/2000/svg';
    svg.innerHTML = '';

    measured.forEach(item => {
      const { key, kind, members, srcM, tgtMs, lane } = item;
      const cardLeft = srcM.leftX;
      const railX = Math.max(3, cardLeft - 11 - lane * 9);
      const r = 5;

      const sy = srcM.midY;
      const tickX = cardLeft - 4;
      let minY = sy;
      let maxY = sy;
      tgtMs.forEach(({ m }) => {
        minY = Math.min(minY, m.midY);
        maxY = Math.max(maxY, m.midY);
      });

      const dParts = [];
      const addAnchorBranch = (y, endX) => {
        if (Math.abs(y - minY) < 0.8 && maxY - minY > r * 2) {
          dParts.push(`M ${endX.toFixed(1)} ${y.toFixed(1)} L ${(railX + r).toFixed(1)} ${y.toFixed(1)} Q ${railX.toFixed(1)} ${y.toFixed(1)} ${railX.toFixed(1)} ${(y + r).toFixed(1)}`);
        } else if (Math.abs(y - maxY) < 0.8 && maxY - minY > r * 2) {
          dParts.push(`M ${railX.toFixed(1)} ${(y - r).toFixed(1)} Q ${railX.toFixed(1)} ${y.toFixed(1)} ${(railX + r).toFixed(1)} ${y.toFixed(1)} L ${endX.toFixed(1)} ${y.toFixed(1)}`);
        } else {
          dParts.push(`M ${railX.toFixed(1)} ${y.toFixed(1)} L ${endX.toFixed(1)} ${y.toFixed(1)}`);
        }
      };

      // 1. Single clean origin branch at the expanded section's header (no bottom tick)
      addAnchorBranch(sy, tickX);

      // 2. Continuous vertical spine from topmost header to bottommost placeholder/header
      if (maxY - minY > r * 2) {
        dParts.push(`M ${railX.toFixed(1)} ${(minY + r).toFixed(1)} L ${railX.toFixed(1)} ${(maxY - r).toFixed(1)}`);
      } else if (maxY > minY) {
        dParts.push(`M ${railX.toFixed(1)} ${minY.toFixed(1)} L ${railX.toFixed(1)} ${maxY.toFixed(1)}`);
      }

      // 3. Target branches curving right into each linked placeholder / near-repeat header
      const arrowPolys = [];
      tgtMs.forEach(({ m }) => {
        const ty = m.midY;
        const endX = m.leftX - 5;
        addAnchorBranch(ty, endX);
        const tipX = m.leftX - 2.2;
        const baseX = tipX - 5.2;
        arrowPolys.push(`${tipX.toFixed(1)},${ty.toFixed(1)} ${baseX.toFixed(1)},${(ty - 3.1).toFixed(1)} ${baseX.toFixed(1)},${(ty + 3.1).toFixed(1)}`);
      });

      const isFocused = members.some(m => parseInt(m.dataset.unrollStep, 10) === activeStep);
      const isHovered = activeHoverLinkKey === key;

      const g = document.createElementNS(ns, 'g');
      g.setAttribute('class', `rlink-group ${kind === 'near' ? 'is-near' : 'is-exact'}${(isFocused || isHovered) ? ' rlink-active' : ''}`);
      g.dataset.linkKey = key;
      g.dataset.focusedLink = isFocused ? 'true' : 'false';

      const dStr = dParts.join(' ');
      const visPath = document.createElementNS(ns, 'path');
      visPath.setAttribute('class', 'rlink-stroke');
      visPath.setAttribute('d', dStr);
      g.appendChild(visPath);

      // Origin anchor dot at the expanded section header
      const dot = document.createElementNS(ns, 'circle');
      dot.setAttribute('class', 'rlink-fill');
      dot.setAttribute('cx', tickX.toFixed(1));
      dot.setAttribute('cy', sy.toFixed(1));
      dot.setAttribute('r', '2.6');
      g.appendChild(dot);

      // Target arrowheads pointing straight into the linked placeholder(s)
      arrowPolys.forEach(pts => {
        const poly = document.createElementNS(ns, 'polygon');
        poly.setAttribute('class', 'rlink-fill');
        poly.setAttribute('points', pts);
        g.appendChild(poly);
      });

      // Wide invisible hit path so hovering/clicking the line highlights & swaps linked sections
      const hitPath = document.createElementNS(ns, 'path');
      hitPath.setAttribute('class', 'rlink-hit');
      hitPath.setAttribute('d', dStr);
      hitPath.addEventListener('mouseenter', () => setRepeatLinkHighlight(key, true));
      hitPath.addEventListener('mouseleave', () => setRepeatLinkHighlight(key, false));
      hitPath.addEventListener('click', (ev) => {
        ev.stopPropagation();
        clickRepeatConnector(key);
      });
      g.appendChild(hitPath);

      svg.appendChild(g);
    });
  }

  let repeatRedrawRaf = 0;
  function scheduleRepeatLinksRedraw() {
    if (repeatRedrawRaf) cancelAnimationFrame(repeatRedrawRaf);
    repeatRedrawRaf = requestAnimationFrame(() => {
      repeatRedrawRaf = 0;
      drawRepeatConnectors();
    });
  }

  function expandRepeatGroupMember(groupId, targetOrd) {
    const members = Array.from(document.querySelectorAll(`.hybrid-stage .deck-unrolled .deck-section[data-repeat-group="${CSS.escape(groupId)}"]`));
    if (!members.length) return;
    const targetSec = members.find(s => parseInt(s.dataset.unrollStep, 10) === targetOrd);
    if (!targetSec) return;
    const targetLbl = targetSec.dataset.stepLabel || '';
    members.forEach(sec => {
      const ord = parseInt(sec.dataset.unrollStep, 10);
      const isTarget = ord === targetOrd;
      sec.dataset.repeatState = isTarget ? 'expanded' : 'collapsed';
      if (!isTarget) {
        const refEl = sec.querySelector('.rp-ref-name');
        if (refEl) {
          const arrow = targetOrd < ord ? '↑' : '↓';
          refEl.textContent = `${targetLbl} ${arrow}`;
        }
      }
    });
    drawRepeatConnectors();
  }

  function swapRepeatTo(groupId, targetOrd, scrollSmooth, ev) {
    if (ev) ev.stopPropagation();
    const targetSec = document.querySelector(`.hybrid-stage .deck-unrolled .deck-section[data-unroll-step="${targetOrd}"]`);
    if (!targetSec) return;
    const oldTop = targetSec.getBoundingClientRect().top;
    expandRepeatGroupMember(groupId, targetOrd);
    if (!scrollSmooth) {
      const newTop = targetSec.getBoundingClientRect().top;
      if (Math.abs(newTop - oldTop) > 1) {
        window.scrollBy(0, newTop - oldTop);
      }
    }
    activeStep = -1;
    selectStep(targetOrd, !scrollSmooth);
  }

  function syncNearFoldBtn(sec) {
    const btn = sec.querySelector('.deck-fold-btn');
    if (!btn) return;
    const groups = Array.from(sec.querySelectorAll('.phrase-fold-group'));
    if (!groups.length) return;
    const anyFolded = groups.some(g => g.dataset.folded === 'true');
    const totalBars = sec.dataset.totalBars || '';
    btn.textContent = anyFolded ? `Show all ${totalBars} bars` : 'Fold same bars';
  }

  function togglePhraseFold(stripBtn) {
    const grp = stripBtn.closest('.phrase-fold-group');
    if (!grp) return;
    grp.dataset.folded = grp.dataset.folded === 'true' ? 'false' : 'true';
    const sec = grp.closest('.deck-section');
    if (sec) syncNearFoldBtn(sec);
    scheduleRepeatLinksRedraw();
  }

  function toggleNearFold(ord) {
    const sec = document.querySelector(`.hybrid-stage .deck-unrolled .deck-section[data-unroll-step="${ord}"]`);
    if (!sec) return;
    const groups = Array.from(sec.querySelectorAll('.phrase-fold-group'));
    if (!groups.length) return;
    const anyFolded = groups.some(g => g.dataset.folded === 'true');
    const nextFolded = anyFolded ? 'false' : 'true';
    groups.forEach(g => { g.dataset.folded = nextFolded; });
    syncNearFoldBtn(sec);
    scheduleRepeatLinksRedraw();
  }

  function toggleControlsDrawer() {
    const open = document.body.classList.toggle('show-controls');
    document.getElementById('btn-display-pop')?.classList.toggle('active', open);
    scheduleRepeatLinksRedraw();
  }

  function toggleStandMode() {
    document.body.classList.remove('show-controls');
    document.getElementById('btn-display-pop')?.classList.remove('active');
    document.body.classList.toggle('stand-mode');
    document.getElementById('btn-stand')?.classList.toggle('active');
  }

  function syncRailVariations(_secId, _layer) {
    // Keep Harmonic Overview variations consistently full-contrast (no dimming).
  }

  function setDeckLayer(secId, layer) {
    document.querySelectorAll(`.deck-section[data-deck-section="${CSS.escape(secId)}"]`).forEach(sec => {
      sec.dataset.activeLayer = String(layer);
      sec.querySelectorAll('.deck-layer-btn').forEach(b => {
        const rs = (b.dataset.rounds || b.dataset.layer || '').split(',').map(x => parseInt(x, 10));
        b.classList.toggle('active', rs.includes(layer));
      });
      sec.querySelectorAll('.deck-layer-pane').forEach(p => {
        const rs = (p.dataset.rounds || p.dataset.layer || '').split(',').map(x => parseInt(x, 10));
        p.classList.toggle('active', rs.includes(layer));
      });
    });
    syncRailVariations(secId, layer);
  }

  function cycleDeck(secId) {
    const sec = document.querySelector(`.deck-section[data-deck-section="${CSS.escape(secId)}"]`);
    if (!sec) return;
    const panes = Array.from(sec.querySelectorAll('.deck-layer-pane'));
    if (panes.length <= 1) return;
    const curIdx = panes.findIndex(p => p.classList.contains('active'));
    const nextPane = panes[(curIdx + 1) % panes.length];
    const nextLayer = parseInt(nextPane.dataset.layer || '1', 10);
    setDeckLayer(secId, nextLayer);
  }

  function hlSkel(secId) {
    document.querySelectorAll('.skel-card, .hskel-card').forEach(c => {
      const id = c.dataset.skelSection || c.dataset.hskelSection;
      c.classList.toggle('hl', secId !== '' && id === secId);
    });
  }

  function jumpHybrid(secId, layer, ev) {
    if (ev) ev.stopPropagation();
    if (document.body.classList.contains('unroll-form')) {
      const pills = Array.from(document.querySelectorAll('.form-pill'));
      const matchIdx = pills.findIndex(p => p.dataset.section === secId && (!layer || parseInt(p.dataset.round, 10) === layer));
      if (matchIdx !== -1) { selectStep(matchIdx); return; }
    }
    if (layer && layer > 0) setDeckLayer(secId, layer);
    hlSkel(secId);
    document.querySelectorAll('.hybrid-stage .deck-grouped .deck-section').forEach(s => {
      s.classList.toggle('focused', s.dataset.deckSection === secId);
    });
    const target = document.querySelector(`.hybrid-stage .deck-grouped .deck-section[data-deck-section="${CSS.escape(secId)}"]`);
    target?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
  }

  function cycleOverviewSection(secId) {
    const pills = Array.from(document.querySelectorAll('.form-pill'));
    const matching = pills
      .map((p, idx) => ({ idx, sec: p.dataset.section }))
      .filter(item => item.sec === secId);
    if (!matching.length) return;
    const curPos = matching.findIndex(item => item.idx === activeStep);
    if (curPos === -1) {
      selectStep(matching[0].idx);
    } else if (curPos + 1 < matching.length) {
      selectStep(matching[curPos + 1].idx);
    } else {
      clearStep();
    }
  }

  function clearStep() {
    activeStep = -1;
    document.querySelectorAll('.form-pill, .deck-step-pill, .hskel-pill[data-step]').forEach(p => p.classList.remove('active'));
    document.querySelectorAll('.rib-section, .deck-section, .stanza').forEach(el => el.classList.remove('focused'));
    document.querySelectorAll('.lyric-band, .rib-var-line, .hskel-volta').forEach(el => {
      el.classList.remove('dimmed', 'active-var');
    });
    hlSkel('');
    scheduleRepeatLinksRedraw();
  }

  function selectStep(idx, skipScroll) {
    const pills = Array.from(document.querySelectorAll('.form-pill'));
    if (idx < 0 || idx >= pills.length) return;
    if (activeStep === idx) { clearStep(); return; }
    activeStep = idx;
    pills.forEach((p, i) => p.classList.toggle('active', i === idx));
    document.querySelectorAll('.deck-step-pill[data-step], .hskel-pill[data-step]').forEach(b => {
      b.classList.toggle('active', parseInt(b.dataset.step, 10) === idx);
    });
    const pill = pills[idx];
    const secId = pill.dataset.section;
    const round = parseInt(pill.dataset.round, 10);

    // If stepping onto a collapsed exact-repeat section, automatically swap expansion to it!
    const unrollTarget = document.querySelector(`.hybrid-stage .deck-unrolled .deck-section[data-unroll-step="${idx}"]`);
    if (unrollTarget && unrollTarget.dataset.repeatGroup && unrollTarget.dataset.repeatState === 'collapsed') {
      expandRepeatGroupMember(unrollTarget.dataset.repeatGroup, idx);
    }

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

    // Sync Z-Deck (both grouped and unrolled Form-order cards!)
    document.querySelectorAll('.hybrid-stage .deck-grouped .deck-section').forEach(s => {
      s.classList.toggle('focused', s.dataset.deckSection === secId);
    });
    document.querySelectorAll('.hybrid-stage .deck-unrolled .deck-section').forEach(s => {
      s.classList.toggle('focused', parseInt(s.dataset.unrollStep, 10) === idx);
    });
    setDeckLayer(secId, round);

    // Sync View C & D left rail
    document.querySelectorAll('.stanza').forEach(st => {
      st.classList.toggle('focused', parseInt(st.dataset.stanzaStep, 10) === idx);
    });
    hlSkel(secId);
    scheduleRepeatLinksRedraw();

    // Scroll active target into view in whichever mode is visible
    if (!skipScroll) {
      const target = document.body.classList.contains('unroll-form')
        ? unrollTarget
        : document.querySelector(`.hybrid-stage .deck-grouped .deck-section[data-deck-section="${CSS.escape(secId)}"]`);
      target?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
    }
  }

  function stepForm(delta) {
    const pills = document.querySelectorAll('.form-pill');
    if (!pills.length) return;
    const next = activeStep === -1
      ? (delta > 0 ? 0 : pills.length - 1)
      : (activeStep + delta + pills.length) % pills.length;
    selectStep(next);
  }

  function onDeckPanelClick(ord, ev) {
    if (ev && ev.target && ev.target.closest('button, a')) return;
    if (window.getSelection && window.getSelection().toString().trim().length > 0) return;
    selectStep(ord);
  }

  function onRailEmptyClick(ev) {
    if (!ev || !ev.target) return;
    if (ev.target.closest('.hskel-card, .hybrid-rail-head, button, a')) return;
    const cards = document.querySelectorAll('.hybrid-rail .hskel-card');
    if (cards.length) {
      const lastCard = cards[cards.length - 1];
      if (ev.clientY <= lastCard.getBoundingClientRect().bottom) return;
    }
    stepForm(1);
  }

  document.addEventListener('keydown', (e) => {
    if (e.target && ['INPUT', 'TEXTAREA'].includes(e.target.tagName)) return;
    if (e.key === 'ArrowRight') { e.preventDefault(); stepForm(1); }
    else if (e.key === 'ArrowLeft') { e.preventDefault(); stepForm(-1); }
    else if (e.key === 'f' || e.key === 'F') { e.preventDefault(); toggleStandMode(); }
    else if (e.key === 'Escape') {
      if (document.body.classList.contains('show-controls')) toggleControlsDrawer();
      else if (activeStep !== -1) clearStep();
      else if (document.body.classList.contains('stand-mode')) toggleStandMode();
    }
  });

  window.addEventListener('DOMContentLoaded', () => {
    try {
      const savedFont = localStorage.getItem('songbook_chord_font');
      if (savedFont && document.querySelector(`[data-cfont="${CSS.escape(savedFont)}"]`)) {
        setChordFont(savedFont);
      }
    } catch (_) {}
    drawRepeatConnectors();
    const unrolled = document.querySelector('.hybrid-stage .deck-unrolled');
    if (unrolled && typeof ResizeObserver !== 'undefined') {
      const ro = new ResizeObserver(() => scheduleRepeatLinksRedraw());
      ro.observe(unrolled);
    }
  });
  window.addEventListener('load', scheduleRepeatLinksRedraw);
  window.addEventListener('resize', scheduleRepeatLinksRedraw);
  window.addEventListener('beforeprint', drawRepeatConnectors);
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

fn round_to_step_num(form_steps: &[FormStep], sec_id: &str, round: usize) -> usize {
    form_steps
        .iter()
        .find(|st| st.section_id == sec_id && st.round == round)
        .map(|st| st.ordinal + 1)
        .unwrap_or(round)
}

fn format_step_list(form_steps: &[FormStep], sec_id: &str, rounds: &[usize]) -> String {
    rounds
        .iter()
        .map(|r| format!("#{}", round_to_step_num(form_steps, sec_id, *r)))
        .collect::<Vec<_>>()
        .join("·")
}

#[derive(Clone, PartialEq, Eq)]
struct BarVisualSig {
    chords: Vec<ChordSlotData>,
    lyrics: Vec<(i32, i32, String)>,
    picks: Vec<(i32, i32, Vec<(u8, String)>)>,
}

fn bar_visual_sig(bar: &model::TabBar, meta: &TabMeta) -> BarVisualSig {
    let chords = extract_chords(bar);
    let bar_units = bar.bar_units().0.max(0.001);

    let mut lyrics = Vec::new();
    if let Some(lyrics_lane) = bar.get_lane_of_kind(model::LaneKind::Lyrics, None) {
        for entry in &lyrics_lane.entries {
            let dur = Units::from(entry.proto().duration()).0;
            if dur <= 0.0001 {
                continue;
            }
            if let ProtoEntry::Lyric(LyricEntry::Word(word, _)) = entry.proto() {
                if !word.text.is_empty() {
                    let pos_key = ((entry.props.in_bar_pos.0 / bar_units) * 1000.0).round() as i32;
                    let dur_key = (dur * 1000.0).round() as i32;
                    lyrics.push((pos_key, dur_key, word.text.clone()));
                }
            }
        }
    }

    let mut picks = Vec::new();
    if let Some(strings_lane) = bar.get_lane_of_kind(model::LaneKind::Strings, None) {
        for entry in &strings_lane.entries {
            if let Some(pick) = entry.proto().as_fretted6().and_then(|fe| fe.as_pick()) {
                let notes = pick.get_notes();
                if notes.is_empty() {
                    continue;
                }
                let pos_key = ((entry.props.in_bar_pos.0 / bar_units) * 1000.0).round() as i32;
                let dur_key = (Units::from(entry.proto().duration()).0 * 1000.0).round() as i32;
                let fb_shape = bar.get_fretted_shape6(entry);
                let resolved: Vec<(u8, String)> = notes
                    .iter()
                    .filter(|pn| pn.string >= 1 && pn.string <= 6)
                    .map(|pn| {
                        let fret_str = if let Some((fb, shape)) = fb_shape {
                            fb.shape_pick_fret_note(&meta.scale, &meta.key, &shape, *pn)
                                .map(|(f, _)| f.to_string())
                                .unwrap_or_else(|| {
                                    pn.fret
                                        .map(|f| f.to_string())
                                        .unwrap_or_else(|| "x".to_string())
                                })
                        } else {
                            pn.fret
                                .map(|f| f.to_string())
                                .unwrap_or_else(|| "x".to_string())
                        };
                        (pn.string, fret_str)
                    })
                    .collect();
                picks.push((pos_key, dur_key, resolved));
            }
        }
    }

    BarVisualSig {
        chords,
        lyrics,
        picks,
    }
}

#[derive(Clone)]
enum UnrolledRepeatPlan {
    Standalone,
    ExactMember {
        group_id: String,
        members: Vec<usize>,
        initial_expanded: bool,
    },
    NearRepeat {
        ref_ordinal: usize,
        summary: String,
        diff_bar_mask: Vec<bool>,
    },
}

fn step_display_label(step: &FormStep) -> String {
    let base = friendly_section_name(&step.section_id, &step.section_kind);
    if step.total_rounds > 1 {
        format!("{} {}", base, step.round)
    } else {
        base
    }
}

fn format_bar_ranges(one_based_bars: &[usize]) -> String {
    if one_based_bars.is_empty() {
        return String::new();
    }
    let mut ranges: Vec<String> = Vec::new();
    let mut i = 0;
    while i < one_based_bars.len() {
        let start = one_based_bars[i];
        let mut end = start;
        while i + 1 < one_based_bars.len() && one_based_bars[i + 1] == end + 1 {
            i += 1;
            end = one_based_bars[i];
        }
        if start == end {
            ranges.push(start.to_string());
        } else {
            ranges.push(format!("{}–{}", start, end));
        }
        i += 1;
    }
    if one_based_bars.len() == 1 {
        format!("bar {} differs", ranges[0])
    } else {
        format!("bars {} differ", ranges.join(", "))
    }
}

fn compute_unrolled_repeat_plans(
    unrolled_groups: &[(FormStep, Vec<Arc<model::TabBar>>)],
    meta: &TabMeta,
) -> Vec<UnrolledRepeatPlan> {
    let n = unrolled_groups.len();
    let sigs_per_step: Vec<Vec<BarVisualSig>> = unrolled_groups
        .iter()
        .map(|(_, bars)| {
            bars.iter()
                .filter(|b| !b.lanes.is_empty())
                .map(|b| bar_visual_sig(b, meta))
                .collect()
        })
        .collect();

    // 1. Partition steps into Exact-Repeat equivalence classes by (section_id, Vec<BarVisualSig>)
    let mut exact_groups: Vec<(String, Vec<BarVisualSig>, Vec<usize>)> = Vec::new();
    let mut step_to_exact_group: Vec<Option<usize>> = vec![None; n];
    for idx in 0..n {
        if sigs_per_step[idx].is_empty() {
            continue;
        }
        let sec_id = &unrolled_groups[idx].0.section_id;
        if let Some(gidx) = exact_groups
            .iter()
            .position(|(sid, gsig, _)| sid == sec_id && *gsig == sigs_per_step[idx])
        {
            exact_groups[gidx].2.push(idx);
            step_to_exact_group[idx] = Some(gidx);
        } else {
            let gidx = exact_groups.len();
            exact_groups.push((sec_id.clone(), sigs_per_step[idx].clone(), vec![idx]));
            step_to_exact_group[idx] = Some(gidx);
        }
    }

    // 2. Build per-step plan (ExactMember if group has >=2 members, else check NearRepeat against earlier passes of same section)
    let mut plans = vec![UnrolledRepeatPlan::Standalone; n];
    let mut rg_counter = 0usize;
    let mut group_id_map: HashMap<usize, String> = HashMap::new();

    for idx in 0..n {
        if let Some(gidx) = step_to_exact_group[idx] {
            let members = &exact_groups[gidx].2;
            if members.len() >= 2 {
                let gid = group_id_map
                    .entry(gidx)
                    .or_insert_with(|| {
                        let id = format!("rg{}", rg_counter);
                        rg_counter += 1;
                        id
                    })
                    .clone();
                plans[idx] = UnrolledRepeatPlan::ExactMember {
                    group_id: gid,
                    members: members.clone(),
                    initial_expanded: members[0] == idx,
                };
                continue;
            }
        }

        // Check earlier passes of the same section_id for a Near-Repeat (>= 60% of current bars identical)
        let cur_sigs = &sigs_per_step[idx];
        let cur_len = cur_sigs.len();
        if cur_len < 2 {
            continue;
        }
        let sec_id = &unrolled_groups[idx].0.section_id;
        let mut best_ref: Option<(usize, usize)> = None; // (ref_idx, same_count)
        for ref_idx in 0..idx {
            if &unrolled_groups[ref_idx].0.section_id != sec_id {
                continue;
            }
            let ref_sigs = &sigs_per_step[ref_idx];
            if ref_sigs.is_empty() {
                continue;
            }
            let same_count = cur_sigs
                .iter()
                .enumerate()
                .filter(|(b, sig)| ref_sigs.get(*b) == Some(*sig))
                .count();
            if best_ref.map_or(true, |(_, best_same)| same_count > best_same) {
                best_ref = Some((ref_idx, same_count));
            }
        }

        if let Some((ref_idx, same_count)) = best_ref {
            let ref_len = sigs_per_step[ref_idx].len();
            // Majority match threshold: >= 60% of current pass bars AND >= 40% of reference pass bars
            if same_count * 5 >= cur_len * 3 && same_count * 5 >= ref_len * 2 {
                let ref_sigs = &sigs_per_step[ref_idx];
                let diff_bar_mask: Vec<bool> = cur_sigs
                    .iter()
                    .enumerate()
                    .map(|(b, sig)| ref_sigs.get(b) != Some(sig))
                    .collect();
                let diff_one_based: Vec<usize> = diff_bar_mask
                    .iter()
                    .enumerate()
                    .filter_map(|(b, &is_diff)| if is_diff { Some(b + 1) } else { None })
                    .collect();

                let mut parts: Vec<String> = Vec::new();
                if diff_one_based.is_empty() {
                    parts.push(format!("bars 1–{} identical", cur_len));
                } else {
                    parts.push(format_bar_ranges(&diff_one_based));
                }
                if cur_len < ref_len {
                    if cur_len + 1 == ref_len {
                        parts.push(format!("omits bar {}", ref_len));
                    } else {
                        parts.push(format!("omits bars {}–{}", cur_len + 1, ref_len));
                    }
                } else if cur_len > ref_len {
                    if ref_len + 1 == cur_len {
                        parts.push(format!("+bar {}", cur_len));
                    } else {
                        parts.push(format!("+bars {}–{}", ref_len + 1, cur_len));
                    }
                }

                plans[idx] = UnrolledRepeatPlan::NearRepeat {
                    ref_ordinal: unrolled_groups[ref_idx].0.ordinal,
                    summary: parts.join(" · "),
                    diff_bar_mask,
                };
            }
        }
    }

    plans
}

fn repeat_sign_svg(is_open: bool) -> &'static str {
    if is_open {
        r#"<svg class="rep-sign-svg" viewBox="0 0 11 20" aria-hidden="true"><rect x="0.8" y="1.5" width="2.3" height="17" rx="0.5" fill="currentColor"/><rect x="4.7" y="1.5" width="1.0" height="17" fill="currentColor"/><circle cx="8.6" cy="7.0" r="1.35" fill="currentColor"/><circle cx="8.6" cy="13.0" r="1.35" fill="currentColor"/></svg>"#
    } else {
        r#"<svg class="rep-sign-svg" viewBox="0 0 11 20" aria-hidden="true"><circle cx="2.4" cy="7.0" r="1.35" fill="currentColor"/><circle cx="2.4" cy="13.0" r="1.35" fill="currentColor"/><rect x="5.3" y="1.5" width="1.0" height="17" fill="currentColor"/><rect x="7.9" y="1.5" width="2.3" height="17" rx="0.5" fill="currentColor"/></svg>"#
    }
}

fn preview_cue_for_bars(bars: &[&Arc<model::TabBar>]) -> String {
    let mut lyric_tokens: Vec<LyricTokenData> = Vec::new();
    for bar in bars {
        lyric_tokens.extend(extract_lyrics(bar));
        if lyric_tokens.iter().filter(|t| t.text.is_some()).count() >= 18 {
            break;
        }
    }
    let joined = join_lyrics_natural(&lyric_tokens);
    if !joined.is_empty() {
        let char_count = joined.chars().count();
        let has_cjk = joined.chars().any(|c| c as u32 > 0x2E7F);
        let max_chars = if has_cjk { 18 } else { 36 };
        let snippet = if char_count > max_chars {
            let cut: String = joined.chars().take(max_chars).collect();
            format!("{}…", cut.trim_end())
        } else {
            joined
        };
        return format!("“{}”", snippet);
    }

    // Instrumental fallback: show first up-to-4 bar chord labels
    let mut chord_bars: Vec<String> = Vec::new();
    for bar in bars.iter().take(4) {
        let ch = extract_chords(bar);
        let names: Vec<String> = ch
            .iter()
            .filter_map(|c| {
                if !c.label.is_empty() {
                    Some(c.label.clone())
                } else {
                    None
                }
            })
            .collect();
        if !names.is_empty() {
            chord_bars.push(names.join(" "));
        }
    }
    if chord_bars.is_empty() {
        String::new()
    } else if bars.len() > 4 {
        format!("{}…", chord_bars.join(" · "))
    } else {
        chord_bars.join(" · ")
    }
}

fn pass_visual_signature(bars: &[Arc<model::TabBar>]) -> Vec<(Vec<ChordSlotData>, Vec<LyricTokenData>, usize)> {
    bars.iter()
        .filter(|b| !b.lanes.is_empty())
        .map(|bar| {
            let ch = extract_chords(bar);
            let lyr = extract_lyrics(bar);
            let pick_count = bar
                .get_lane_of_kind(model::LaneKind::Strings, None)
                .map(|l| l.entries.len())
                .unwrap_or(0);
            (ch, lyr, pick_count)
        })
        .collect()
}

/// Render the 4-bar phrases (TAB → Chords → Colored Lyric Bar) inside any Z-Deck or Unrolled card.
fn render_deck_phrases(
    html: &mut String,
    active_bars: &[&Arc<model::TabBar>],
    meta: &TabMeta,
    cols: usize,
) {
    render_deck_phrases_inner(html, active_bars, meta, cols, 0, None, None);
}

fn render_deck_phrases_inner(
    html: &mut String,
    active_bars: &[&Arc<model::TabBar>],
    meta: &TabMeta,
    cols: usize,
    bar_offset: usize,
    diff_bar_mask: Option<&[bool]>,
    diff_ref_label: Option<&str>,
) {
    let phrase_offset = bar_offset / cols.max(1);
    for (pidx, chunk) in active_bars.chunks(cols).enumerate() {
        let chunk_has_lyrics = chunk
            .iter()
            .any(|b| extract_lyrics(b).iter().any(|t| t.text.is_some()));
        let lyr_cls = if chunk_has_lyrics { " has-lyrics" } else { "" };
        let parity_cls = if (phrase_offset + pidx) % 2 == 1 {
            " phrase-even"
        } else {
            " phrase-odd"
        };

        let _ = write!(html, r#"<div class="deck-phrase{parity_cls}">"#);

        // 1. Optional TAB strip at the very top of the phrase (above chord labels & lyric bar)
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

        // 2. Chord / Roman labels directly ABOVE the colored lyric bar
        let _ = write!(
            html,
            r#"<div class="deck-phrase-grid deck-phrase-chords{lyr_cls}">"#
        );
        for (cidx, bar) in chunk.iter().enumerate() {
            let global_bidx = bar_offset + pidx * cols + cidx;
            let is_diff = diff_bar_mask
                .and_then(|m| m.get(global_bidx))
                .copied()
                .unwrap_or(false);
            let ch_cls = if is_diff {
                "deck-bar-chords-above is-diff-chords"
            } else {
                "deck-bar-chords-above"
            };
            let ch = extract_chords(bar);
            let _ = write!(html, r#"<div class="{ch_cls}">"#);
            for slot in &ch {
                let weight = slot.dur_key.max(1);
                let ink = syllable_ink(slot.syllable);
                let name_html = if slot.label.is_empty() {
                    slot.degree_html.clone()
                } else {
                    escape_html(&slot.label)
                };
                let deg_html = if slot.degree_html.is_empty() {
                    name_html.clone()
                } else {
                    slot.degree_html.clone()
                };
                let _ = write!(
                    html,
                    r#"<div class="deck-ch-seg" style="flex:{weight} 1 0;color:{ink}"><span class="rib-name">{name_html}</span><span class="rib-roman">{deg_html}</span></div>"#
                );
            }
            if is_diff {
                let bnum = global_bidx + 1;
                let ref_lbl = diff_ref_label.unwrap_or("earlier pass");
                let _ = write!(
                    html,
                    r#"<span class="diff-bar-tag" title="Bar {bnum} differs from {ref_esc}">Δ{bnum}</span>"#,
                    ref_esc = escape_html(ref_lbl)
                );
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");

        // 3. Consistent colored bar (harmony backdrop + beat grid + beat-positioned lyrics; sleek narrow ribbon if no lyrics)
        let row_lyr_cls = if chunk_has_lyrics { "" } else { " no-lyrics" };
        let _ = write!(html, r#"<div class="deck-phrase-grid deck-bars-row{row_lyr_cls}">"#);
        for (cidx, bar) in chunk.iter().enumerate() {
            let global_bidx = bar_offset + pidx * cols + cidx;
            let is_diff = diff_bar_mask
                .and_then(|m| m.get(global_bidx))
                .copied()
                .unwrap_or(false);
            let bar_cls = if is_diff {
                r#"deck-bar is-diff-bar" data-bar-diff="true"#
            } else {
                "deck-bar"
            };
            let ch = extract_chords(bar);
            let lyr = extract_lyrics(bar);
            let has_lyrics = lyr.iter().any(|t| t.text.is_some());
            let _ = write!(html, r#"<div class="{bar_cls}">"#);

            html.push_str(r#"<div class="deck-bar-bg">"#);
            for slot in &ch {
                let weight = slot.dur_key.max(1);
                let accent = syllable_bg(slot.syllable);
                let tint = syllable_tint(slot.syllable);
                let _ = write!(
                    html,
                    r#"<div class="deck-bg-seg" style="flex:{weight} 1 0;background:{tint};border-top-color:{accent}"></div>"#
                );
            }
            html.push_str("</div>");
            html.push_str(&render_beat_grid(meta.signature.bar_beats as usize));

            if has_lyrics {
                let _ = write!(
                    html,
                    r#"<div class="deck-bar-lyrics">{}</div>"#,
                    render_lyric_beat_positioned(bar)
                );
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
        html.push_str("</div>");
    }
}

/// Render a single Form step as a flat card in exact top-to-bottom Form playback order (`Unroll Form` mode).
fn render_unrolled_step(
    html: &mut String,
    step: &FormStep,
    bars: &[Arc<model::TabBar>],
    form_steps: &[FormStep],
    repeat_plan: &UnrolledRepeatPlan,
    meta: &TabMeta,
    cols: usize,
) {
    let active_bars: Vec<&Arc<model::TabBar>> =
        bars.iter().filter(|b| !b.lanes.is_empty()).collect();
    if active_bars.is_empty() {
        return;
    }
    let sec_title = friendly_section_name(&step.section_id, &step.section_kind);
    let sec_esc = escape_html(&step.section_id);
    let ord = step.ordinal;
    let this_label = step_display_label(step);
    let this_label_esc = escape_html(&this_label);
    let total_bars = active_bars.len();
    let num_html = if step.total_rounds > 1 {
        format!(r#"<span class="deck-title-num">{}</span>"#, step.round)
    } else {
        String::new()
    };

    let sec_has_tab = active_bars
        .iter()
        .any(|b| b.get_lane_of_kind(model::LaneKind::Strings, None).is_some());
    let sec_tab_attr = if sec_has_tab {
        r#" data-sec-tab="off""#
    } else {
        ""
    };

    let repeat_attrs = match repeat_plan {
        UnrolledRepeatPlan::ExactMember {
            group_id,
            initial_expanded,
            ..
        } => {
            let st = if *initial_expanded {
                "expanded"
            } else {
                "collapsed"
            };
            format!(
                r#" data-repeat-group="{}" data-repeat-state="{}" data-step-label="{}" data-total-bars="{}""#,
                escape_html(group_id),
                st,
                this_label_esc,
                total_bars
            )
        }
        UnrolledRepeatPlan::NearRepeat { ref_ordinal, .. } => {
            format!(
                r#" data-near-ref="{}" data-step-label="{}" data-total-bars="{}""#,
                ref_ordinal, this_label_esc, total_bars
            )
        }
        UnrolledRepeatPlan::Standalone => {
            format!(r#" data-step-label="{}""#, this_label_esc)
        }
    };

    // Pre-check whether a NearRepeat has at least one full identical phrase run that folds by default
    let near_has_folded_phrases = match repeat_plan {
        UnrolledRepeatPlan::NearRepeat { diff_bar_mask, .. } => active_bars
            .chunks(cols)
            .enumerate()
            .any(|(pidx, ch)| {
                let start = pidx * cols;
                let end = start + ch.len();
                diff_bar_mask[start..end].iter().all(|&is_diff| !is_diff)
            }),
        _ => false,
    };

    let _ = write!(
        html,
        r#"        <section class="deck-section" data-deck-section="{sec_esc}" data-unroll-step="{ord}" data-round="{r}"{sec_tab_attr}{repeat_attrs} onclick="onDeckPanelClick({ord}, event)" onmouseenter="hlSkel('{sec_esc}');hlRepeatPeer({ord}, true)" onmouseleave="hlSkel('');hlRepeatPeer({ord}, false)">
          <div class="deck-header">
            <div class="deck-title-group"><h2>{title}{num_html}</h2>"#,
        r = step.round,
        title = escape_html(&sec_title),
    );

    // Header visual link for Exact Repeat or Near Repeat
    match repeat_plan {
        UnrolledRepeatPlan::ExactMember {
            group_id, members, ..
        } => {
            let gid_esc = escape_html(group_id);
            let _ = write!(
                html,
                r#"<span class="repeat-twins-bar" title="100% identical section — click to move expanded view there">{}<span class="repeat-eq-lbl">≡</span>"#,
                repeat_sign_svg(true)
            );
            for &m_idx in members {
                if let Some(m_step) = form_steps.get(m_idx) {
                    if m_step.ordinal == ord {
                        continue;
                    }
                    let m_ord = m_step.ordinal;
                    let m_lbl = step_display_label(m_step);
                    let arrow = if m_ord < ord { "↑" } else { "↓" };
                    let _ = write!(
                        html,
                        r#"<button type="button" class="repeat-twin-chip" onclick="swapRepeatTo('{gid_esc}', {m_ord}, true, event)" title="Identical to {lbl} — click to open there and collapse here">{lbl} {arrow}</button>"#,
                        lbl = escape_html(&m_lbl)
                    );
                }
            }
            let _ = write!(html, "{}</span>", repeat_sign_svg(false));
        }
        UnrolledRepeatPlan::NearRepeat {
            ref_ordinal,
            summary,
            ..
        } => {
            let ref_lbl = form_steps
                .iter()
                .find(|s| s.ordinal == *ref_ordinal)
                .map(step_display_label)
                .unwrap_or_else(|| format!("#{}", ref_ordinal + 1));
            let arrow = if *ref_ordinal < ord { "↑" } else { "↓" };
            let _ = write!(
                html,
                r#"<button type="button" class="near-repeat-badge" onclick="selectStep({ref_ordinal})" title="Mostly identical to {ref_esc} — click to jump to {ref_esc}">≈ {ref_esc} {arrow} · {sum_esc}</button>"#,
                ref_esc = escape_html(&ref_lbl),
                sum_esc = escape_html(summary)
            );
        }
        UnrolledRepeatPlan::Standalone => {}
    }

    html.push_str("</div>\n            <div class=\"deck-tabs\">");
    if near_has_folded_phrases {
        let _ = write!(
            html,
            r#"<button type="button" class="deck-fold-btn" onclick="toggleNearFold({ord})">Show all {total_bars} bars</button>"#
        );
    }
    if sec_has_tab {
        let _ = write!(
            html,
            r#"<button type="button" class="deck-tab-btn" title="Toggle TAB for {title}" onclick="toggleUnrollTab({ord})">TAB</button>"#,
            title = escape_html(&sec_title)
        );
    }
    html.push_str("</div>\n          </div>\n          <div class=\"deck-stage\"><div class=\"deck-card\">");

    match repeat_plan {
        UnrolledRepeatPlan::NearRepeat {
            ref_ordinal,
            diff_bar_mask,
            ..
        } => {
            let ref_lbl = form_steps
                .iter()
                .find(|s| s.ordinal == *ref_ordinal)
                .map(step_display_label)
                .unwrap_or_else(|| format!("#{}", ref_ordinal + 1));
            let num_chunks = (total_bars + cols - 1) / cols;
            let mut c = 0usize;
            while c < num_chunks {
                let start_bar = c * cols;
                let end_bar = ((c + 1) * cols).min(total_bars);
                let chunk_all_same = diff_bar_mask[start_bar..end_bar]
                    .iter()
                    .all(|&is_diff| !is_diff);
                if chunk_all_same {
                    let run_start_bar = start_bar;
                    let mut run_end_bar = end_bar;
                    c += 1;
                    while c < num_chunks {
                        let sb = c * cols;
                        let eb = ((c + 1) * cols).min(total_bars);
                        if diff_bar_mask[sb..eb].iter().all(|&is_diff| !is_diff) {
                            run_end_bar = eb;
                            c += 1;
                        } else {
                            break;
                        }
                    }
                    let count = run_end_bar - run_start_bar;
                    let bar_word = if count == 1 { "bar" } else { "bars" };
                    let range_lbl = if count == 1 {
                        format!("Bar {}", run_start_bar + 1)
                    } else {
                        format!("Bars {}–{}", run_start_bar + 1, run_end_bar)
                    };
                    let cue = preview_cue_for_bars(&active_bars[run_start_bar..run_end_bar]);
                    let cue_html = if cue.is_empty() {
                        String::new()
                    } else {
                        format!(r#"<span class="prs-cue">{}</span>"#, escape_html(&cue))
                    };
                    let _ = write!(
                        html,
                        r#"<div class="phrase-fold-group" data-folded="true"><button type="button" class="phrase-repeat-strip" onclick="togglePhraseFold(this)"><span class="prs-left">{open_svg}<span class="prs-range">{range_esc} ≡ {ref_esc}</span>{cue_html}</span><span class="prs-right"><span class="prs-action">Show {count} {bar_word}</span>{close_svg}</span></button><div class="phrase-fold-body">"#,
                        open_svg = repeat_sign_svg(true),
                        close_svg = repeat_sign_svg(false),
                        range_esc = escape_html(&range_lbl),
                        ref_esc = escape_html(&ref_lbl),
                    );
                    render_deck_phrases_inner(
                        html,
                        &active_bars[run_start_bar..run_end_bar],
                        meta,
                        cols,
                        run_start_bar,
                        None,
                        None,
                    );
                    html.push_str("</div></div>");
                } else {
                    render_deck_phrases_inner(
                        html,
                        &active_bars[start_bar..end_bar],
                        meta,
                        cols,
                        start_bar,
                        Some(diff_bar_mask),
                        Some(&ref_lbl),
                    );
                    c += 1;
                }
            }
        }
        _ => {
            render_deck_phrases(html, &active_bars, meta, cols);
        }
    }

    html.push_str("</div></div>");

    // Emit collapsed Repeat Placeholder for members of an Exact-Repeat equivalence group
    if let UnrolledRepeatPlan::ExactMember {
        group_id,
        members,
        initial_expanded,
    } = repeat_plan
    {
        let default_ref_idx = if *initial_expanded {
            members.get(1).copied().unwrap_or(members[0])
        } else {
            members[0]
        };
        let (ref_ord, ref_lbl) = form_steps
            .get(default_ref_idx)
            .map(|s| (s.ordinal, step_display_label(s)))
            .unwrap_or((0, "Pass 1".to_string()));
        let arrow = if ref_ord < ord { "↑" } else { "↓" };
        let rp_num_html = if step.total_rounds > 1 {
            format!(r#"<span class="rp-num">{}</span>"#, step.round)
        } else {
            String::new()
        };
        let bar_word = if total_bars == 1 { "bar" } else { "bars" };
        let cue = preview_cue_for_bars(&active_bars);
        let preview_txt = if cue.is_empty() {
            format!("{} {}", total_bars, bar_word)
        } else {
            format!("{} {} · {}", total_bars, bar_word, cue)
        };
        let _ = write!(
            html,
            r#"
          <button type="button" class="repeat-placeholder" onclick="swapRepeatTo('{gid_esc}', {ord}, false, event)" title="100% identical section — click to expand {this_esc} here and collapse the other copy">
            <span class="rp-left">{open_svg}<span class="rp-title">{title_esc}{rp_num_html}</span><span class="rp-badge">≡ Same as <span class="rp-ref-name">{ref_esc} {arrow}</span></span><span class="rp-preview">{prev_esc}</span></span>
            <span class="rp-right">{close_svg}</span>
          </button>"#,
            gid_esc = escape_html(group_id),
            this_esc = this_label_esc,
            open_svg = repeat_sign_svg(true),
            close_svg = repeat_sign_svg(false),
            title_esc = escape_html(&sec_title),
            ref_esc = escape_html(&ref_lbl),
            prev_esc = escape_html(&preview_txt),
        );
    }

    html.push_str("\n        </section>\n");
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
    let first_bar_ref = &rounds_list[0].1[0];
    let sec_title = friendly_section_name(sec_id, &first_bar_ref.section.kind);
    let sec_esc = escape_html(sec_id);

    // Deduplicate passes that are 100% identical (same chords, lyrics, and TAB) so we never stack redundant layers!
    let mut unique_layers: Vec<(Vec<usize>, &Vec<Arc<model::TabBar>>)> = Vec::new();
    let mut layer_sigs: Vec<Vec<(Vec<ChordSlotData>, Vec<LyricTokenData>, usize)>> = Vec::new();
    for (r, bars) in rounds_list {
        let sig = pass_visual_signature(bars);
        if let Some(idx) = layer_sigs.iter().position(|s| *s == sig) {
            unique_layers[idx].0.push(*r);
        } else {
            layer_sigs.push(sig);
            unique_layers.push((vec![*r], bars));
        }
    }
    let num_layers = unique_layers.len();

    let hover_attrs = if sync_hover_rail {
        format!(r#" onmouseenter="hlSkel('{sec_esc}')" onmouseleave="hlSkel('')""#)
    } else {
        String::new()
    };

    let sec_has_tab = rounds_list.iter().any(|(_, bars)| {
        bars.iter()
            .any(|b| b.get_lane_of_kind(model::LaneKind::Strings, None).is_some())
    });
    let sec_tab_attr = if sec_has_tab {
        r#" data-sec-tab="off""#
    } else {
        ""
    };

    let _ = write!(
        html,
        r#"        <section class="deck-section" data-deck-section="{sec_esc}" data-total-layers="{num_layers}" data-active-layer="1"{sec_tab_attr}{hover_attrs}>
          <div class="deck-header">
            <div class="deck-title-group"><h2>{title}</h2></div>"#,
        title = escape_html(&sec_title),
    );

    html.push_str(r#"<div class="deck-tabs">"#);
    if sec_has_tab {
        let _ = write!(
            html,
            r#"<button type="button" class="deck-tab-btn" title="Toggle TAB for this section" onclick="toggleSectionTab('{sec_esc}')">TAB</button>"#
        );
    }
    if num_layers > 1 {
        for (lidx, (rs, _)) in unique_layers.iter().enumerate() {
            let act = if lidx == 0 { " active" } else { "" };
            let first_r = rs[0];
            let rcsv = rs.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(",");
            let lbl = format_step_list(form_steps, sec_id, rs);
            let _ = write!(
                html,
                r#"<button type="button" class="deck-layer-btn{act}" data-layer="{first_r}" data-rounds="{rcsv}" onclick="setDeckLayer('{sec_esc}', {first_r})">{lbl}</button>"#
            );
        }
    } else {
        for st in form_steps.iter().filter(|st| st.section_id == sec_id) {
            let _ = write!(
                html,
                r#"<button type="button" class="deck-step-pill" data-step="{ord}" onclick="selectStep({ord})">#{num}</button>"#,
                ord = st.ordinal,
                num = st.ordinal + 1
            );
        }
    }
    html.push_str("</div>");
    html.push_str("          </div>\n");

    let multi_cls = if num_layers > 1 { " multi-layer" } else { "" };
    let _ = write!(html, r#"          <div class="deck-stage{multi_cls}">"#);
    if num_layers >= 3 {
        let _ = write!(
            html,
            r#"<div class="deck-peek depth-2" title="Flip to next pass" onclick="cycleDeck('{sec_esc}')"></div>"#
        );
    }
    if num_layers >= 2 {
        let _ = write!(
            html,
            r#"<div class="deck-peek depth-1" title="Flip to next pass" onclick="cycleDeck('{sec_esc}')"></div>"#
        );
    }

    html.push_str(r#"<div class="deck-card">"#);
    for (lidx, (rs, bars)) in unique_layers.iter().enumerate() {
        let act = if lidx == 0 { " active" } else { "" };
        let first_r = rs[0];
        let rcsv = rs.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(",");
        let active_bars: Vec<&Arc<model::TabBar>> =
            bars.iter().filter(|b| !b.lanes.is_empty()).collect();
        let _ = write!(
            html,
            r#"<div class="deck-layer-pane{act}" data-layer="{first_r}" data-rounds="{rcsv}">"#
        );
        if num_layers > 1 {
            let step_txt = format_step_list(form_steps, sec_id, rs);
            let _ = write!(html, r#"<div class="fanout-badge">{step_txt}</div>"#);
        }
        render_deck_phrases(html, &active_bars, meta, cols);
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

    let _ = write!(
        html,
        r#"        <div class="hskel-card" data-hskel-section="{sec_esc}" onclick="cycleOverviewSection('{sec_esc}')">
          <div class="hskel-card-head"><span class="skel-tag">{title}</span></div>
"#,
        title = escape_html(&sec_title),
    );

    let all_rounds: Vec<usize> = (1..=total_rounds).collect();
    for chunk in shared_indices.chunks(4) {
        render_hskel_ribbon_row(html, sec_id, &sec_esc, form_steps, rounds_list, chunk, &all_rounds);
    }

    for (active_rs, bar_idxs) in &volta_groups {
        let first_r = active_rs[0];
        let rcsv = active_rs
            .iter()
            .map(|r| r.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let label = format!("{} only", format_step_list(form_steps, sec_id, active_rs));
        let _ = write!(
            html,
            r#"          <div class="hskel-volta" data-rounds="{rcsv}"><span class="hskel-volta-lbl" onclick="jumpHybrid('{sec_esc}', {first_r}, event)">{}</span>"#,
            escape_html(&label)
        );
        for chunk in bar_idxs.chunks(4) {
            render_hskel_ribbon_row(html, sec_id, &sec_esc, form_steps, rounds_list, chunk, active_rs);
        }
        html.push_str("</div>\n");
    }

    html.push_str("        </div>\n");
}

fn render_hskel_ribbon_row(
    html: &mut String,
    sec_id: &str,
    sec_esc: &str,
    form_steps: &[FormStep],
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
                let tag = format_step_list(form_steps, sec_id, rs);
                let rcsv = rs
                    .iter()
                    .map(|r| r.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                let _ = write!(
                    html,
                    r#"<div class="rib-var-line" data-rounds="{rcsv}" title="Switch to {tag}" onclick="jumpHybrid('{sec_esc}', {target_r}, event)">{}</div>"#,
                    render_ribbon_segments(slots, true)
                );
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }
    html.push_str("</div>\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use notation_dsl::prelude::parse_get_tab_file;

    fn parse_inline_dsl(name: &str, dsl_src: &str) -> Tab {
        let dir = std::env::temp_dir().join("notation_tab_render_tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{}_{}.rs", name, std::process::id()));
        std::fs::write(&path, dsl_src).unwrap();
        let tab = parse_get_tab_file(&path.to_string_lossy()).expect("valid inline tab DSL");
        let _ = std::fs::remove_file(&path);
        tab
    }

    #[test]
    fn formats_bar_ranges_concisely() {
        assert_eq!(format_bar_ranges(&[6]), "bar 6 differs");
        assert_eq!(format_bar_ranges(&[6, 7]), "bars 6–7 differ");
        assert_eq!(format_bar_ranges(&[1, 7, 8, 10]), "bars 1, 7–8, 10 differ");
    }

    #[test]
    fn deduplicates_exact_repeated_sections_with_swap_placeholder() {
        let tab = parse_inline_dsl(
            "exact_repeat",
            r#"
            pub fn new_tab() -> Tab {
                tab! {
                    "11111111-1111-4111-8111-111111111111"
                    Meta: C Major 4 _4 72
                    Tracks: [
                        {chord Chord [
                            $duration = _1
                            "C" Chord ( 1: 3 5 )
                            "G" Chord ( 5: 3 5 )
                        ]}
                        {lyrics Lyrics [
                            $duration = _1_4
                            "v1" Word [ "one" "two" "three" "four" ] |
                            "v2" Word [ "five" "six" "sev" "eight" ] |
                            "c1" Word [ "same" "hook" "line" "here" ] |
                        ]}
                    ]
                    Sections: [
                        {verse Verse [
                            { chord [ "C" 1 ] lyrics [ "v1" | @ 1 ; "v2" | @ 2 ] }
                            { chord [ "G" 1 ] lyrics [ "v1" | @ 1 ; "v2" | @ 2 ] }
                        ]}
                        {chorus Chorus [
                            { chord [ "C" 1 ] lyrics [ "c1" | ] }
                            { chord [ "G" 1 ] lyrics [ "c1" | ] }
                        ]}
                    ]
                    Form: verse chorus verse chorus
                }
            }
            "#,
        );

        let html = render_songbook_html(&tab, &SongbookOptions::default()).unwrap();
        // Chorus 1 (step 1) starts expanded; Chorus 2 (step 3) starts collapsed in group rg0
        assert!(html.contains(r#"data-unroll-step="1" data-round="1" data-repeat-group="rg0" data-repeat-state="expanded""#));
        assert!(html.contains(r#"data-unroll-step="3" data-round="2" data-repeat-group="rg0" data-repeat-state="collapsed""#));
        assert!(html.contains("Chorus 2 ↓"));
        assert!(html.contains("Same as <span class=\"rp-ref-name\">Chorus 1 ↑</span>"));
        // Distinct verses must NOT be grouped or collapsed
        assert!(html.contains(r#"data-unroll-step="0" data-round="1" data-step-label="Verse 1""#));
        assert!(html.contains(r#"data-unroll-step="2" data-round="2" data-step-label="Verse 2""#));
    }

    #[test]
    fn folds_identical_phrases_and_marks_diffs_in_near_repeat_sections() {
        let tab = parse_inline_dsl(
            "near_repeat",
            r#"
            pub fn new_tab() -> Tab {
                tab! {
                    "22222222-2222-4222-8222-222222222222"
                    Meta: G Major 4 _4 76
                    Tracks: [
                        {chord Chord [
                            $duration = _1
                            "G" Chord ( 1: 3 5 )
                            "D" Chord ( 5: 3 5 )
                        ]}
                        {lyrics Lyrics [
                            $duration = _1_4
                            "a" Word [ "shared" "line" "num" "one" ] |
                            "b1" Word [ "first" "pass" "diff" "bar" ] |
                            "b2" Word [ "sec" "pass" "new" "words" ] |
                        ]}
                    ]
                    Sections: [
                        {chorus Chorus [
                            { chord [ "G" 1 ] lyrics [ "a" | ] }
                            { chord [ "D" 1 ] lyrics [ "a" | ] }
                            { chord [ "G" 1 ] lyrics [ "a" | ] }
                            { chord [ "D" 1 ] lyrics [ "a" | ] }
                            { chord [ "G" 1 ] lyrics [ "a" | ] }
                            { chord [ "D" 1 ] lyrics [ "b1" | @ 1 ; "b2" | @ 2 ] }
                            { chord [ "G" 1 ] lyrics [ "a" | ] }
                            { chord [ "D" 1 ] lyrics [ "a" | ] }
                        ]}
                    ]
                    Form: chorus chorus
                }
            }
            "#,
        );

        let html = render_songbook_html(&tab, &SongbookOptions::default()).unwrap();
        // 7 of 8 bars match -> NearRepeat referencing Chorus 1 with bar 6 differing
        assert!(html.contains("≈ Chorus 1 ↑ · bar 6 differs"));
        assert!(html.contains("Bars 1–4 ≡ Chorus 1"));
        assert!(html.contains("Show all 8 bars"));
        assert!(html.contains(r#"data-bar-diff="true""#));
        assert!(html.contains(">Δ6</span>"));
    }

    #[test]
    fn fills_full_bar_width_for_three_four_time_signature() {
        let tab = parse_inline_dsl(
            "three_four_bar",
            r#"
            pub fn new_tab() -> Tab {
                tab! {
                    "33333333-3333-4333-8333-333333333333"
                    Meta: E Minor 3 _4 118
                    Tracks: [
                        {chord Chord [
                            $duration = D_1_2
                            "Em" Chord ( 6: 3- 5 )
                        ]}
                    ]
                    Sections: [
                        {verse Verse [
                            { chord [ "Em" 1 ] }
                        ]}
                    ]
                    Form: verse
                }
            }
            "#,
        );
        let html = render_songbook_html(&tab, &SongbookOptions::default()).unwrap();
        // Sum of flex-grow must be >= 1 (integer dur_key = 750) so CSS flex fills 100% of 3/4 bars
        assert!(html.contains(r#"class="deck-bg-seg" style="flex:750 1 0;"#));
        assert!(html.contains(r#"class="rib-seg" style="flex:750 1 0;"#));
        assert!(!html.contains("flex:0.7500 1 0"));
    }
}
