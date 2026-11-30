#![forbid(unsafe_code)]
//! sigmaos-jails — Lightweight process & filesystem isolation for SigmaOS.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const CANDIDATES: &[&str] = &["systemd-nspawn", "chroot", "unshare"];

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn pick() -> Option<PathBuf> {
    CANDIDATES.iter().find_map(|c| which(c))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-jails <command> [args]");
    eprintln!("commands:");
    eprintln!("  list      list active jails/containers");
    eprintln!("  status    check isolation subsystem availability");
    eprintln!("  create    create a new jail (requires root)");
    eprintln!("  enter     enter an existing jail");
    eprintln!("  stop      stop a running jail");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    match args[0].as_str() {
        "list" => match pick() {
            Some(p) => {
                let cmd: Vec<&str> = if p.ends_with("systemd-nspawn") {
                    vec!["machinectl", "list"]
                } else if p.ends_with("chroot") {
                    vec!["ls", "/var/lib/jails"]
                } else {
                    vec!["systemctl", "list-units", "--type=scope"]
                };
                match Command::new(cmd[0]).args(&cmd[1..]).status() {
                    Ok(s) => exit(s.code().unwrap_or(1)),
                    Err(e) => {
                        eprintln!("sigmaos-jails: failed to list: {e}");
                        exit(1);
                    }
                }
            }
            None => {
                eprintln!(
                    "sigmaos-jails: no isolation tool found; install one of: {}",
                    CANDIDATES.join(", ")
                );
                exit(1);
            }
        },
        "status" => match pick() {
            Some(p) => println!("sigmaos-jails: ready — {}", p.display()),
            None => {
                eprintln!(
                    "sigmaos-jails: no isolation tool found; install one of: {}",
                    CANDIDATES.join(", ")
                );
                exit(1);
            }
        },
        "create" => {
            if args.len() < 3 {
                eprintln!("usage: sigmaos-jails create <name> <rootfs>");
                exit(2);
            }
            match pick() {
                Some(p) => {
                    let rest: Vec<String> = args.iter().skip(1).cloned().collect();
                    match Command::new(&p).args(&rest).status() {
                        Ok(s) => exit(s.code().unwrap_or(1)),
                        Err(e) => {
                            eprintln!("sigmaos-jails: failed to create: {e}");
                            exit(1);
                        }
                    }
                }
                None => {
                    eprintln!("sigmaos-jails: no isolation tool found");
                    exit(1);
                }
            }
        }
        "enter" => {
            if args.len() < 2 {
                eprintln!("usage: sigmaos-jails enter <name>");
                exit(2);
            }
            match pick() {
                Some(p) => {
                    let name = &args[1];
                    let cmd = if p.ends_with("systemd-nspawn") {
                        vec!["machinectl", "login", name]
                    } else {
                        vec!["chroot", name, "/bin/bash"]
                    };
                    match Command::new(cmd[0]).args(&cmd[1..]).status() {
                        Ok(s) => exit(s.code().unwrap_or(1)),
                        Err(e) => {
                            eprintln!("sigmaos-jails: failed to enter: {e}");
                            exit(1);
                        }
                    }
                }
                None => {
                    eprintln!("sigmaos-jails: no isolation tool found");
                    exit(1);
                }
            }
        }
        "stop" => {
            if args.len() < 2 {
                eprintln!("usage: sigmaos-jails stop <name>");
                exit(2);
            }
            match pick() {
                Some(p) => {
                    let name = &args[1];
                    let cmd = if p.ends_with("systemd-nspawn") {
                        vec!["machinectl", "terminate", name]
                    } else {
                        vec!["systemctl", "stop", name]
                    };
                    match Command::new(cmd[0]).args(&cmd[1..]).status() {
                        Ok(s) => exit(s.code().unwrap_or(1)),
                        Err(e) => {
                            eprintln!("sigmaos-jails: failed to stop: {e}");
                            exit(1);
                        }
                    }
                }
                None => {
                    eprintln!("sigmaos-jails: no isolation tool found");
                    exit(1);
                }
            }
        }
        other => {
            eprintln!("sigmaos-jails: unknown command: {other}");
            usage();
        }
    }
}
