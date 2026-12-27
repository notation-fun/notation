use std::env;
use std::fs;
use std::path::Path;
use std::process;

use notation_tab::prelude::*;

fn usage() {
    eprintln!(
        "Usage: tab_render <input.rs|input.ron> --out <output.html> [--title <t>] [--artist <a>] [--source <s>] [--cols <n>]"
    );
}

fn infer_meta_from_rs(path: &str) -> (String, String, String) {
    let mut title = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .replace('_', " ");
    let mut artist = String::new();
    let mut source = String::new();

    if let Ok(content) = fs::read_to_string(path) {
        for line in content.lines().take(15) {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("//") {
                let rest = rest.trim();
                if let Some(src) = rest.strip_prefix("Source:") {
                    source = src.trim().to_string();
                } else if !rest.starts_with("Tier ") && rest.contains(" - ") && artist.is_empty() {
                    if let Some((t, a)) = rest.split_once(" - ") {
                        title = t.trim().to_string();
                        artist = a.trim().to_string();
                    }
                }
            }
        }
    }

    (title, artist, source)
}

fn load_tab(path: &str) -> anyhow::Result<Tab> {
    if path.ends_with(".ron") {
        let bytes = fs::read(path)?;
        Ok(ron::de::from_bytes::<Tab>(&bytes)?)
    } else {
        parse_get_tab_file(path)
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        usage();
        process::exit(if args.is_empty() { 2 } else { 0 });
    }

    let mut input: Option<String> = None;
    let mut out_html: Option<String> = None;
    let mut title: Option<String> = None;
    let mut artist: Option<String> = None;
    let mut source: Option<String> = None;
    let mut cols: usize = 4;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                out_html = args.get(i).cloned();
            }
            "--title" => {
                i += 1;
                title = args.get(i).cloned();
            }
            "--artist" => {
                i += 1;
                artist = args.get(i).cloned();
            }
            "--source" => {
                i += 1;
                source = args.get(i).cloned();
            }
            "--cols" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    cols = v.max(1);
                }
            }
            arg if arg.starts_with('-') => {
                eprintln!("Unknown option: {}", arg);
                usage();
                process::exit(2);
            }
            arg => {
                if input.is_none() {
                    input = Some(arg.to_string());
                } else {
                    eprintln!("Unexpected argument: {}", arg);
                    usage();
                    process::exit(2);
                }
            }
        }
        i += 1;
    }

    let input = input.unwrap_or_else(|| {
        usage();
        process::exit(2);
    });
    let out_html = out_html.unwrap_or_else(|| {
        eprintln!("--out <output.html> is required");
        usage();
        process::exit(2);
    });

    let tab = match load_tab(&input) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("PARSE ERROR in {}: {}", input, err);
            process::exit(1);
        }
    };

    let (inf_title, inf_artist, inf_source) = infer_meta_from_rs(&input);
    let opts = SongbookOptions {
        title: title.unwrap_or(inf_title),
        artist: artist.unwrap_or(inf_artist),
        source: source.unwrap_or(inf_source),
        cols,
    };

    let html = match render_songbook_html(&tab, &opts) {
        Ok(h) => h,
        Err(err) => {
            eprintln!("RENDER ERROR: {}", err);
            process::exit(1);
        }
    };

    if let Some(parent) = Path::new(&out_html).parent() {
        if !parent.as_os_str().is_empty() {
            if let Err(err) = fs::create_dir_all(parent) {
                eprintln!("Failed to create dir {}: {}", parent.display(), err);
                process::exit(1);
            }
        }
    }

    if let Err(err) = fs::write(&out_html, html.as_bytes()) {
        eprintln!("Failed to write {}: {}", out_html, err);
        process::exit(1);
    }

    println!("Rendered {} -> {} ({} bytes)", input, out_html, html.len());
}
