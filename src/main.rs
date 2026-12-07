//! sigmaos-zfs-integration — SigmaOS ZFS dataset/scrub state CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_zfs_integration::ZfsState`.
//! State persists via `ZfsState::save` at `default_state_path()`.

use sigmaos_zfs_integration::{default_state_path, Dataset, ZfsState};
use std::env;
use std::path::PathBuf;
use std::process::exit;

fn state_file() -> PathBuf {
    default_state_path().unwrap_or_else(|| {
        let mut p = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("/tmp/.local/share"));
        p.push("sigmaos/zfs/state.json");
        p
    })
}

fn load() -> ZfsState {
    let path = state_file();
    if path.exists() {
        if let Ok(s) = ZfsState::load(&path) {
            return s;
        }
    }
    ZfsState::default()
}

fn save(s: &ZfsState) -> Result<(), String> {
    s.save(&state_file()).map_err(|e| e.to_string())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-zfs-integration <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <name> <kind> [mountpoint] [compression] [snapshots on|off] [retention N]");
    eprintln!("  remove <name>");
    eprintln!("  list");
    eprintln!("  snapshots                datasets with snapshots enabled");
    eprintln!("  pool <prefix>            datasets under a pool prefix (e.g. tank/)");
    eprintln!("  validate");
    eprintln!("  path                     state file path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut state = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    return Err("usage: sigmaos-zfs-integration add <name> <kind> [mountpoint] [compression] [snapshots on|off] [retention N]".into());
                }
                let mut ds = Dataset {
                    name: args[1].clone(),
                    kind: args[2].clone(),
                    mountpoint: args.get(3).cloned().unwrap_or_default(),
                    compression: args.get(4).cloned().unwrap_or_else(|| "lz4".into()),
                    snapshots_enabled: true,
                    snapshot_retention: 8,
                };
                if let Some(v) = args.get(5) {
                    ds.snapshots_enabled = match v.as_str() {
                        "on" => true,
                        "off" => false,
                        other => return Err(format!("invalid snapshots value '{other}'")),
                    };
                }
                if let Some(v) = args.get(6) {
                    ds.snapshot_retention =
                        v.parse().map_err(|_| "invalid retention".to_string())?;
                }
                state.add_dataset(ds).map_err(|e| e.to_string())?;
                save(&state)?;
                println!("added dataset '{}'", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-zfs-integration remove <name>".into());
                }
                state.remove_dataset(&args[1]).map_err(|e| e.to_string())?;
                save(&state)?;
                println!("removed dataset '{}'", args[1]);
            }
            "list" => {
                state.validate().map_err(|e| e.to_string())?;
                for d in state.datasets() {
                    println!(
                        "{} [{}] {} snap={} retain={}",
                        d.name, d.kind, d.mountpoint, d.snapshots_enabled, d.snapshot_retention
                    );
                }
            }
            "snapshots" => {
                for d in state.snapshot_targets() {
                    println!("{} (retention={})", d.name, d.snapshot_retention);
                }
            }
            "pool" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-zfs-integration pool <prefix>".into());
                }
                for d in state.by_pool(&args[1]) {
                    println!("{} [{}] {}", d.name, d.kind, d.mountpoint);
                }
            }
            "validate" => {
                state.validate().map_err(|e| e.to_string())?;
                println!("valid");
            }
            "path" => println!("{}", state_file().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-zfs-integration: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
