use crate::output::{esc, CliError, Result};
use crate::project::{self, Project};
use crate::{doctor, elf, flash, formats};
use nucode_boards::emit::{catalog_json, class_name, product_json, support_name};
use nucode_boards::{validate, FlashKind, PinIdent, Polarity, Product, Support, PRODUCTS};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const USAGE: &str = "\
cargo nucode <command> [options]

Discovery
  boards [--json]                list every NUCODE product with its support status
  info <board> [--json]          show one product in detail
  detect [--json]                list attached debug probes and mounted UF2 drives
  doctor [--json]                check the host environment

Projects
  new <name> --board <id>        create ./<name>  (--nucode-path <checkout> for a local SDK)
  init --board <id>              create a project in the current directory
  validate                       check nucode.toml, Cargo.toml and build.rs agree

Build
  check | build | clean          cargo for the project's target  (--release, extra args after --)
  size [--release] [--json]      flash and RAM usage of the built firmware
  convert --format bin|hex|uf2   write firmware in another format (-o <file>)

Hardware (never runs without --yes)
  flash --yes [--method m]       methods: swd, uf2, dfu, drag-drop-hex (default: the board's first)
  run --yes                      flash over SWD and stream RTT logs
  monitor                        attach to RTT logs without flashing
  debug                          start a GDB server
  Add --dry-run to flash to print the plan without touching hardware.

Common options: --project <dir>  --json  --release  --no-build  --chip <name>  --mount-dir <dir>";

const VALUE_FLAGS: &[&str] = &[
    "--board",
    "--chip",
    "--method",
    "--format",
    "-o",
    "--out",
    "--nucode-path",
    "--mount-dir",
    "--project",
];

struct Args {
    pos: Vec<String>,
    val: HashMap<String, String>,
    bools: Vec<String>,
    rest: Vec<String>,
}

impl Args {
    fn parse(a: &[String]) -> Result<Self> {
        let mut s = Args {
            pos: vec![],
            val: HashMap::new(),
            bools: vec![],
            rest: vec![],
        };
        let mut it = a.iter();
        while let Some(x) = it.next() {
            if x == "--" {
                s.rest.extend(it.by_ref().cloned());
            } else if VALUE_FLAGS.contains(&x.as_str()) {
                let v = it
                    .next()
                    .ok_or_else(|| CliError::new("usage", format!("{x} needs a value")))?;
                s.val.insert(x.clone(), v.clone());
            } else if x.starts_with("--") {
                s.bools.push(x.clone());
            } else {
                s.pos.push(x.clone());
            }
        }
        Ok(s)
    }
    fn flag(&self, f: &str) -> bool {
        self.bools.iter().any(|b| b == f)
    }
    fn value(&self, f: &str) -> Option<&str> {
        self.val.get(f).map(String::as_str)
    }
    fn project_dir(&self) -> PathBuf {
        PathBuf::from(self.value("--project").unwrap_or("."))
    }
}

pub fn run(args: &[String]) -> Result<()> {
    let Some(cmd) = args.first() else {
        println!("{USAGE}");
        return Ok(());
    };
    let a = Args::parse(&args[1..])?;
    let json = a.flag("--json");
    match cmd.as_str() {
        "boards" => boards(json),
        "info" => info(
            a.pos
                .first()
                .ok_or_else(|| CliError::new("usage", "usage: cargo nucode info <board>".into()))?,
            json,
        ),
        "new" => {
            let name = a.pos.first().ok_or_else(|| {
                CliError::new(
                    "usage",
                    "usage: cargo nucode new <name> --board <id>".into(),
                )
            })?;
            create(Path::new(name), name, &a)
        }
        "init" => {
            let dir = std::env::current_dir().map_err(|e| CliError::new("io", e.to_string()))?;
            let name = dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("firmware")
                .to_string();
            create(&dir, &name, &a)
        }
        "validate" => {
            let p = Project::load(&a.project_dir())?;
            println!("ok: {} for {} ({})", p.package, p.product.name, p.target());
            Ok(())
        }
        "check" | "build" | "clean" => cargo(cmd, &a),
        "size" => size(&a),
        "convert" => convert(&a).map(|_| ()),
        "flash" => flash_cmd(&a),
        "run" => probe_cmd("run", &a, true),
        "monitor" => probe_cmd("attach", &a, false),
        "debug" => probe_cmd("gdb", &a, false),
        "doctor" => doctor_cmd(json),
        "detect" => detect_cmd(json),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(
            CliError::new("unknown-command", format!("unknown command `{other}`"))
                .hint("run `cargo nucode help`"),
        ),
    }
}

fn find(id: &str) -> Result<&'static Product> {
    Product::find(id).ok_or_else(|| {
        let ids: Vec<_> = PRODUCTS
            .iter()
            .filter(|p| p.is_buildable())
            .map(|p| p.id)
            .collect();
        CliError::new("unknown-board", format!("unknown board `{id}`"))
            .hint(format!("buildable boards: {}", ids.join(", ")))
    })
}

