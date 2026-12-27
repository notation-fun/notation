use std::collections::{HashMap, HashSet};
use std::fmt::Display;

use notation_model::prelude as model;
use notation_proto::prelude::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Severity::Error => write!(f, "ERROR"),
            Severity::Warning => write!(f, "WARN"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub severity: Severity,
    pub location: String,
    pub message: String,
}

impl Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}: {}", self.severity, self.location, self.message)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CheckReport {
    pub diagnostics: Vec<Diagnostic>,
    pub total_bars: usize,
    pub total_sections: usize,
    pub form_len: usize,
}

impl CheckReport {
    pub fn errors(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
    }

    pub fn warnings(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count()
    }

    pub fn is_ok(&self) -> bool {
        self.errors() == 0
    }

    fn push(&mut self, severity: Severity, location: impl Into<String>, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic {
            severity,
            location: location.into(),
            message: message.into(),
        });
    }
}

const DURATION_EPS: f32 = 0.002;

fn index_of_mark(entries: &[ProtoEntry], begin: usize, mark: &str) -> Option<usize> {
    for (i, entry) in entries.iter().enumerate().skip(begin) {
        if entry.is_mark_str(mark) {
            return Some(i);
        }
    }
    None
}

/// Validate a parsed `ProtoTab` for structural, reference, and rhythmic integrity.
pub fn check_tab(tab: &Tab) -> CheckReport {
    let mut report = CheckReport {
        diagnostics: Vec::new(),
        total_bars: 0,
        total_sections: tab.sections.len(),
        form_len: tab.form.sections.len(),
    };

    let bar_units = tab.meta.bar_units().0;

    // 1. Index tracks and check duplicate track ids / duplicate non-"|" marks.
    let mut track_map: HashMap<&str, &Track> = HashMap::new();
    for track in &tab.tracks {
        if track_map.insert(track.id.as_str(), track).is_some() {
            report.push(
                Severity::Error,
                format!("track:{}", track.id),
                "duplicate track id",
            );
        }
        let mut seen_marks: HashSet<&str> = HashSet::new();
        for entry in &track.entries {
            if let Some(mark) = entry.as_mark() {
                if mark != "|" && !seen_marks.insert(mark.as_str()) {
                    report.push(
                        Severity::Warning,
                        format!("track:{}", track.id),
                        format!("duplicate mark {:?}", mark),
                    );
                }
            }
        }
    }

    // 2. Index sections and check Form references.
    let mut section_map: HashMap<&str, &Section> = HashMap::new();
    for section in &tab.sections {
        if section_map.insert(section.id.as_str(), section).is_some() {
            report.push(
                Severity::Error,
                format!("section:{}", section.id),
                "duplicate section id",
            );
        }
    }

    let mut section_round_counts: HashMap<&str, usize> = HashMap::new();
    for form_sec in &tab.form.sections {
        if let Some(sec) = section_map.get(form_sec.as_str()) {
            *section_round_counts.entry(form_sec.as_str()).or_insert(0) += 1;
            report.total_bars += sec.bars.len();
        } else {
            report.push(
                Severity::Error,
                "form",
                format!("section {:?} in Form not found in Sections", form_sec),
            );
        }
    }

    for section in &tab.sections {
        if !section_round_counts.contains_key(section.id.as_str()) {
            report.push(
                Severity::Warning,
                format!("section:{}", section.id),
                "section is never referenced in Form",
            );
        }
    }

    // 3. Validate every section -> bar -> layer -> slice.
    for section in &tab.sections {
        let max_round = *section_round_counts.get(section.id.as_str()).unwrap_or(&0);
        for (bar_idx, bar) in section.bars.iter().enumerate() {
            let bar_loc = format!("section:{} bar#{}", section.id, bar_idx + 1);
            for layer in &bar.layers {
                let Some(track) = track_map.get(layer.track.as_str()) else {
                    report.push(
                        Severity::Error,
                        &bar_loc,
                        format!("track {:?} not found", layer.track),
                    );
                    continue;
                };

                for slice in &layer.slices {
                    let slice_loc = format!("{} track:{} {}", bar_loc, layer.track, slice);

                    // Check round bounds if section is used in Form.
                    if max_round > 0 {
                        if let Some(rounds) = &slice.rounds {
                            for &r in rounds {
                                if r == 0 || r > max_round {
                                    report.push(
                                        Severity::Warning,
                                        &slice_loc,
                                        format!(
                                            "round @{} is out of range (section plays {} time(s))",
                                            r, max_round
                                        ),
                                    );
                                }
                            }
                        }
                    }

                    // Resolve begin/end explicitly so missing marks are reported as errors.
                    let range = match (&slice.begin, &slice.end) {
                        (SliceBegin::Mark(b), SliceEnd::Mark(e)) => {
                            match index_of_mark(&track.entries, 0, b) {
                                None => {
                                    report.push(
                                        Severity::Error,
                                        &slice_loc,
                                        format!("begin mark {:?} not found in track {:?}", b, layer.track),
                                    );
                                    None
                                }
                                Some(start_mark_idx) => {
                                    let start = start_mark_idx + 1;
                                    match index_of_mark(&track.entries, start, e) {
                                        None => {
                                            report.push(
                                                Severity::Error,
                                                &slice_loc,
                                                format!("end mark {:?} not found after {:?}", e, b),
                                            );
                                            None
                                        }
                                        Some(end_idx) => Some((start, end_idx)),
                                    }
                                }
                            }
                        }
                        (SliceBegin::Mark(b), SliceEnd::Count(c)) => {
                            match index_of_mark(&track.entries, 0, b) {
                                None => {
                                    report.push(
                                        Severity::Error,
                                        &slice_loc,
                                        format!("begin mark {:?} not found in track {:?}", b, layer.track),
                                    );
                                    None
                                }
                                Some(start_mark_idx) => {
                                    let start = start_mark_idx + 1;
                                    let end = start + *c;
                                    if end > track.entries.len() {
                                        report.push(
                                            Severity::Error,
                                            &slice_loc,
                                            format!(
                                                "count {} exceeds track length after {:?}",
                                                c, b
                                            ),
                                        );
                                        None
                                    } else {
                                        Some((start, end))
                                    }
                                }
                            }
                        }
                        (SliceBegin::Index(start), SliceEnd::Mark(e)) => {
                            match index_of_mark(&track.entries, *start, e) {
                                None => {
                                    report.push(
                                        Severity::Error,
                                        &slice_loc,
                                        format!("end mark {:?} not found after index {}", e, start),
                                    );
                                    None
                                }
                                Some(end_idx) => Some((*start, end_idx.saturating_sub(1))),
                            }
                        }
                        (SliceBegin::Index(start), SliceEnd::Count(c)) => {
                            let end = start + *c;
                            if end > track.entries.len() {
                                report.push(
                                    Severity::Error,
                                    &slice_loc,
                                    format!("index {} + count {} exceeds track length", start, c),
                                );
                                None
                            } else {
                                Some((*start, end))
                            }
                        }
                    };

                    if let Some((start, end)) = range {
                        let entries = &track.entries[start..end];
                        if entries.is_empty() {
                            report.push(Severity::Error, &slice_loc, "slice resolves to 0 entries");
                            continue;
                        }
                        let dur_sum: f32 = entries
                            .iter()
                            .map(|e| Units::from(e.duration()).0)
                            .sum();
                        let diff = dur_sum - bar_units;
                        if diff.abs() > DURATION_EPS {
                            let sev = if diff > DURATION_EPS {
                                Severity::Error
                            } else {
                                Severity::Warning
                            };
                            report.push(
                                sev,
                                &slice_loc,
                                format!(
                                    "duration sum {:.4} != bar_units {:.4} (delta {:+.4})",
                                    dur_sum, bar_units, diff
                                ),
                            );
                        }
                    }
                }
            }
        }
    }

    // 4. Verify notation_model::Tab::try_parse_arc succeeds.
    if let Err(err) = model::Tab::try_parse_arc(tab.clone(), false, None) {
        report.push(
            Severity::Error,
            "model",
            format!("Tab::try_parse_arc failed: {}", err),
        );
    }

    report
}

