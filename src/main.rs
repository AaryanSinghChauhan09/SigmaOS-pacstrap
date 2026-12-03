// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Pacstrap CLI

use pacstrap::{Package, Pacstrap};
use std::process::exit;

fn usage() -> ! {
    eprintln!("usage: sigmaos-pacstrap <command> [args]");
    eprintln!("commands:");
    eprintln!("  create <target>");
    eprintln!("  add <package>");
    eprintln!("  list");
    eprintln!("  install   install configured packages into the target system");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "create" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-pacstrap create <target>".into());
                }
                let p = Pacstrap::new(&args[1]).map_err(|e| e.to_string())?;
                let path = Pacstrap::state_path();
                p.save_to(&path)?;
                println!("created pacstrap for {}", args[1]);
            }
            "add" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-pacstrap add <package>".into());
                }
                let path = Pacstrap::state_path();
                let mut p = if path.exists() {
                    Pacstrap::load_from(&path).map_err(|e| e.to_string())?
                } else {
                    Pacstrap::new("/mnt").map_err(|e| e.to_string())?
                };
                p.add_package(Package {
                    name: args[1].clone(),
                    version: None,
                })
                .map_err(|e| e.to_string())?;
                p.save_to(&path)?;
                println!("added package: {}", args[1]);
            }
            "list" => {
                let path = Pacstrap::state_path();
                if path.exists() {
                    let p = Pacstrap::load_from(&path).map_err(|e| e.to_string())?;
                    for pkg in p.list_packages() {
                        println!("{}", pkg.name);
                    }
                } else {
                    println!("no packages configured");
                }
            }
            "install" => {
                let n = Pacstrap::install_packages("").map_err(|e| e.to_string())?;
                println!("installed {} package(s)", n);
            }
            "path" => {
                println!("{}", Pacstrap::state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-pacstrap: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