fn boards(json: bool) -> Result<()> {
    if json {
        println!("{}", catalog_json());
        return Ok(());
    }
    println!(
        "{:<12} {:<18} {:<12} {:<16} NAME",
        "ID", "CLASS", "MCU", "SUPPORT"
    );
    for p in PRODUCTS {
        println!(
            "{:<12} {:<18} {:<12} {:<16} {}",
            p.id,
            class_name(p.class),
            p.mcu.map_or("-", |m| m.part),
            support_name(p.support),
            p.name
        );
    }
    Ok(())
}

fn polarity(p: Polarity) -> &'static str {
    match p {
        Polarity::ActiveHigh => "active-high",
        Polarity::ActiveLow => "active-low",
        Polarity::Unverified => "polarity unverified",
    }
}

fn info(id: &str, json: bool) -> Result<()> {
    let p = find(id)?;
    if json {
        println!("{}", product_json(p));
        return Ok(());
    }
    println!("{} ({}) [{}]", p.name, p.id, class_name(p.class));
    match p.support {
        Support::Supported(s) => println!("support: {s:?}"),
        Support::Blocked(r) => println!("support: blocked, {r}"),
        Support::NotApplicable(r) => println!("support: not an MCU target, {r}"),
    }
    if let Some(m) = p.mcu {
        println!(
            "MCU: {}  target: {}  HAL: {} {}  probe-rs chip: {}",
            m.part,
            m.arch.rust_target(),
            m.hal.krate,
            m.hal.version,
            m.probe_rs_chip.unwrap_or("none")
        );
        for r in p.memory() {
            println!(
                "memory {:<6} origin {:#010x} length {:#x}",
                r.name, r.origin, r.length
            );
        }
        if p.leds.is_empty() && p.buttons.is_empty() {
            println!("onboard: no LEDs or buttons");
        }
        for n in p.leds.iter().chain(p.buttons) {
            println!(
                "{:<8} {} ({})",
                n.name,
                PinIdent(m.family, n.pin),
                polarity(n.polarity)
            );
        }
        for per in p.peripherals {
            let sig: Vec<_> = per
                .signals
                .iter()
                .map(|(s, pin)| format!("{s}={}", PinIdent(m.family, *pin)))
                .collect();
            println!(
                "board.{:<6} {} {}",
                per.name,
                per.hal_instance,
                sig.join(" ")
            );
        }
    }
    for f in p.flash_methods {
        println!("flash {:<14} {}", flash::method_name(f.kind), f.note);
    }
    if !p.notes.is_empty() {
        println!("notes: {}", p.notes);
    }
    for s in p.sources {
        println!("source {s}");
    }
    validate(p).map_err(|e| {
        CliError::new(
            "invalid-definition",
            format!("board definition invalid: {e:?}"),
        )
    })
}

fn create(dir: &Path, name: &str, a: &Args) -> Result<()> {
    let board = a.value("--board").ok_or_else(|| {
        CliError::new("usage", "missing --board <id>".into()).hint("see `cargo nucode boards`")
    })?;
    let p = find(board)?;
    let env_path = std::env::var("NUCODE_PATH").ok();
    let path = a
        .value("--nucode-path")
        .or(env_path.as_deref())
        .map(PathBuf::from);
    if path.is_none() {
        eprintln!("note: nucode is not on crates.io yet; pass --nucode-path <nucode-rs checkout> (or set NUCODE_PATH) to build");
    }
    project::create(
        dir,
        name,
        p,
        &project::Options {
            nucode_path: path.as_deref(),
        },
    )?;
    println!(
        "created {} for {} ({})",
        dir.display(),
        p.name,
        p.mcu.map_or("", |m| m.arch.rust_target())
    );
    println!("next: cd {} && cargo nucode build --release", dir.display());
    Ok(())
}

fn cargo_program() -> String {
    std::env::var("NUCODE_CARGO").unwrap_or_else(|_| "cargo".into())
}

fn run_tool(c: &mut Command) -> Result<()> {
    match c.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(CliError::new(
            "tool-failed",
            format!("{:?} exited with {s}", c.get_program()),
        )),
        Err(e) => Err(CliError::new(
            "tool-missing",
            format!("cannot run {:?}: {e}", c.get_program()),
        )
        .hint("run `cargo nucode doctor`")),
    }
}

