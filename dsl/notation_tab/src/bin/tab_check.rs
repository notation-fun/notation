use std::env;
use std::fs;
use std::path::Path;
use std::process;

use notation_tab::prelude::*;

fn usage() {
    eprintln!("Usage: tab_check <input.rs|input.ron> [--out <output.ron>] [--summary] [--strict]");
}

fn load_tab(path: &str) -> anyhow::Result<Tab> {
    if path.ends_with(".ron") {
        let bytes = fs::read(path)?;
        let tab = ron::de::from_bytes::<Tab>(&bytes)?;
        Ok(tab)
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
    let mut out_ron: Option<String> = None;
    let mut show_summary = false;
    let mut strict = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("--out requires a path");
                    process::exit(2);
                }
                out_ron = Some(args[i].clone());
            }
            "--summary" => show_summary = true,
            "--strict" => strict = true,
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

    let tab = match load_tab(&input) {
        Ok(tab) => tab,
        Err(err) => {
            eprintln!("PARSE ERROR in {}: {}", input, err);
            process::exit(1);
        }
    };

    let report = check_tab(&tab);
    println!(
        "Checked {}: {} sections, {} form entries, {} bars | {} error(s), {} warning(s)",
        input,
        report.total_sections,
        report.form_len,
        report.total_bars,
        report.errors(),
        report.warnings()
    );

    for diag in &report.diagnostics {
        println!("  {}", diag);
    }

    if show_summary {
        println!("\n{}", format_songbook_summary(&tab));
    }

    let failed = !report.is_ok() || (strict && report.warnings() > 0);
    if failed {
        process::exit(1);
    }

    if let Some(out_path) = out_ron {
        if let Some(parent) = Path::new(&out_path).parent() {
            if !parent.as_os_str().is_empty() {
                if let Err(err) = fs::create_dir_all(parent) {
                    eprintln!("Failed to create dir {}: {}", parent.display(), err);
                    process::exit(1);
                }
            }
        }
        let s = convert_tab(&tab);
        if let Err(err) = fs::write(&out_path, s.as_bytes()) {
            eprintln!("Failed to write {}: {}", out_path, err);
            process::exit(1);
        }
        println!("Wrote {} ({} bytes)", out_path, s.len());
    }
}
