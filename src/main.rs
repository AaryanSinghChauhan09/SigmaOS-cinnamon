//! cinnamon — asset registry CLI.
//!
//! Commands: add <name> <path> | list | get <name> | count | stats
//! Store: --store PATH | $SIGMAOS_CINNAMON_STORE | $XDG_STATE_HOME/sigmaos/cinnamon.tsv

// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use sigmaos_cinnamon::AssetRegistry;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_CINNAMON_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/state")
        });
    base.join("sigmaos").join("cinnamon.tsv")
}

fn load(args: &[String]) -> Result<AssetRegistry, String> {
    let p = store_path(args);
    if p.exists() {
        AssetRegistry::load_from(&p).map_err(|e| format!("{}: {}", p.display(), e))
    } else {
        Ok(AssetRegistry::new())
    }
}

fn save(reg: &AssetRegistry, args: &[String]) -> Result<(), String> {
    let p = store_path(args);
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    reg.save_to(&p)
        .map_err(|e| format!("{}: {}", p.display(), e))
}

fn out(s: &str) {
    let mut so = std::io::stdout().lock();
    let _ = writeln!(so, "{s}");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut pos: Vec<String> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            it.next();
            continue;
        }
        if !a.starts_with('-') {
            pos.push(a.clone());
        }
    }
    if pos.is_empty() {
        eprintln!(
            "usage: cinnamon add <name> <path> | list | get <name> | count | stats [--store PATH]"
        );
        return ExitCode::from(2);
    }
    let cmd = pos[0].as_str();
    match cmd {
        "add" => {
            if pos.len() < 3 {
                eprintln!("usage: cinnamon add <name> <path>");
                return ExitCode::from(2);
            }
            let mut reg = match load(&args) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match reg.register(&pos[1], &pos[2]) {
                Ok(()) => {
                    if let Err(e) = save(&reg, &args) {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                    out(&format!("registered {} -> {}", pos[1], pos[2]));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "list" => match load(&args) {
            Ok(reg) => {
                for (n, p) in reg.items() {
                    out(&format!("{n}	{p}"));
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        "get" => {
            if pos.len() < 2 {
                eprintln!("usage: cinnamon get <name>");
                return ExitCode::from(2);
            }
            match load(&args).and_then(|r| {
                r.resolve(&pos[1])
                    .map(|s| s.to_string())
                    .map_err(|e| e.to_string())
            }) {
                Ok(p) => {
                    out(&p);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "count" => match load(&args) {
            Ok(reg) => {
                out(&reg.len().to_string());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        "stats" => match load(&args) {
            Ok(reg) => {
                out(&format!(
                    "assets={} store={}",
                    reg.len(),
                    store_path(&args).display()
                ));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    }
}
