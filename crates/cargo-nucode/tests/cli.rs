use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn exe() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cargo-nucode"));
    c.env_remove("NUCODE_PATH")
        .env_remove("NUCODE_CARGO")
        .env_remove("NUCODE_PROBE_RS")
        .env_remove("NUCODE_DFU_UTIL");
    c
}

fn run(args: &[&str]) -> Output {
    exe().args(args).output().unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

struct Tmp(PathBuf);

impl Tmp {
    fn new(tag: &str) -> Self {
        let d = std::env::temp_dir().join(format!("nucode-cli-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Tmp(d)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tiny_elf(addr: u32, payload: &[u8]) -> Vec<u8> {
    let (eh, ph) = (52usize, 32usize);
    let off = eh + ph;
    let sh = off + payload.len();
    let mut b = vec![0u8; sh + 40];
    b[..4].copy_from_slice(b"\x7fELF");
    b[4] = 1;
    b[5] = 1;
    b[28..32].copy_from_slice(&(eh as u32).to_le_bytes());
    b[32..36].copy_from_slice(&(sh as u32).to_le_bytes());
    b[42..44].copy_from_slice(&(ph as u16).to_le_bytes());
    b[44..46].copy_from_slice(&1u16.to_le_bytes());
    b[46..48].copy_from_slice(&40u16.to_le_bytes());
    b[48..50].copy_from_slice(&1u16.to_le_bytes());
    b[eh..eh + 4].copy_from_slice(&1u32.to_le_bytes());
    b[eh + 4..eh + 8].copy_from_slice(&(off as u32).to_le_bytes());
    b[eh + 12..eh + 16].copy_from_slice(&addr.to_le_bytes());
    b[eh + 16..eh + 20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    b[off..off + payload.len()].copy_from_slice(payload);
    b[sh + 4..sh + 8].copy_from_slice(&1u32.to_le_bytes());
    b[sh + 8..sh + 12].copy_from_slice(&6u32.to_le_bytes());
    b[sh + 20..sh + 24].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    b
}

/// Creates a project for `board` and drops a fake built ELF where cargo would put it.
fn project_with_elf(tmp: &Tmp, board: &str, addr: u32) -> PathBuf {
    let dir = tmp.0.join("fw");
    let o = exe()
        .current_dir(&tmp.0)
        .args(["new", "fw", "--board", board, "--nucode-path", "/sdk"])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", err(&o));
    let target = nucode_boards::Product::find(board)
        .unwrap()
        .mcu
        .unwrap()
        .arch
        .rust_target();
    let elf = dir.join("target").join(target).join("release/fw");
    fs::create_dir_all(elf.parent().unwrap()).unwrap();
    fs::write(&elf, tiny_elf(addr, &[1, 2, 3, 4])).unwrap();
    dir
}

fn in_dir(dir: &Path, args: &[&str]) -> Output {
    exe().current_dir(dir).args(args).output().unwrap()
}

#[test]
fn boards_lists_every_product_and_its_support() {
    let o = run(&["boards"]);
    let t = out(&o);
    assert!(o.status.success());
    for id in [
        "nu32", "nu40", "nu40dk", "nu54", "nu54v", "nu54vdk", "nu54np", "nu80dk", "nu53", "nu95",
        "nu87", "nu80", "ncm8p", "nuimu",
    ] {
        assert!(
            t.lines().any(|l| l.split_whitespace().next() == Some(id)),
            "{id} missing:\n{t}"
        );
    }
    assert!(t.contains("rf-transceiver") && t.contains("linux-som") && t.contains("blocked"));
}

#[test]
fn boards_json_is_one_array_of_objects() {
    let t = out(&run(&["boards", "--json"]));
    assert!(t.trim().starts_with("[{") && t.trim().ends_with("}]"));
    assert_eq!(t.matches("\"id\":").count(), nucode_boards::PRODUCTS.len());
}

#[test]
fn info_shows_pins_and_flash_methods() {
    let t = out(&run(&["info", "nu40dk"]));
    assert!(
        t.contains("led0") && t.contains("P0_13") && t.contains("board.uart") && t.contains("uf2")
    );
    let bare = out(&run(&["info", "nu40"]));
    assert!(bare.contains("no LEDs or buttons"));
}

#[test]
fn info_reports_why_a_product_is_not_a_target() {
    assert!(out(&run(&["info", "nu80"])).contains("not an MCU target"));
    assert!(out(&run(&["info", "nu57"])).contains("blocked"));
}

#[test]
fn unknown_board_gives_an_actionable_error_in_text_and_json() {
    let o = run(&["info", "nu99"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("error[unknown-board]") && err(&o).contains("buildable boards: nu32"));
    let j = out(&run(&["info", "nu99", "--json"]));
    assert!(
        j.starts_with("{\"error\":{\"code\":\"unknown-board\"")
            && j.contains("\"hint\":\"buildable boards")
    );
}

#[test]
fn new_creates_a_valid_project_for_every_buildable_board() {
    for p in nucode_boards::PRODUCTS.iter().filter(|p| p.is_buildable()) {
        let tmp = Tmp::new(p.id);
        let o = exe()
            .current_dir(&tmp.0)
            .args(["new", "app", "--board", p.id, "--nucode-path", "/sdk"])
            .output()
            .unwrap();
        assert!(o.status.success(), "{}: {}", p.id, err(&o));
        let dir = tmp.0.join("app");
        for f in [
            "Cargo.toml",
            "build.rs",
            "nucode.toml",
            "src/main.rs",
            ".cargo/config.toml",
        ] {
            assert!(dir.join(f).exists(), "{} missing {f}", p.id);
        }
        let v = in_dir(&dir, &["validate"]);
        assert!(v.status.success(), "{}: {}", p.id, err(&v));
    }
}

#[test]
fn new_refuses_products_that_are_not_mcu_targets() {
    let tmp = Tmp::new("refuse");
    for id in ["nu80", "ncm8p", "nu57", "nuimu"] {
        let o = exe()
            .current_dir(&tmp.0)
            .args(["new", "x", "--board", id])
            .output()
            .unwrap();
        assert!(!o.status.success());
        assert!(
            err(&o).contains("error[not-buildable]"),
            "{id}: {}",
            err(&o)
        );
        assert!(!tmp.0.join("x").exists());
    }
}

#[test]
fn new_refuses_to_overwrite_an_existing_project() {
    let tmp = Tmp::new("exists");
    let args = ["new", "p", "--board", "nu32", "--nucode-path", "/sdk"];
    assert!(exe()
        .current_dir(&tmp.0)
        .args(args)
        .output()
        .unwrap()
        .status
        .success());
    let again = exe().current_dir(&tmp.0).args(args).output().unwrap();
    assert!(err(&again).contains("error[exists]"));
}

#[test]
fn validate_detects_a_board_that_disagrees_with_cargo_toml() {
    let tmp = Tmp::new("mismatch");
    let dir = project_with_elf(&tmp, "nu40dk", 0x1000);
    fs::write(dir.join("nucode.toml"), "board = \"nu32\"\n").unwrap();
    let o = in_dir(&dir, &["validate"]);
    assert!(err(&o).contains("error[board-mismatch]"));
    fs::write(dir.join("nucode.toml"), "board = \"nu99\"\n").unwrap();
    assert!(err(&in_dir(&dir, &["validate"])).contains("error[unknown-board]"));
    fs::remove_file(dir.join("build.rs")).unwrap();
    fs::write(dir.join("nucode.toml"), "board = \"nu40dk\"\n").unwrap();
    assert!(err(&in_dir(&dir, &["validate"])).contains("error[no-build-rs]"));
}

#[test]
fn commands_outside_a_project_explain_what_to_do() {
    let tmp = Tmp::new("noproj");
    let o = in_dir(&tmp.0, &["build"]);
    assert!(err(&o).contains("error[no-project]") && err(&o).contains("cargo nucode new"));
}

#[test]
fn flash_never_writes_without_yes() {
    let tmp = Tmp::new("noyes");
    let dir = project_with_elf(&tmp, "nu40dk", 0x1000);
    let mount = tmp.0.join("drive");
    fs::create_dir_all(&mount).unwrap();
    let o = in_dir(
        &dir,
        &[
            "flash",
            "--no-build",
            "--release",
            "--method",
            "uf2",
            "--mount-dir",
            mount.to_str().unwrap(),
        ],
    );
    assert!(!o.status.success());
    assert!(err(&o).contains("error[not-authorized]") && err(&o).contains("--yes"));
    assert!(!mount.join("FIRMWARE.UF2").exists());
}

#[test]
fn dry_run_prints_the_plan_and_writes_nothing() {
    let tmp = Tmp::new("dry");
    let dir = project_with_elf(&tmp, "nu40dk", 0x1000);
    let mount = tmp.0.join("drive");
    fs::create_dir_all(&mount).unwrap();
    let o = in_dir(
        &dir,
        &[
            "flash",
            "--dry-run",
            "--no-build",
            "--release",
            "--method",
            "uf2",
            "--mount-dir",
            mount.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", err(&o));
    assert!(
        out(&o).contains("method: uf2")
            && out(&o).contains("FIRMWARE.UF2")
            && out(&o).contains("nothing was written")
    );
    assert!(!mount.join("FIRMWARE.UF2").exists());
}

#[test]
fn uf2_flash_copies_a_valid_uf2_to_the_drive() {
    let tmp = Tmp::new("uf2");
    let dir = project_with_elf(&tmp, "nu40dk", 0x1000);
    let mount = tmp.0.join("drive");
    fs::create_dir_all(&mount).unwrap();
    let o = in_dir(
        &dir,
        &[
            "flash",
            "--yes",
            "--no-build",
            "--release",
            "--method",
            "uf2",
            "--mount-dir",
            mount.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", err(&o));
    let uf2 = fs::read(mount.join("FIRMWARE.UF2")).unwrap();
    assert_eq!(uf2.len(), 512);
    assert_eq!(&uf2[..4], &0x0A32_4655u32.to_le_bytes());
    assert_eq!(&uf2[12..16], &0x1000u32.to_le_bytes());
    assert_eq!(&uf2[28..32], &0xADA5_2840u32.to_le_bytes());
    assert_eq!(&uf2[32..36], &[1, 2, 3, 4]);
}

#[test]
fn drag_drop_flash_writes_hex_for_the_nu54v_dk() {
    let tmp = Tmp::new("dd");
    let dir = project_with_elf(&tmp, "nu54vdk", 0);
    let mount = tmp.0.join("N54V2PRE");
    fs::create_dir_all(&mount).unwrap();
    let o = in_dir(
        &dir,
        &[
            "flash",
            "--yes",
            "--no-build",
            "--release",
            "--mount-dir",
            mount.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", err(&o));
    let hex = fs::read_to_string(mount.join("fw.hex")).unwrap();
    assert!(
        hex.starts_with(":020000040000FA")
            && hex.contains(":0400000001020304F2")
            && hex.ends_with(":00000001FF\n")
    );
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn fake_tool(dir: &Path, name: &str, exit: i32) -> (PathBuf, PathBuf) {
        let log = dir.join(format!("{name}.log"));
        let script = dir.join(name);
        fs::write(
            &script,
            format!(
                "#!/bin/sh\necho \"$@\" >> '{}'\nexit {exit}\n",
                log.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        (script, log)
    }

    #[test]
    fn swd_flash_invokes_probe_rs_with_the_chip_and_elf() {
        let tmp = Tmp::new("swd");
        let dir = project_with_elf(&tmp, "nu40dk", 0x1000);
        let (probe, log) = fake_tool(&tmp.0, "probe-rs", 0);
        let o = exe()
            .current_dir(&dir)
            .env("NUCODE_PROBE_RS", &probe)
            .args([
                "flash",
                "--yes",
                "--no-build",
                "--release",
                "--method",
                "swd",
            ])
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", err(&o));
        let l = fs::read_to_string(log).unwrap();
        assert!(
            l.starts_with("download --chip nRF52840_xxAA --verify ")
                && l.trim_end().ends_with("release/fw"),
            "{l}"
        );
    }

    #[test]
    fn a_failing_tool_is_reported_not_ignored() {
        let tmp = Tmp::new("swdfail");
        let dir = project_with_elf(&tmp, "nu32", 0);
        let (probe, _) = fake_tool(&tmp.0, "probe-rs", 3);
        let o = exe()
            .current_dir(&dir)
            .env("NUCODE_PROBE_RS", &probe)
            .args(["flash", "--yes", "--no-build", "--release"])
            .output()
            .unwrap();
        assert!(!o.status.success());
        assert!(err(&o).contains("error[tool-failed]"));
    }

    #[test]
    fn dfu_flash_converts_to_bin_and_calls_dfu_util_with_the_flash_base() {
        let tmp = Tmp::new("dfu");
        let dir = project_with_elf(&tmp, "nu80dk", 0x0800_0000);
        let (dfu, log) = fake_tool(&tmp.0, "dfu-util", 0);
        let o = exe()
            .current_dir(&dir)
            .env("NUCODE_DFU_UTIL", &dfu)
            .args(["flash", "--yes", "--no-build", "--release"])
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", err(&o));
        assert!(fs::read_to_string(log)
            .unwrap()
            .contains("-a 0 -s 0x08000000:leave -D"));
        assert_eq!(
            fs::read(dir.join("target/nucode/fw.bin")).unwrap(),
            vec![1, 2, 3, 4]
        );
    }

    #[test]
    fn build_runs_cargo_for_the_boards_target_and_profile() {
        let tmp = Tmp::new("build");
        let dir = project_with_elf(&tmp, "nu54vdk", 0);
        let (cargo, log) = fake_tool(&tmp.0, "cargo", 0);
        let o = exe()
            .current_dir(&dir)
            .env("NUCODE_CARGO", &cargo)
            .args(["build", "--release", "--", "--locked"])
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", err(&o));
        assert_eq!(
            fs::read_to_string(log).unwrap().trim(),
            "build --target thumbv8m.main-none-eabihf --release --locked"
        );
        assert!(out(&o).contains("flash: 4 of"));
    }

    #[test]
    fn unlisted_probe_target_blocks_swd_until_a_chip_is_given() {
        let tmp = Tmp::new("nochip");
        let dir = project_with_elf(&tmp, "nu54", 0);
        let (probe, log) = fake_tool(&tmp.0, "probe-rs", 0);
        let run = |extra: &[&str]| {
            let mut a = vec!["flash", "--yes", "--no-build", "--release"];
            a.extend_from_slice(extra);
            exe()
                .current_dir(&dir)
                .env("NUCODE_PROBE_RS", &probe)
                .args(a)
                .output()
                .unwrap()
        };
        assert!(err(&run(&[])).contains("error[no-chip]"));
        assert!(!log.exists());
        assert!(run(&["--chip", "nRF54L15"]).status.success());
    }
}

#[test]
fn size_reports_flash_and_ram_against_the_board_capacity() {
    let tmp = Tmp::new("size");
    let dir = project_with_elf(&tmp, "nu40dk", 0x1000);
    let t = out(&in_dir(&dir, &["size", "--release"]));
    assert!(
        t.contains("flash: 4 of 897024 bytes") && t.contains("ram (static): 0 of 262144 bytes"),
        "{t}"
    );
    let j = out(&in_dir(&dir, &["size", "--release", "--json"]));
    assert!(
        j.contains("\"flash_total\":897024") && j.contains("\"text\":4"),
        "{j}"
    );
}

#[test]
fn convert_writes_bin_hex_and_uf2() {
    let tmp = Tmp::new("convert");
    let dir = project_with_elf(&tmp, "nu40dk", 0x1000);
    for (fmt, check) in [("bin", 4usize), ("hex", 0), ("uf2", 512)] {
        let o = in_dir(
            &dir,
            &["convert", "--format", fmt, "--no-build", "--release"],
        );
        assert!(o.status.success(), "{fmt}: {}", err(&o));
        let len = fs::read(dir.join(format!("target/nucode/fw.{fmt}")))
            .unwrap()
            .len();
        assert!(check == 0 || len == check, "{fmt}: {len}");
    }
    let tmp2 = Tmp::new("convert2");
    let no_uf2 = project_with_elf(&tmp2, "nu32", 0);
    assert!(err(&in_dir(
        &no_uf2,
        &["convert", "--format", "uf2", "--no-build", "--release"]
    ))
    .contains("error[no-uf2]"));
}

#[test]
fn run_and_flash_need_a_built_firmware_when_no_build_is_requested() {
    let tmp = Tmp::new("nofw");
    let dir = project_with_elf(&tmp, "nu32", 0);
    fs::remove_dir_all(dir.join("target")).unwrap();
    let o = in_dir(&dir, &["flash", "--yes", "--no-build", "--release"]);
    assert!(err(&o).contains("error[no-firmware]"));
}

#[test]
fn doctor_json_lists_required_and_optional_checks() {
    let o = run(&["doctor", "--json"]);
    let j = out(&o);
    assert!(
        j.starts_with("{\"checks\":[")
            && j.contains("\"name\":\"probe-rs\"")
            && j.contains("\"required\":false"),
        "{j}"
    );
}

#[test]
fn unknown_command_and_usage_errors_are_structured() {
    assert!(err(&run(&["frobnicate"])).contains("error[unknown-command]"));
    assert!(err(&run(&["new", "x"])).contains("error[usage]"));
    assert!(out(&run(&[])).contains("cargo nucode <command>"));
}