fn build(p: &Project, sub: &str, release: bool, extra: &[String]) -> Result<()> {
    let mut c = Command::new(cargo_program());
    c.current_dir(&p.dir).arg(sub);
    if sub != "clean" {
        c.args(["--target", p.target()]);
    }
    if release && sub != "clean" {
        c.arg("--release");
    }
    c.args(extra);
    run_tool(&mut c)
}

fn cargo(sub: &str, a: &Args) -> Result<()> {
    let p = Project::load(&a.project_dir())?;
    let release = a.flag("--release");
    build(&p, sub, release, &a.rest)?;
    if sub == "build" {
        report_size(&p, release, false)?;
    }
    Ok(())
}

fn built_elf(a: &Args, p: &Project) -> Result<PathBuf> {
    let release = a.flag("--release");
    if !a.flag("--no-build") {
        build(p, "build", release, &a.rest)?;
    }
    let elf = p.elf(release);
    if !elf.exists() {
        return Err(
            CliError::new("no-firmware", format!("{} does not exist", elf.display()))
                .hint("run `cargo nucode build` first"),
        );
    }
    Ok(elf)
}

fn report_size(p: &Project, release: bool, json: bool) -> Result<()> {
    let path = p.elf(release);
    let bytes = std::fs::read(&path)
        .map_err(|e| CliError::new("io", format!("cannot read {}: {e}", path.display())))?;
    let s = elf::sizes(&bytes)?;
    let cap = |name: &str| {
        p.product
            .memory()
            .iter()
            .find(|m| m.name == name)
            .map_or(0, |m| m.length as u64)
    };
    let storage = p.product.storage.map_or(0, |s| s.length as u64);
    let (flash_cap, ram_cap) = (cap("FLASH") - storage, cap("RAM"));
    if json {
        println!(
            "{{\"elf\":\"{}\",\"text\":{},\"data\":{},\"bss\":{},\"flash_used\":{},\"flash_total\":{flash_cap},\"ram_used\":{},\"ram_total\":{ram_cap}}}",
            esc(&path.display().to_string()), s.text, s.data, s.bss, s.flash(), s.ram()
        );
    } else {
        let pct = |u: u64, t: u64| {
            if t == 0 {
                0.0
            } else {
                u as f64 * 100.0 / t as f64
            }
        };
        println!("firmware: {}", path.display());
        println!(
            "flash: {} of {} bytes ({:.1}%)  [text {}, data {}]",
            s.flash(),
            flash_cap,
            pct(s.flash(), flash_cap),
            s.text,
            s.data
        );
        println!(
            "ram (static): {} of {} bytes ({:.1}%)  [data {}, bss {}]",
            s.ram(),
            ram_cap,
            pct(s.ram(), ram_cap),
            s.data,
            s.bss
        );
    }
    Ok(())
}

fn size(a: &Args) -> Result<()> {
    let p = Project::load(&a.project_dir())?;
    report_size(&p, a.flag("--release"), a.flag("--json"))
}

fn convert(a: &Args) -> Result<PathBuf> {
    let p = Project::load(&a.project_dir())?;
    let fmt = a
        .value("--format")
        .ok_or_else(|| CliError::new("usage", "missing --format bin|hex|uf2".into()))?;
    let elf_path = built_elf(a, &p)?;
    let segs =
        elf::segments(&std::fs::read(&elf_path).map_err(|e| CliError::new("io", e.to_string()))?)?;
    let bytes = match fmt {
        "bin" => formats::to_bin(&segs).1,
        "hex" => formats::to_hex(&segs).into_bytes(),
        "uf2" => {
            let family = p.product.flash_methods.iter().find_map(|m| match m.kind {
                FlashKind::Uf2 { family_id } => Some(family_id),
                _ => None,
            });
            let family = family.ok_or_else(|| {
                CliError::new(
                    "no-uf2",
                    format!("{} has no documented UF2 bootloader", p.product.name),
                )
            })?;
            formats::to_uf2(&segs, family)?
        }
        other => {
            return Err(CliError::new("usage", format!("unknown format `{other}`"))
                .hint("use bin, hex or uf2"))
        }
    };
    let out = match a.value("-o").or(a.value("--out")) {
        Some(o) => PathBuf::from(o),
        None => p
            .dir
            .join("target/nucode")
            .join(format!("{}.{fmt}", p.package)),
    };
    if let Some(d) = out.parent() {
        std::fs::create_dir_all(d).map_err(|e| CliError::new("io", e.to_string()))?;
    }
    std::fs::write(&out, bytes)
        .map_err(|e| CliError::new("io", format!("cannot write {}: {e}", out.display())))?;
    println!("wrote {}", out.display());
    Ok(out)
}

