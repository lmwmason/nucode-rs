use nucode_boards::{validate, Board, BOARDS};
use std::path::Path;
use std::process::Command;

use crate::scaffold;

const USAGE: &str = "\
cargo nucode <command>

  boards                          list supported boards
  info <board>                    show board details
  new <name> --board <board>      create a project in ./<name>
  init --board <board>            create a project in the current directory
  check | build | clean           run cargo for the project's board target
  flash --yes                     flash with probe-rs (requires explicit --yes)
  run --yes                       flash and attach to RTT logs (requires --yes)
  monitor                         attach to RTT logs without flashing
  debug                           start a probe-rs GDB server
  doctor                          check the host environment

Options: --release (build, flash, run)";

pub fn run(args: &[String]) -> Result<(), String> {
    let Some(cmd) = args.first() else {
        println!("{USAGE}");
        return Ok(());
    };
    let rest = &args[1..];
    match cmd.as_str() {
        "boards" => boards(),
        "info" => info(rest.first().ok_or("usage: cargo nucode info <board>")?),
        "new" => {
            let name = rest
                .first()
                .ok_or("usage: cargo nucode new <name> --board <board>")?;
            let board = find_board(flag_value(rest, "--board")?)?;
            scaffold::create(Path::new(name), name, board)
        }
        "init" => {
            let board = find_board(flag_value(rest, "--board")?)?;
            let dir = std::env::current_dir().map_err(|e| e.to_string())?;
            let name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("firmware")
                .to_string();
            scaffold::create(&dir, &name, board)
        }
        "check" | "build" | "clean" => cargo(cmd, rest),
        "flash" => probe_rs("download", rest, true),
        "run" => probe_rs("run", rest, true),
        "monitor" => probe_rs("attach", rest, false),
        "debug" => probe_rs("gdb", rest, false),
        "doctor" => doctor(),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(format!("unknown command `{other}`\n\n{USAGE}")),
    }
}

fn flag_value<'a>(args: &'a [String], flag: &str) -> Result<&'a str, String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
        .ok_or_else(|| format!("missing {flag} <value>"))
}

fn find_board(id: &str) -> Result<&'static Board, String> {
    Board::find(id).ok_or_else(|| {
        let ids: Vec<_> = BOARDS.iter().map(|b| b.id).collect();
        format!("unknown board `{id}`; available: {}", ids.join(", "))
    })
}

fn boards() -> Result<(), String> {
    println!("{:<10} {:<10} {:<28} NAME", "ID", "MCU", "TARGET");
    for b in BOARDS {
        println!(
            "{:<10} {:<10} {:<28} {}",
            b.id,
            b.mcu,
            b.arch.rust_target(),
            b.name
        );
    }
    Ok(())
}

fn info(id: &str) -> Result<(), String> {
    let b = find_board(id)?;
    println!("{} ({})", b.name, b.id);
    println!(
        "MCU: {}  target: {}  probe-rs chip: {}",
        b.mcu,
        b.arch.rust_target(),
        b.probe_rs_chip
    );
    println!(
        "status: {:?} (nothing is hardware-verified unless stated in docs/compatibility-matrix.md)",
        b.status
    );
    for m in b.memory {
        println!(
            "memory {:<6} origin {:#010x} length {:#x}",
            m.name, m.origin, m.length
        );
    }
    for n in b.leds.iter().chain(b.buttons) {
        let kind = if n.active_low {
            "active-low"
        } else {
            "active-high"
        };
        println!("{:<8} P{}.{:02} {kind}", n.name, n.pin.port, n.pin.pin);
    }
    for per in b.peripherals {
        let sig: Vec<_> = per
            .signals
            .iter()
            .map(|(s, p)| format!("{s}=P{}.{:02}", p.port, p.pin))
            .collect();
        println!("{:<8} {}", per.peripheral, sig.join(" "));
    }
    for f in b.flash_methods {
        println!("flash {:<14} {}", f.name, f.note);
    }
    for s in b.sources {
        println!("source {s}");
    }
    validate(b).map_err(|e| format!("board definition invalid: {e:?}"))
}