/// Produce a concise Songbook-oriented text summary of a `ProtoTab`.
pub fn format_songbook_summary(tab: &Tab) -> String {
    let mut out = String::new();
    let Ok(model_tab) = model::Tab::try_parse_arc(tab.clone(), false, None) else {
        return format!("(failed to parse model for {})\n", tab);
    };

    let capo = model_tab
        .get_track_of_kind(TrackKind::Guitar)
        .and_then(|t| t.get_fretboard6())
        .map(|f| f.capo)
        .unwrap_or(0);

    out.push_str(&format!(
        "Tab: {} | Capo: {} | Bars: {} | Form: {:?}\n",
        model_tab.meta, capo, model_tab.bars.len(), tab.form.sections
    ));

    let mut cur_section_ordinal = usize::MAX;
    for bar in &model_tab.bars {
        if bar.props.section_ordinal != cur_section_ordinal {
            cur_section_ordinal = bar.props.section_ordinal;
            out.push_str(&format!(
                "\n[{} ({}) #{}]\n",
                bar.section.id, bar.section.kind, bar.props.section_round
            ));
        }

        // Collect chord/shape marks or chord names.
        let mut shapes: Vec<String> = Vec::new();
        if let Some(lane) = bar.get_lane_of_kind(model::LaneKind::Shapes, None) {
            for e in &lane.entries {
                if let Some(mark) = e.props.slice.begin_mark() {
                    let clean = ProtoEntry::trim_comments(&mark);
                    if !shapes.contains(&clean) {
                        shapes.push(clean);
                    }
                }
            }
        }
        let chords: Vec<String> = bar
            .get_chords()
            .into_iter()
            .map(|c| format!("{}", c))
            .collect();
        let chord_str = if !shapes.is_empty() {
            shapes.join(" -> ")
        } else if !chords.is_empty() {
            chords.join(" -> ")
        } else {
            "-".to_string()
        };

        let mut words: Vec<String> = Vec::new();
        if let Some(lane) = bar.get_lane_of_kind(model::LaneKind::Lyrics, None) {
            for e in &lane.entries {
                if let ProtoEntry::Lyric(LyricEntry::Word(word, _)) = e.proto() {
                    if !word.text.is_empty() {
                        words.push(word.text.clone());
                    }
                }
            }
        }

        let has_picks = bar.get_lane_of_kind(model::LaneKind::Strings, None).is_some();
        let tab_tag = if has_picks { " [TAB]" } else { "" };
        out.push_str(&format!(
            "  {:02} | {:<18} | {}{}\n",
            bar.props.bar_number,
            chord_str,
            words.join(" "),
            tab_tag
        ));
    }

    out
}

trait SliceBeginExt {
    fn begin_mark(&self) -> Option<String>;
}

impl SliceBeginExt for Slice {
    fn begin_mark(&self) -> Option<String> {
        match &self.begin {
            SliceBegin::Mark(m) => Some(m.clone()),
            SliceBegin::Index(_) => None,
        }
    }
}
