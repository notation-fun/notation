use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use notation_tab::prelude::*;

fn usage() {
    eprintln!(
        "Usage: songbook_build --out <out_dir> [--title <name>] [--cols <n>] [--strict] <dir_or_file>..."
    );
}

fn collect_inputs(path: &Path, out: &mut Vec<PathBuf>) -> anyhow::Result<()> {
    if path.is_file() {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        if (ext == "rs" && !matches!(name, "main.rs" | "mod.rs" | "lib.rs")) || ext == "ron" {
            out.push(path.to_path_buf());
        }
        return Ok(());
    }
    if path.is_dir() {
        let mut entries: Vec<PathBuf> = fs::read_dir(path)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        entries.sort();
        for p in entries {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if name.starts_with('.') || name == "target" {
                continue;
            }
            collect_inputs(&p, out)?;
        }
    }
    Ok(())
}

fn load_tab(path: &Path) -> anyhow::Result<Tab> {
    let s = path.to_string_lossy();
    if path.extension().and_then(|e| e.to_str()) == Some("ron") {
        let bytes = fs::read(path)?;
        Ok(ron::de::from_bytes::<Tab>(&bytes)?)
    } else {
        parse_get_tab_file(&s)
    }
}

fn make_unique_slug(path: &Path, used: &mut HashSet<String>) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("song")
        .to_string();
    if used.insert(stem.clone()) {
        return stem;
    }
    if let Some(parent) = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
    {
        let candidate = format!("{}_{}", parent, stem);
        if used.insert(candidate.clone()) {
            return candidate;
        }
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{}_{}", stem, n);
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        usage();
        process::exit(if args.is_empty() { 2 } else { 0 });
    }

    let mut out_dir: Option<PathBuf> = None;
    let mut site_title = "Guitar Songbook".to_string();
    let mut cols: usize = 4;
    let mut strict = false;
    let mut inputs: Vec<PathBuf> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                out_dir = args.get(i).map(PathBuf::from);
            }
            "--title" => {
                i += 1;
                if let Some(t) = args.get(i) {
                    site_title = t.clone();
                }
            }
            "--cols" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    cols = v.max(1);
                }
            }
            "--strict" => strict = true,
            arg if arg.starts_with('-') => {
                eprintln!("Unknown option: {}", arg);
                usage();
                process::exit(2);
            }
            arg => inputs.push(PathBuf::from(arg)),
        }
        i += 1;
    }

    let out_dir = out_dir.unwrap_or_else(|| {
        eprintln!("--out <out_dir> is required");
        usage();
        process::exit(2);
    });
    if inputs.is_empty() {
        eprintln!("At least one input directory or file is required");
        usage();
        process::exit(2);
    }

    let mut files: Vec<PathBuf> = Vec::new();
    for inp in &inputs {
        if let Err(err) = collect_inputs(inp, &mut files) {
            eprintln!("Failed to scan {}: {}", inp.display(), err);
            process::exit(1);
        }
    }

    let songs_dir = out_dir.join("songs");
    if let Err(err) = fs::create_dir_all(&songs_dir) {
        eprintln!("Failed to create {}: {}", songs_dir.display(), err);
        process::exit(1);
    }

    let mut used_slugs: HashSet<String> = HashSet::new();
    let mut entries: Vec<SongIndexEntry> = Vec::new();
    let mut failed_count = 0usize;

    for file in &files {
        let tab = match load_tab(file) {
            Ok(t) => t,
            Err(err) => {
                eprintln!("PARSE ERROR in {}: {}", file.display(), err);
                failed_count += 1;
                continue;
            }
        };

        let report = check_tab(&tab);
        if strict && (!report.is_ok() || report.warnings() > 0) {
            eprintln!(
                "CHECK FAILED (--strict) in {}: {} error(s), {} warning(s)",
                file.display(),
                report.errors(),
                report.warnings()
            );
            failed_count += 1;
            continue;
        }

        let slug = make_unique_slug(file, &mut used_slugs);
        let rel_href = format!("songs/{}.html", slug);
        let meta = infer_song_meta(file);

        let opts = SongbookOptions {
            title: meta.title.clone(),
            artist: meta.artist.clone(),
            source: meta.source.clone(),
            cols,
            back_href: Some("../index.html".to_string()),
        };

        let html = match render_songbook_html(&tab, &opts) {
            Ok(h) => h,
            Err(err) => {
                eprintln!("RENDER ERROR in {}: {}", file.display(), err);
                failed_count += 1;
                continue;
            }
        };

        let out_file = songs_dir.join(format!("{}.html", slug));
        if let Err(err) = fs::write(&out_file, html.as_bytes()) {
            eprintln!("Failed to write {}: {}", out_file.display(), err);
            process::exit(1);
        }

        match build_song_index_entry(&tab, file, &slug, &rel_href, &meta, &report) {
            Ok(entry) => {
                println!(
                    "  [OK] {:28} | {:10} | Capo {} | {:3}b | {} | {}",
                    entry.slug,
                    entry.key,
                    entry.capo,
                    entry.unique_bars,
                    if entry.has_tab { "TAB " } else { "    " },
                    entry.title
                );
                entries.push(entry);
            }
            Err(err) => {
                eprintln!("INDEX ERROR in {}: {}", file.display(), err);
                failed_count += 1;
            }
        }
    }

    let index_html = render_songbook_index_html(&site_title, &entries);
    let index_path = out_dir.join("index.html");
    if let Err(err) = fs::write(&index_path, index_html.as_bytes()) {
        eprintln!("Failed to write {}: {}", index_path.display(), err);
        process::exit(1);
    }

    let catalog_json = render_catalog_json(&entries);
    let catalog_path = out_dir.join("catalog.json");
    if let Err(err) = fs::write(&catalog_path, catalog_json.as_bytes()) {
        eprintln!("Failed to write {}: {}", catalog_path.display(), err);
        process::exit(1);
    }

    println!(
        "\nBuilt songbook: {} song(s) -> {} ({} bytes) + {}",
        entries.len(),
        index_path.display(),
        index_html.len(),
        catalog_path.display()
    );
    if failed_count > 0 {
        eprintln!("{} file(s) failed", failed_count);
        process::exit(1);
    }
}