fn project_board() -> Result<&'static Board, String> {
    let text = std::fs::read_to_string("nucode.toml").map_err(|_| {
        "no nucode.toml here; run inside a project made by `cargo nucode new`".to_string()
    })?;
    let id = text
        .lines()
        .find_map(|l| l.strip_prefix("board = "))
        .map(|v| v.trim().trim_matches('"'))
        .ok_or("nucode.toml has no `board = \"...\"` line")?;
    find_board(id)
}

fn cargo(sub: &str, rest: &[String]) -> Result<(), String> {
    let b = project_board()?;
    let mut c = Command::new("cargo");
    c.arg(sub);
    if sub != "clean" {
        c.args(["--target", b.arch.rust_target()]);
    }
    c.args(rest);
    status(&mut c)?;
    if sub == "build" {
        let profile = if rest.iter().any(|a| a == "--release") {
            "release"
        } else {
            "debug"
        };
        let name = package_name()?;
        let elf = format!("target/{}/{profile}/{name}", b.arch.rust_target());
        let _ = status(Command::new("size").arg(&elf));
    }
    Ok(())
}

fn package_name() -> Result<String, String> {
    let t = std::fs::read_to_string("Cargo.toml").map_err(|e| e.to_string())?;
    t.lines()
        .find_map(|l| l.strip_prefix("name = "))
        .map(|v| v.trim().trim_matches('"').to_string())
        .ok_or_else(|| "no package name in Cargo.toml".into())
}

fn probe_rs(sub: &str, rest: &[String], writes_flash: bool) -> Result<(), String> {
    let b = project_board()?;
    if writes_flash && !rest.iter().any(|a| a == "--yes") {
        return Err(format!(
            "this writes to the connected {} board; re-run with --yes to authorize",
            b.name
        ));
    }
    let release = rest.iter().any(|a| a == "--release");
    let profile = if release { "release" } else { "debug" };
    let elf = format!(
        "target/{}/{profile}/{}",
        b.arch.rust_target(),
        package_name()?
    );
    let mut c = Command::new("probe-rs");
    c.arg(sub).args(["--chip", b.probe_rs_chip]);
    if sub == "download" {
        c.arg("--verify");
    }
    c.arg(&elf);
    status(&mut c).map_err(|e| {
        format!("{e}\nhint: install probe-rs (https://probe.rs) and run `cargo nucode doctor`")
    })
}

fn status(c: &mut Command) -> Result<(), String> {
    match c.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("{c:?} exited with {s}")),
        Err(e) => Err(format!("could not run {:?}: {e}", c.get_program())),
    }
}

fn doctor() -> Result<(), String> {
    let installed = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let mut missing = 0;
    for target in ["thumbv7em-none-eabihf", "thumbv8m.main-none-eabihf"] {
        let ok = installed.lines().any(|l| l == target);
        println!(
            "[{}] rust target {target}",
            if ok { "ok" } else { "missing" }
        );
        if !ok {
            println!("      fix: rustup target add {target}");
            missing += 1;
        }
    }
    let probe = Command::new("probe-rs").arg("--version").output();
    match probe {
        Ok(o) if o.status.success() => {
            println!("[ok] {}", String::from_utf8_lossy(&o.stdout).trim())
        }
        _ => {
            println!("[missing] probe-rs\n      fix: cargo install probe-rs-tools --locked  (or https://probe.rs)");
            missing += 1;
        }
    }
    if cfg!(target_os = "linux") {
        let rules = ["/etc/udev/rules.d", "/usr/lib/udev/rules.d"]
            .iter()
            .any(|d| {
                std::fs::read_dir(d)
                    .map(|mut r| {
                        r.any(|e| {
                            e.map(|e| e.file_name().to_string_lossy().contains("probe-rs"))
                                .unwrap_or(false)
                        })
                    })
                    .unwrap_or(false)
            });
        println!(
            "[{}] probe-rs udev rules (needed for non-root probe access)",
            if rules { "ok" } else { "missing" }
        );
        if !rules {
            println!(
                "      fix: https://probe.rs/docs/getting-started/probe-setup/#linux%3A-udev-rules"
            );
            missing += 1;
        }
    }
    if missing == 0 {
        Ok(())
    } else {
        Err(format!("{missing} problem(s) found"))
    }
}
