use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use notation_model::prelude as model;
use notation_proto::prelude::*;

use crate::check::CheckReport;
use crate::render::{
    escape_html, extract_lyrics, format_chord_degree_html, join_lyrics_natural, shape_label,
    syllable_bg, syllable_ink, syllable_tint,
};

#[derive(Clone, Debug, Default)]
pub struct SongMeta {
    pub title: String,
    pub artist: String,
    pub source: String,
    pub language: Option<String>,
    pub category: String,
    pub status: String,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SongChordPill {
    pub label: String,
    pub degree: String,
    pub bg: String,
    pub tint: String,
    pub ink: String,
}

#[derive(Clone, Debug)]
pub struct SongIndexEntry {
    pub slug: String,
    pub href: String,
    pub title: String,
    pub artist: String,
    pub source: String,
    pub language: String,
    pub category: String,
    pub status: String,
    pub tags: Vec<String>,
    pub key: String,
    pub key_root: String,
    pub capo: u8,
    pub signature: String,
    pub bpm: u16,
    pub total_bars: usize,
    pub unique_bars: usize,
    pub sections: usize,
    pub has_tab: bool,
    pub has_lyrics: bool,
    pub chords: Vec<SongChordPill>,
    pub lyrics_preview: String,
    pub lyrics_search: String,
    pub check_errors: usize,
    pub check_warnings: usize,
}

fn contains_cjk(s: &str) -> bool {
    s.chars().any(|c| {
        let cp = c as u32;
        (0x4E00..=0x9FFF).contains(&cp)
            || (0x3400..=0x4DBF).contains(&cp)
            || (0x3000..=0x303F).contains(&cp)
    })
}

fn title_case_slug(stem: &str) -> String {
    stem.split('_')
        .filter(|p| !p.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => {
                    let mut out = first.to_uppercase().to_string();
                    out.push_str(chars.as_str());
                    out
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn infer_category_from_path(path: &Path) -> String {
    let parts: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    for cat in ["classical", "fingerstyle", "beginner", "drafts", "songs"] {
        if parts.iter().any(|p| p == cat) {
            return cat.to_string();
        }
    }
    "songs".to_string()
}

fn infer_artist_from_path(path: &Path) -> String {
    let Some(parent) = path.parent() else {
        return String::new();
    };
    let Some(parent_name) = parent.file_name().and_then(|s| s.to_str()) else {
        return String::new();
    };
    let lower = parent_name.to_lowercase();
    if matches!(
        lower.as_str(),
        "songs" | "src" | "tabs" | "classical" | "fingerstyle" | "beginner" | "drafts"
    ) {
        return String::new();
    }
    title_case_slug(parent_name)
}

/// Infer song metadata from `.rs` comment headers and path conventions.
/// Supported comment lines near top of file:
/// - `// Title - Artist`
/// - `// Source: ...`
/// - `// Lang: CN|EN|Instrumental`
/// - `// Tags: folk, ballad`
/// - `// Category: songs|classical|fingerstyle|beginner|drafts`
pub fn infer_song_meta(path: &Path) -> SongMeta {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("untitled");
    let mut title = title_case_slug(stem);
    let mut artist = infer_artist_from_path(path);
    let mut source = String::new();
    let mut language: Option<String> = None;
    let mut category = infer_category_from_path(path);
    let mut status: Option<String> = None;
    let mut tags: Vec<String> = Vec::new();
    let mut explicit_title = false;

    if path.extension().and_then(|e| e.to_str()) == Some("rs") {
        if let Ok(content) = fs::read_to_string(path) {
            for line in content.lines().take(20) {
                let trimmed = line.trim();
                let Some(rest) = trimmed.strip_prefix("//") else {
                    continue;
                };
                let rest = rest.trim();
                if rest.is_empty() {
                    continue;
                }
                if let Some(src) = rest.strip_prefix("Source:") {
                    source = src.trim().to_string();
                } else if let Some(lang) = rest
                    .strip_prefix("Lang:")
                    .or_else(|| rest.strip_prefix("Language:"))
                {
                    let l = lang.trim();
                    if !l.is_empty() {
                        language = Some(l.to_string());
                    }
                } else if let Some(t) = rest.strip_prefix("Tags:") {
                    for part in t.split(',') {
                        let tag = part.trim();
                        if !tag.is_empty() && !tags.iter().any(|x| x.eq_ignore_ascii_case(tag)) {
                            tags.push(tag.to_string());
                        }
                    }
                } else if let Some(cat) = rest.strip_prefix("Category:") {
                    let c = cat.trim().to_lowercase();
                    if !c.is_empty() {
                        category = c;
                    }
                } else if let Some(st) = rest.strip_prefix("Status:") {
                    let s = st.trim().to_lowercase();
                    if !s.is_empty() {
                        status = Some(s);
                    }
                } else if !rest.starts_with("Tier ")
                    && !rest.to_lowercase().starts_with("photo book")
                    && !explicit_title
                {
                    if let Some((t, a)) = rest.split_once(" - ") {
                        title = t.trim().to_string();
                        artist = a.trim().to_string();
                        explicit_title = true;
                    }
                } else if rest.to_lowercase().starts_with("photo book") && source.is_empty() {
                    source = rest.to_string();
                }
            }
        }
    }

    let status = status.unwrap_or_else(|| {
        if category == "drafts" {
            "draft".to_string()
        } else {
            "verified".to_string()
        }
    });

    SongMeta {
        title,
        artist,
        source,
        language,
        category,
        status,
        tags,
    }
}

fn bpm_value(tempo: &Tempo) -> u16 {
    let s = format!("{:?}", tempo);
    s.trim_start_matches("Bpm(")
        .trim_end_matches(')')
        .parse::<u16>()
        .unwrap_or(0)
}

fn strip_html_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

pub fn build_song_index_entry(
    tab: &Tab,
    path: &Path,
    slug: &str,
    href: &str,
    meta_info: &SongMeta,
    report: &CheckReport,
) -> anyhow::Result<SongIndexEntry> {
    let model_tab = model::Tab::try_parse_arc(tab.clone(), false, None)?;
    let meta = &model_tab.meta;

    let mut capo: u8 = 0;
    for track in &tab.tracks {
        if matches!(track.kind, TrackKind::Guitar) {
            for entry in &track.entries {
                if let Some(fb) = entry.as_fretted6().and_then(|fe| fe.as_fretboard()) {
                    capo = fb.capo;
                    break;
                }
            }
        }
    }

    let mut chords: Vec<SongChordPill> = Vec::new();
    let mut seen_labels: HashSet<String> = HashSet::new();
    for bar in &model_tab.bars {
        if let Some(shapes_lane) = bar.get_lane_of_kind(model::LaneKind::Shapes, None) {
            for entry in &shapes_lane.entries {
                if entry
                    .proto()
                    .as_fretted6()
                    .and_then(|fe| fe.as_shape())
                    .is_some()
                {
                    let label = shape_label(entry);
                    if !label.is_empty() && seen_labels.insert(label.clone()) {
                        let chord = bar.get_chord_of_entry(entry);
                        let syl = chord.map(|c| c.root);
                        let degree = chord
                            .map(|c| strip_html_tags(&format_chord_degree_html(&c)))
                            .unwrap_or_default();
                        chords.push(SongChordPill {
                            label,
                            degree,
                            bg: syllable_bg(syl).to_string(),
                            tint: syllable_tint(syl).to_string(),
                            ink: syllable_ink(syl).to_string(),
                        });
                    }
                }
            }
        }
    }
    if chords.is_empty() {
        for bar in &model_tab.bars {
            if let Some(chord_lane) = bar.get_lane_of_kind(model::LaneKind::Chord, None) {
                for entry in &chord_lane.entries {
                    if let Some(chord) = entry.proto().as_core().and_then(|c| c.as_chord()) {
                        let deg = strip_html_tags(&format_chord_degree_html(chord));
                        if !deg.is_empty() && seen_labels.insert(deg.clone()) {
                            chords.push(SongChordPill {
                                label: deg.clone(),
                                degree: deg,
                                bg: syllable_bg(Some(chord.root)).to_string(),
                                tint: syllable_tint(Some(chord.root)).to_string(),
                                ink: syllable_ink(Some(chord.root)).to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    let has_tab = model_tab
        .bars
        .iter()
        .any(|b| b.get_lane_of_kind(model::LaneKind::Strings, None).is_some());

    let mut lyric_chunks: Vec<String> = Vec::new();
    for bar in &model_tab.bars {
        let toks = extract_lyrics(bar);
        let text = join_lyrics_natural(&toks);
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            lyric_chunks.push(trimmed.to_string());
        }
    }
    let has_lyrics = !lyric_chunks.is_empty();
    let full_lyrics = lyric_chunks.join(" ");
    let lyrics_preview: String = full_lyrics.chars().take(110).collect();
    let lyrics_search: String = full_lyrics.chars().take(600).collect();

    let path_str = path.to_string_lossy();
    let language = if let Some(ref l) = meta_info.language {
        l.clone()
    } else if !has_lyrics
        && matches!(
            meta_info.category.as_str(),
            "classical" | "fingerstyle" | "beginner"
        )
    {
        "Instrumental".to_string()
    } else if contains_cjk(&meta_info.title)
        || contains_cjk(&meta_info.artist)
        || contains_cjk(&lyrics_preview)
    {
        "CN".to_string()
    } else if !has_lyrics && !path_str.contains("tabs-cn") {
        "Instrumental".to_string()
    } else if path_str.contains("tabs-cn") {
        "CN".to_string()
    } else {
        "EN".to_string()
    };

    let mut tags = meta_info.tags.clone();
    let mut add_tag = |t: &str| {
        if !tags.iter().any(|x| x.eq_ignore_ascii_case(t)) {
            tags.push(t.to_string());
        }
    };
    if has_tab {
        add_tag("TAB");
    }
    if has_lyrics {
        add_tag("Lyrics");
    } else {
        add_tag("Instrumental");
    }
    if capo > 0 {
        add_tag(&format!("Capo {}", capo));
    }

    let unique_bars: usize = tab.sections.iter().map(|s| s.bars.len()).sum();

    Ok(SongIndexEntry {
        slug: slug.to_string(),
        href: href.to_string(),
        title: meta_info.title.clone(),
        artist: meta_info.artist.clone(),
        source: meta_info.source.clone(),
        language,
        category: meta_info.category.clone(),
        status: meta_info.status.clone(),
        tags,
        key: format!("{} {}", meta.key, meta.scale),
        key_root: format!("{}", meta.key),
        capo,
        signature: format!("{}", meta.signature),
        bpm: bpm_value(&meta.tempo),
        total_bars: model_tab.bars.len(),
        unique_bars,
        sections: tab.sections.len(),
        has_tab,
        has_lyrics,
        chords,
        lyrics_preview,
        lyrics_search,
        check_errors: report.errors(),
        check_warnings: report.warnings(),
    })
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn render_catalog_json(entries: &[SongIndexEntry]) -> String {
    let mut out = String::from("[\n");
    for (idx, e) in entries.iter().enumerate() {
        if idx > 0 {
            out.push_str(",\n");
        }
        let tags_json = e
            .tags
            .iter()
            .map(|t| json_escape(t))
            .collect::<Vec<_>>()
            .join(", ");
        let chords_json = e
            .chords
            .iter()
            .map(|c| {
                format!(
                    r#"{{"label":{},"degree":{},"bg":{},"tint":{},"ink":{}}}"#,
                    json_escape(&c.label),
                    json_escape(&c.degree),
                    json_escape(&c.bg),
                    json_escape(&c.tint),
                    json_escape(&c.ink)
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let _ = write!(
            out,
            r#"  {{
    "slug": {},
    "href": {},
    "title": {},
    "artist": {},
    "source": {},
    "language": {},
    "category": {},
    "status": {},
    "tags": [{}],
    "key": {},
    "key_root": {},
    "capo": {},
    "signature": {},
    "bpm": {},
    "total_bars": {},
    "unique_bars": {},
    "sections": {},
    "has_tab": {},
    "has_lyrics": {},
    "chords": [{}],
    "lyrics_preview": {},
    "lyrics_search": {},
    "check_errors": {},
    "check_warnings": {}
  }}"#,
            json_escape(&e.slug),
            json_escape(&e.href),
            json_escape(&e.title),
            json_escape(&e.artist),
            json_escape(&e.source),
            json_escape(&e.language),
            json_escape(&e.category),
            json_escape(&e.status),
            tags_json,
            json_escape(&e.key),
            json_escape(&e.key_root),
            e.capo,
            json_escape(&e.signature),
            e.bpm,
            e.total_bars,
            e.unique_bars,
            e.sections,
            e.has_tab,
            e.has_lyrics,
            chords_json,
            json_escape(&e.lyrics_preview),
            json_escape(&e.lyrics_search),
            e.check_errors,
            e.check_warnings,
        );
    }
    out.push_str("\n]\n");
    out
}

/// Render a self-contained, offline-ready searchable `index.html` songbook home page.
pub fn render_songbook_index_html(site_title: &str, entries: &[SongIndexEntry]) -> String {
    let title_esc = escape_html(site_title);
    let catalog_json = render_catalog_json(entries);
    let catalog_json = catalog_json.trim();

    let total = entries.len();
    let with_tab = entries.iter().filter(|e| e.has_tab).count();
    let cn_count = entries.iter().filter(|e| e.language == "CN").count();
    let en_count = entries.iter().filter(|e| e.language == "EN").count();
    let inst_count = entries
        .iter()
        .filter(|e| e.language == "Instrumental")
        .count();
    let playtest_count = entries.iter().filter(|e| e.status == "playtest").count();
    let active_cats: Vec<(&str, &str)> = [
        ("songs", "Songs"),
        ("classical", "Classical"),
        ("fingerstyle", "Fingerstyle"),
        ("drafts", "Drafts"),
        ("beginner", "Beginner"),
    ]
    .into_iter()
    .filter(|(k, _)| entries.iter().any(|e| e.category == *k))
    .collect();
    let cat_bar_html = if active_cats.len() > 1 {
        let pills = active_cats
            .iter()
            .map(|(k, label)| {
                format!(
                    r#"        <button type="button" class="pill" data-cat="{k}" onclick="setCat('{k}')">{label}</button>"#
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            r#"      <div class="pill-bar" id="cat-bar">
        <button type="button" class="pill active" data-cat="all" onclick="setCat('all')">All Types</button>
{pills}
      </div>"#
        )
    } else {
        String::new()
    };
    let inst_stat = if inst_count > 0 {
        format!(r#"<span class="stat-pill">{inst_count} Inst</span>"#)
    } else {
        String::new()
    };
    let inst_lang_pill = if inst_count > 0 {
        r#"        <button type="button" class="pill" data-lang="Instrumental" onclick="setLang('Instrumental')">Instrumental</button>"#
    } else {
        ""
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>{title_esc}</title>
<style>
  :root {{
    --paper: #FCF9F4;
    --surface: #FFFFFF;
    --surface-soft: #F5EFE6;
    --hairline: rgba(90, 72, 56, 0.14);
    --hairline-strong: rgba(90, 72, 56, 0.28);
    --ink: #201B17;
    --muted: #7C6E62;
    --quiet: #A6988B;
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    padding: 24px 24px 48px;
    background: var(--paper);
    color: var(--ink);
    font-family: -apple-system, BlinkMacSystemFont, "PingFang SC", "Noto Sans SC", "Segoe UI", Roboto, sans-serif;
    line-height: 1.4;
  }}
  .page {{
    max-width: 1180px;
    margin: 0 auto;
  }}
  .hero {{
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: 10px 20px;
    padding-bottom: 14px;
    border-bottom: 1.5px solid var(--hairline-strong);
    margin-bottom: 16px;
  }}
  .hero h1 {{
    margin: 0;
    font-size: 26px;
    font-weight: 800;
    letter-spacing: -0.025em;
  }}
  .hero-sub {{
    margin-top: 3px;
    font-size: 13px;
    color: var(--muted);
  }}
  .stats-row {{
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
    font-weight: 600;
  }}
  .stat-pill {{
    background: var(--surface-soft);
    padding: 3px 9px;
    border-radius: 999px;
  }}

  /* Search & Filters */
  .search-wrap {{
    position: relative;
    margin-bottom: 12px;
  }}
  .search-input {{
    width: 100%;
    padding: 11px 76px 11px 16px;
    border-radius: 10px;
    border: 1.5px solid var(--hairline-strong);
    background: var(--surface);
    color: var(--ink);
    font-size: 15px;
    outline: none;
    transition: border-color 0.14s ease, box-shadow 0.14s ease;
  }}
  .search-input:focus {{
    border-color: #26201C;
    box-shadow: 0 3px 14px rgba(40, 28, 18, 0.08);
  }}
  .search-input::placeholder {{ color: var(--quiet); }}
  .search-kbd {{
    position: absolute;
    right: 12px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    align-items: center;
    gap: 6px;
  }}
  .kbd {{
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 11px;
    font-weight: 700;
    color: var(--muted);
    background: var(--surface-soft);
    border: 1px solid var(--hairline);
    border-radius: 4px;
    padding: 1px 6px;
  }}
  .clear-btn {{
    display: none;
    appearance: none;
    border: 1px solid var(--hairline-strong);
    background: var(--surface);
    color: var(--muted);
    font-size: 11px;
    font-weight: 700;
    border-radius: 5px;
    padding: 2px 7px;
    cursor: pointer;
  }}
  .clear-btn.visible {{ display: inline-block; }}
  .clear-btn:hover {{ color: var(--ink); border-color: var(--ink); }}

  .toolbar {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 14px;
    margin-bottom: 16px;
  }}
  .filter-group {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }}
  .pill-bar {{
    display: inline-flex;
    flex-wrap: wrap;
    background: #EFE9E1;
    padding: 2.5px;
    border-radius: 8px;
    gap: 2px;
  }}
  .pill {{
    appearance: none;
    border: none;
    background: transparent;
    padding: 4px 10px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 700;
    color: var(--muted);
    cursor: pointer;
    transition: all 0.12s ease;
  }}
  .pill:hover {{ color: var(--ink); }}
  .pill.active {{
    background: var(--surface);
    color: var(--ink);
    box-shadow: 0 1px 3px rgba(40, 28, 18, 0.10);
  }}
  .toggle-btn {{
    appearance: none;
    border: 1px solid var(--hairline-strong);
    background: var(--surface);
    padding: 4px 10px;
    border-radius: 7px;
    font-size: 12px;
    font-weight: 700;
    color: var(--muted);
    cursor: pointer;
    transition: all 0.12s ease;
  }}
  .toggle-btn:hover {{ color: var(--ink); border-color: var(--ink); }}
  .toggle-btn.active {{
    background: #26201C;
    color: #FCF9F4;
    border-color: #26201C;
  }}
  .sort-select {{
    appearance: none;
    border: 1px solid var(--hairline-strong);
    background: var(--surface);
    color: var(--ink);
    padding: 4px 10px;
    border-radius: 7px;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }}

  .results-bar {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12px;
    color: var(--muted);
    margin-bottom: 10px;
    font-weight: 600;
  }}

  /* Cards Grid */
  .grid {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 12px;
  }}
  .card {{
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: var(--surface);
    border: 1px solid var(--hairline);
    border-radius: 10px;
    padding: 13px 15px 12px;
    text-decoration: none;
    color: inherit;
    transition: border-color 0.14s ease, box-shadow 0.14s ease, transform 0.14s ease;
  }}
  .card:hover {{
    border-color: #26201C;
    box-shadow: 0 5px 18px rgba(40, 28, 18, 0.08);
    transform: translateY(-1px);
  }}
  .card-top {{
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }}
  .card-title {{
    font-size: 16.5px;
    font-weight: 800;
    letter-spacing: -0.015em;
    color: var(--ink);
  }}
  .card-artist {{
    font-size: 13px;
    color: var(--muted);
    font-weight: 500;
    margin-top: 1px;
  }}
  .badges {{
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 4px;
    flex-shrink: 0;
  }}
  .badge {{
    font-size: 10.5px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    padding: 1.5px 6px;
    border-radius: 4px;
    background: var(--surface-soft);
    color: var(--muted);
  }}
  .badge-tab {{
    background: #26201C;
    color: #FCF9F4;
  }}
  .badge-draft {{
    border: 1px dashed var(--hairline-strong);
    background: transparent;
  }}
  .badge-playtest {{
    background: #EFE5D8;
    color: #5C3D1E;
    border: 1px solid rgba(130, 88, 42, 0.35);
  }}

  .meta-strip {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    font-size: 12px;
    font-weight: 600;
    color: var(--muted);
  }}
  .capo-on {{
    color: var(--ink);
    background: #EFE5D8;
    padding: 0.5px 6px;
    border-radius: 999px;
  }}

  .chord-strip {{
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }}
  .chord-chip {{
    font-size: 11px;
    font-weight: 800;
    padding: 1px 6px;
    border-radius: 4px;
    border-top: 2px solid transparent;
    line-height: 1.45;
  }}
  .chord-more {{
    font-size: 11px;
    font-weight: 700;
    color: var(--quiet);
    padding: 1px 4px;
  }}

  .lyric-preview {{
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .source-line {{
    font-size: 11px;
    color: var(--quiet);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: auto;
  }}

  /* Compact Table Mode */
  body.list-mode .grid {{
    display: flex;
    flex-direction: column;
    gap: 5px;
  }}
  body.list-mode .card {{
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
    padding: 8px 13px;
    gap: 12px;
    border-radius: 8px;
  }}
  body.list-mode .card:hover {{ transform: none; }}
  body.list-mode .card-top {{
    flex: 1 1 260px;
    align-items: baseline;
    justify-content: flex-start;
    gap: 10px;
  }}
  body.list-mode .card-artist {{ margin-top: 0; }}
  body.list-mode .badges {{ order: 3; }}
  body.list-mode .meta-strip {{ flex: 0 0 auto; }}
  body.list-mode .chord-strip {{ flex: 1 1 220px; justify-content: flex-end; }}
  body.list-mode .lyric-preview,
  body.list-mode .source-line {{ display: none; }}

  .empty {{
    text-align: center;
    padding: 48px 16px;
    color: var(--muted);
    font-size: 14px;
    border: 1px dashed var(--hairline-strong);
    border-radius: 10px;
  }}

  @media (max-width: 720px) {{
    body {{ padding: 14px 14px 36px; }}
    .grid {{ grid-template-columns: 1fr; }}
    body.list-mode .card {{ flex-wrap: wrap; }}
    body.list-mode .chord-strip {{ justify-content: flex-start; }}
  }}
</style>
</head>
<body>
<div class="page">
  <header class="hero">
    <div>
      <h1>{title_esc}</h1>
      <div class="hero-sub">Static-first guitar songbook — search by title, artist, lyrics, key, capo, or chords</div>
    </div>
    <div class="stats-row">
      <span class="stat-pill">{total} songs</span>
      <span class="stat-pill">{with_tab} with TAB</span>
      <span class="stat-pill">{cn_count} CN</span>
      <span class="stat-pill">{en_count} EN</span>
      {inst_stat}
      {playtest_stat}
    </div>
  </header>

  <div class="search-wrap">
    <input id="q" class="search-input" type="search" autocomplete="off" spellcheck="false"
      placeholder="Search title, artist, lyrics, chord (e.g. Am7, F7), key (e.g. G Major), capo…" />
    <div class="search-kbd">
      <button type="button" id="clear-btn" class="clear-btn" onclick="clearSearch()">Clear</button>
      <span class="kbd">/</span>
    </div>
  </div>

  <div class="toolbar">
    <div class="filter-group">
      <div class="pill-bar" id="lang-bar">
        <button type="button" class="pill active" data-lang="all" onclick="setLang('all')">All</button>
        <button type="button" class="pill" data-lang="CN" onclick="setLang('CN')">CN</button>
        <button type="button" class="pill" data-lang="EN" onclick="setLang('EN')">EN</button>
{inst_lang_pill}
      </div>
{cat_bar_html}
    </div>
    <div class="filter-group">
      <button type="button" class="toggle-btn" id="btn-playtest" onclick="toggleFlag('playtest')">Play-Test Queue ({playtest_count})</button>
      <button type="button" class="toggle-btn" id="btn-tab" onclick="toggleFlag('tab')">With TAB</button>
      <button type="button" class="toggle-btn" id="btn-capo0" onclick="toggleFlag('capo0')">Capo 0</button>
      <button type="button" class="toggle-btn" id="btn-list" onclick="toggleList()">Compact List</button>
      <select id="sort-sel" class="sort-select" onchange="render()">
        <option value="default">Sort: Category + Title</option>
        <option value="title">Sort: Title A–Z</option>
        <option value="artist">Sort: Artist</option>
        <option value="key">Sort: Key</option>
        <option value="bpm">Sort: Tempo (BPM)</option>
        <option value="chords">Sort: Fewest Chords</option>
      </select>
    </div>
  </div>

  <div class="results-bar">
    <span id="results-count"></span>
    <span style="color:var(--quiet)">Press <code>/</code> to search · <code>Esc</code> to reset</span>
  </div>

  <main id="grid" class="grid"></main>
</div>

<script>
const CATALOG = {catalog_json};

const state = {{
  q: '',
  lang: 'all',
  cat: 'all',
  tabOnly: false,
  capo0Only: false,
  playtestOnly: false,
  listMode: false,
}};

const CAT_ORDER = {{ songs: 0, fingerstyle: 1, classical: 2, drafts: 3, beginner: 4 }};

function esc(s) {{
  return String(s || '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}}

function matchesQuery(item, tokens) {{
  if (!tokens.length) return true;
  const hay = (
    item.title + ' ' +
    item.artist + ' ' +
    item.slug.replace(/_/g, ' ') + ' ' +
    item.key + ' ' +
    'capo ' + item.capo + ' ' +
    item.category + ' ' +
    item.status + ' ' +
    item.language + ' ' +
    item.source + ' ' +
    item.tags.join(' ') + ' ' +
    item.chords.map(c => c.label + ' ' + c.degree).join(' ') + ' ' +
    item.lyrics_search
  ).toLowerCase();
  return tokens.every(t => hay.includes(t));
}}

function setLang(l) {{
  state.lang = l;
  document.querySelectorAll('#lang-bar .pill').forEach(b => b.classList.toggle('active', b.dataset.lang === l));
  render();
}}

function setCat(c) {{
  state.cat = c;
  document.querySelectorAll('#cat-bar .pill').forEach(b => b.classList.toggle('active', b.dataset.cat === c));
  render();
}}

function toggleFlag(which) {{
  if (which === 'tab') {{
    state.tabOnly = !state.tabOnly;
    document.getElementById('btn-tab').classList.toggle('active', state.tabOnly);
  }} else if (which === 'capo0') {{
    state.capo0Only = !state.capo0Only;
    document.getElementById('btn-capo0').classList.toggle('active', state.capo0Only);
  }} else if (which === 'playtest') {{
    state.playtestOnly = !state.playtestOnly;
    document.getElementById('btn-playtest').classList.toggle('active', state.playtestOnly);
  }}
  render();
}}

function toggleList() {{
  state.listMode = !state.listMode;
  document.body.classList.toggle('list-mode', state.listMode);
  document.getElementById('btn-list').classList.toggle('active', state.listMode);
}}

function clearSearch() {{
  const el = document.getElementById('q');
  el.value = '';
  state.q = '';
  document.getElementById('clear-btn').classList.remove('visible');
  render();
  el.focus();
}}

function render() {{
  const tokens = state.q.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const sortBy = document.getElementById('sort-sel').value;

  let items = CATALOG.filter(item => {{
    if (state.lang !== 'all' && item.language !== state.lang) return false;
    if (state.cat !== 'all' && item.category !== state.cat) return false;
    if (state.tabOnly && !item.has_tab) return false;
    if (state.capo0Only && item.capo !== 0) return false;
    if (state.playtestOnly && item.status !== 'playtest') return false;
    return matchesQuery(item, tokens);
  }});

  items.sort((a, b) => {{
    if (sortBy === 'title') return a.title.localeCompare(b.title, 'zh-CN');
    if (sortBy === 'artist') return (a.artist || 'zzz').localeCompare(b.artist || 'zzz', 'zh-CN') || a.title.localeCompare(b.title, 'zh-CN');
    if (sortBy === 'key') return a.key.localeCompare(b.key) || a.title.localeCompare(b.title, 'zh-CN');
    if (sortBy === 'bpm') return (a.bpm || 999) - (b.bpm || 999);
    if (sortBy === 'chords') return (a.chords.length || 999) - (b.chords.length || 999);
    const ca = CAT_ORDER[a.category] ?? 9;
    const cb = CAT_ORDER[b.category] ?? 9;
    if (ca !== cb) return ca - cb;
    return a.title.localeCompare(b.title, 'zh-CN');
  }});

  document.getElementById('results-count').textContent =
    items.length === CATALOG.length
      ? `Showing all ${{items.length}} songs`
      : `Showing ${{items.length}} of ${{CATALOG.length}} songs`;

  const grid = document.getElementById('grid');
  if (!items.length) {{
    grid.innerHTML = `<div class="empty">No matching songs. Try clearing a filter or searching by chord, key, or lyric.</div>`;
    return;
  }}

  const maxChords = state.listMode ? 6 : 9;
  grid.innerHTML = items.map(item => {{
    const shownChords = item.chords.slice(0, maxChords);
    const extra = item.chords.length - shownChords.length;
    const chordHtml = shownChords.map(c =>
      `<span class="chord-chip" style="background:${{esc(c.tint)}};border-top-color:${{esc(c.bg)}};color:${{esc(c.ink)}}">${{esc(c.label)}}</span>`
    ).join('') + (extra > 0 ? `<span class="chord-more">+${{extra}}</span>` : '');

    const badges = [
      `<span class="badge">${{esc(item.language)}}</span>`,
      item.category === 'drafts'
        ? `<span class="badge badge-draft">Draft</span>`
        : (item.category !== 'songs' ? `<span class="badge">${{esc(item.category)}}</span>` : ''),
      item.status === 'playtest'
        ? `<span class="badge badge-playtest">Play-Test</span>`
        : '',
      item.has_tab ? `<span class="badge badge-tab">TAB</span>` : '',
    ].filter(Boolean).join('');

    const capoHtml = item.capo > 0
      ? `<span class="capo-on">Capo ${{item.capo}}</span>`
      : `<span>Capo 0</span>`;

    const lyricHtml = item.lyrics_preview
      ? `<div class="lyric-preview">“${{esc(item.lyrics_preview)}}”</div>`
      : '';
    const sourceHtml = item.source
      ? `<div class="source-line">${{esc(item.source)}}</div>`
      : '';

    return `<a class="card" href="${{esc(item.href)}}">
      <div class="card-top">
        <div>
          <div class="card-title">${{esc(item.title)}}</div>
          ${{item.artist ? `<div class="card-artist">${{esc(item.artist)}}</div>` : ''}}
        </div>
        <div class="badges">${{badges}}</div>
      </div>
      <div class="meta-strip">
        <span>${{esc(item.key)}}</span>
        ${{capoHtml}}
        <span>${{esc(item.signature)}}</span>
        <span>${{item.bpm}} BPM</span>
        <span>${{item.unique_bars}}b</span>
      </div>
      ${{chordHtml ? `<div class="chord-strip">${{chordHtml}}</div>` : ''}}
      ${{lyricHtml}}
      ${{sourceHtml}}
    </a>`;
  }}).join('');
}}

const qInput = document.getElementById('q');
qInput.addEventListener('input', () => {{
  state.q = qInput.value;
  document.getElementById('clear-btn').classList.toggle('visible', state.q.length > 0);
  render();
}});

document.addEventListener('keydown', e => {{
  if (e.key === '/' && document.activeElement !== qInput) {{
    e.preventDefault();
    qInput.focus();
  }} else if (e.key === 'Escape') {{
    if (state.q) {{
      clearSearch();
    }} else if (document.activeElement === qInput) {{
      qInput.blur();
    }}
  }}
}});

render();
</script>
</body>
</html>
"##,
        playtest_stat = if playtest_count > 0 {
            format!(r#"<span class="stat-pill">{} play-test</span>"#, playtest_count)
        } else {
            String::new()
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_cases_slugs_and_detects_cjk() {
        assert_eq!(title_case_slug("hao_jiu_bu_jian"), "Hao Jiu Bu Jian");
        assert!(contains_cjk("好久不见"));
        assert!(!contains_cjk("Vincent - Don McLean"));
    }

    #[test]
    fn json_escape_handles_script_and_quotes() {
        assert_eq!(
            json_escape(r#"a "b" </script> & c"#),
            r#""a \"b\" \u003c/script\u003e \u0026 c""#
        );
    }

    #[test]
    fn renders_empty_index_cleanly() {
        let html = render_songbook_index_html("Test Book", &[]);
        assert!(html.contains("<title>Test Book</title>"));
        assert!(html.contains("const CATALOG = [\n\n];"));
    }
}