fn authorize(a: &Args, p: &Project, what: &str) -> Result<()> {
    if a.flag("--yes") || a.flag("--dry-run") {
        return Ok(());
    }
    Err(CliError::new(
        "not-authorized",
        format!("this would {what} on the connected {}", p.product.name),
    )
    .hint("re-run with --yes to authorize it, or --dry-run to see the plan"))
}

fn flash_cmd(a: &Args) -> Result<()> {
    let p = Project::load(&a.project_dir())?;
    authorize(a, &p, "write firmware")?;
    let elf = built_elf(a, &p)?;
    let scratch = p.dir.join("target/nucode");
    let roots = match a.value("--mount-dir") {
        Some(_) => vec![],
        None => flash::default_mount_roots(),
    };
    let mount = a.value("--mount-dir").map(PathBuf::from);
    let plan = flash::plan(&flash::Inputs {
        product: p.product,
        elf: &elf,
        package: &p.package,
        scratch: &scratch,
        method: a.value("--method"),
        chip: a.value("--chip"),
        mount: mount.as_deref(),
        mount_roots: &roots,
    })?;
    println!("method: {}", plan.method);
    for act in &plan.actions {
        println!("  {}", flash::describe(act));
    }
    if a.flag("--dry-run") {
        println!("dry run: nothing was written");
        return Ok(());
    }
    flash::execute(&plan)?;
    println!("flashed with {}", plan.method);
    Ok(())
}

fn probe_cmd(sub: &str, a: &Args, writes: bool) -> Result<()> {
    let p = Project::load(&a.project_dir())?;
    if writes {
        authorize(a, &p, "write firmware")?;
    }
    let elf = built_elf(a, &p)?;
    let chip = a
        .value("--chip")
        .or(p.product.mcu.and_then(|m| m.probe_rs_chip))
        .ok_or_else(|| {
            CliError::new("no-chip", "probe-rs 0.32 has no target for this MCU".into())
                .hint("pass --chip <name> only if you know a compatible target")
        })?;
    let mut c = Command::new(flash::probe_rs_program());
    c.arg(sub).args(["--chip", chip]).arg(&elf);
    if a.flag("--dry-run") {
        println!("run {:?}", c);
        return Ok(());
    }
    run_tool(&mut c)
}

fn doctor_cmd(json: bool) -> Result<()> {
    let checks = doctor::checks();
    if json {
        println!("{}", doctor::checks_json(&checks));
    } else {
        for c in &checks {
            let state = if c.ok {
                "ok"
            } else if c.required {
                "missing"
            } else {
                "optional"
            };
            println!("[{state}] {} {}", c.name, c.detail);
            if let Some(f) = &c.fix {
                println!("      fix: {f}");
            }
        }
    }
    let bad = checks.iter().filter(|c| !c.ok && c.required).count();
    if bad == 0 {
        Ok(())
    } else {
        Err(CliError::new(
            "environment",
            format!("{bad} required component(s) missing"),
        ))
    }
}

fn detect_cmd(json: bool) -> Result<()> {
    let d = doctor::detect(&flash::default_mount_roots());
    let known = |id: &str| {
        PRODUCTS
            .iter()
            .filter(|p| p.flash_methods.iter().any(|m| m.identifier == Some(id)))
            .map(|p| p.id)
            .collect::<Vec<_>>()
    };
    if json {
        let probes: Vec<_> = d.probes.iter().map(|p| format!("\"{}\"", esc(p))).collect();
        let drives: Vec<_> = d
            .uf2_drives
            .iter()
            .map(|(path, id)| {
                let boards: Vec<_> = known(id).iter().map(|b| format!("\"{b}\"")).collect();
                format!(
                    "{{\"path\":\"{}\",\"board_id\":\"{}\",\"boards\":[{}]}}",
                    esc(&path.display().to_string()),
                    esc(id),
                    boards.join(",")
                )
            })
            .collect();
        println!(
            "{{\"probes\":[{}],\"uf2_drives\":[{}]}}",
            probes.join(","),
            drives.join(",")
        );
        return Ok(());
    }
    println!(
        "debug probes: {}",
        if d.probes.is_empty() {
            "none found".to_string()
        } else {
            String::new()
        }
    );
    for p in &d.probes {
        println!("  {p}");
    }
    for (path, id) in &d.uf2_drives {
        let boards = known(id);
        println!(
            "UF2 drive {} (Board-ID {id}) -> {}",
            path.display(),
            if boards.is_empty() {
                "unknown board".into()
            } else {
                boards.join(", ")
            }
        );
    }
    Ok(())
}
