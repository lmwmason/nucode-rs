//! Flashing workflows. Every method is first turned into a [`Plan`] (pure, testable, printable
//! with `--dry-run`); only [`execute`] touches hardware, and only after the caller has checked `--yes`.

use crate::elf;
use crate::formats;
use crate::output::{CliError, Result};
use nucode_boards::{FlashKind, FlashMethod, Product};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Run { program: String, args: Vec<String> },
    Write { path: PathBuf, bytes: Vec<u8> },
}

#[derive(Debug)]
pub struct Plan {
    pub method: &'static str,
    pub actions: Vec<Action>,
}

pub struct Inputs<'a> {
    pub product: &'a Product,
    pub elf: &'a Path,
    pub package: &'a str,
    pub scratch: &'a Path,
    pub method: Option<&'a str>,
    pub chip: Option<&'a str>,
    /// Explicit mass-storage mount point; skips drive discovery.
    pub mount: Option<&'a Path>,
    pub mount_roots: &'a [PathBuf],
}

pub fn method_name(k: FlashKind) -> &'static str {
    match k {
        FlashKind::Swd => "swd",
        FlashKind::Uf2 { .. } => "uf2",
        FlashKind::Dfu => "dfu",
        FlashKind::DragDropHex => "drag-drop-hex",
    }
}

pub fn probe_rs_program() -> String {
    std::env::var("NUCODE_PROBE_RS").unwrap_or_else(|_| "probe-rs".into())
}

pub fn dfu_util_program() -> String {
    std::env::var("NUCODE_DFU_UTIL").unwrap_or_else(|_| "dfu-util".into())
}

/// Default drive-search roots for the host OS.
pub fn default_mount_roots() -> Vec<PathBuf> {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    let mut v = vec![
        PathBuf::from(format!("/run/media/{user}")),
        PathBuf::from(format!("/media/{user}")),
        PathBuf::from("/media"),
        PathBuf::from("/Volumes"),
        PathBuf::from("/mnt"),
    ];
    if cfg!(windows) {
        v.extend(('D'..='Z').map(|c| PathBuf::from(format!("{c}:\\"))));
    }
    v
}

/// Finds a mounted UF2 drive whose `INFO_UF2.TXT` mentions `board_id` (any UF2 drive when `None`).
pub fn find_uf2_drive(roots: &[PathBuf], board_id: Option<&str>) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    for r in roots {
        candidates.push(r.clone());
        if let Ok(rd) = fs::read_dir(r) {
            candidates.extend(rd.flatten().map(|e| e.path()));
        }
    }
    candidates.into_iter().find(|d| {
        fs::read_to_string(d.join("INFO_UF2.TXT"))
            .map(|t| {
                board_id.is_none_or(|id| {
                    t.lines()
                        .any(|l| l.starts_with("Board-ID") && l.contains(id))
                })
            })
            .unwrap_or(false)
    })
}

/// Finds a mounted drive whose directory name equals `label`.
pub fn find_labeled_drive(roots: &[PathBuf], label: &str) -> Option<PathBuf> {
    roots
        .iter()
        .flat_map(|r| {
            fs::read_dir(r)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
        })
        .find(|p| p.file_name().is_some_and(|n| n == label))
}

fn pick<'a>(p: &'a Product, wanted: Option<&str>) -> Result<&'a FlashMethod> {
    match wanted {
        None | Some("auto") => p.flash_methods.first().ok_or_else(|| {
            CliError::new(
                "no-flash-method",
                format!("{} has no documented flashing method", p.name),
            )
        }),
        Some(w) => p
            .flash_methods
            .iter()
            .find(|m| method_name(m.kind) == w)
            .ok_or_else(|| {
                let have: Vec<_> = p
                    .flash_methods
                    .iter()
                    .map(|m| method_name(m.kind))
                    .collect();
                CliError::new(
                    "bad-method",
                    format!("{} does not document `{w}` flashing", p.name),
                )
                .hint(format!("available: {}", have.join(", ")))
            }),
    }
}

fn chip<'a>(i: &'a Inputs) -> Result<&'a str> {
    i.chip.or(i.product.mcu.and_then(|m| m.probe_rs_chip)).ok_or_else(|| {
        CliError::new("no-chip", format!("probe-rs 0.32 has no target for {}", i.product.mcu.map(|m| m.part).unwrap_or("this MCU")))
            .hint("pass --chip <probe-rs chip> only if you know a compatible target; this is unverified")
    })
}

pub fn plan(i: &Inputs) -> Result<Plan> {
    let m = pick(i.product, i.method)?;
    let bytes = || {
        fs::read(i.elf)
            .map_err(|e| CliError::new("io", format!("cannot read {}: {e}", i.elf.display())))
    };
    let name = method_name(m.kind);
    let actions = match m.kind {
        FlashKind::Swd => vec![Action::Run {
            program: probe_rs_program(),
            args: vec![
                "download".into(),
                "--chip".into(),
                chip(i)?.into(),
                "--verify".into(),
                i.elf.display().to_string(),
            ],
        }],
        FlashKind::Uf2 { family_id } => {
            let drive = match i.mount {
                Some(d) => d.to_path_buf(),
                None => find_uf2_drive(i.mount_roots, m.identifier).ok_or_else(|| {
                    CliError::new(
                        "no-drive",
                        format!(
                            "no UF2 drive{} is mounted",
                            m.identifier
                                .map(|b| format!(" with Board-ID {b}"))
                                .unwrap_or_default()
                        ),
                    )
                    .hint(m.note)
                })?,
            };
            let uf2 = formats::to_uf2(&elf::segments(&bytes()?)?, family_id)?;
            vec![Action::Write {
                path: drive.join("FIRMWARE.UF2"),
                bytes: uf2,
            }]
        }
        FlashKind::DragDropHex => {
            let drive = match i.mount {
                Some(d) => d.to_path_buf(),
                None => m
                    .identifier
                    .and_then(|l| find_labeled_drive(i.mount_roots, l))
                    .ok_or_else(|| {
                        CliError::new(
                            "no-drive",
                            format!(
                                "no drive labelled {} is mounted",
                                m.identifier.unwrap_or("?")
                            ),
                        )
                        .hint(m.note)
                    })?,
            };
            let hex = formats::to_hex(&elf::segments(&bytes()?)?);
            vec![Action::Write {
                path: drive.join(format!("{}.hex", i.package)),
                bytes: hex.into_bytes(),
            }]
        }
        FlashKind::Dfu => {
            let (base, bin) = formats::to_bin(&elf::segments(&bytes()?)?);
            let path = i.scratch.join(format!("{}.bin", i.package));
            vec![
                Action::Write {
                    path: path.clone(),
                    bytes: bin,
                },
                Action::Run {
                    program: dfu_util_program(),
                    args: vec![
                        "-a".into(),
                        "0".into(),
                        "-s".into(),
                        format!("{base:#010x}:leave"),
                        "-D".into(),
                        path.display().to_string(),
                    ],
                },
            ]
        }
    };
    Ok(Plan {
        method: name,
        actions,
    })
}

pub fn describe(a: &Action) -> String {
    match a {
        Action::Run { program, args } => format!("run {program} {}", args.join(" ")),
        Action::Write { path, bytes } => {
            format!("write {} bytes to {}", bytes.len(), path.display())
        }
    }
}

pub fn execute(plan: &Plan) -> Result<()> {
    for a in &plan.actions {
        match a {
            Action::Write { path, bytes } => {
                if let Some(dir) = path.parent() {
                    fs::create_dir_all(dir).map_err(|e| {
                        CliError::new("io", format!("cannot create {}: {e}", dir.display()))
                    })?;
                }
                fs::write(path, bytes).map_err(|e| {
                    CliError::new("io", format!("cannot write {}: {e}", path.display()))
                })?;
            }
            Action::Run { program, args } => {
                let st = Command::new(program).args(args).status().map_err(|e| {
                    CliError::new("tool-missing", format!("cannot run `{program}`: {e}"))
                        .hint("run `cargo nucode doctor`")
                })?;
                if !st.success() {
                    return Err(CliError::new(
                        "tool-failed",
                        format!("`{program}` exited with {st}"),
                    ));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::fixture::tiny_elf;

    struct Dir(PathBuf);
    impl Dir {
        fn new(tag: &str) -> Self {
            let d = std::env::temp_dir().join(format!("nucode-flash-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Dir(d)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn inputs<'a>(
        p: &'a Product,
        elf: &'a Path,
        scratch: &'a Path,
        roots: &'a [PathBuf],
    ) -> Inputs<'a> {
        Inputs {
            product: p,
            elf,
            package: "fw",
            scratch,
            method: None,
            chip: None,
            mount: None,
            mount_roots: roots,
        }
    }

    fn write_elf(d: &Dir, addr: u32) -> PathBuf {
        let p = d.0.join("fw.elf");
        fs::write(&p, tiny_elf(addr, &[1, 2, 3, 4], 0)).unwrap();
        p
    }

    #[test]
    fn uf2_plan_targets_the_matching_drive_only() {
        let d = Dir::new("uf2");
        let wrong = d.0.join("media/OTHER");
        let right = d.0.join("media/NU40");
        fs::create_dir_all(&wrong).unwrap();
        fs::create_dir_all(&right).unwrap();
        fs::write(wrong.join("INFO_UF2.TXT"), "Board-ID: SOMETHING-ELSE\n").unwrap();
        fs::write(
            right.join("INFO_UF2.TXT"),
            "UF2 Bootloader\nBoard-ID: BARAM-NU40\n",
        )
        .unwrap();
        let elf = write_elf(&d, 0x1000);
        let roots = [d.0.join("media")];
        let p = plan(&inputs(
            Product::find("nu40dk").unwrap(),
            &elf,
            &d.0,
            &roots,
        ))
        .unwrap();
        assert_eq!(p.method, "uf2");
        let Action::Write { path, bytes } = &p.actions[0] else {
            panic!()
        };
        assert_eq!(path, &right.join("FIRMWARE.UF2"));
        assert_eq!(bytes.len(), 512);
        assert_eq!(
            u32::from_le_bytes(bytes[28..32].try_into().unwrap()),
            0xADA5_2840
        );
    }

    #[test]
    fn uf2_without_a_drive_explains_how_to_enter_the_bootloader() {
        let d = Dir::new("nodrive");
        let elf = write_elf(&d, 0x1000);
        let e = plan(&inputs(Product::find("nu40dk").unwrap(), &elf, &d.0, &[]))
            .err()
            .unwrap();
        assert_eq!(e.code, "no-drive");
        assert!(e.hint.unwrap().contains("Double-tap RESET"));
    }

    #[test]
    fn swd_plan_uses_the_probe_rs_chip_name() {
        let d = Dir::new("swd");
        let elf = write_elf(&d, 0);
        let mut i = inputs(Product::find("nu54vdk").unwrap(), &elf, &d.0, &[]);
        i.method = Some("swd");
        let p = plan(&i).unwrap();
        let Action::Run { args, .. } = &p.actions[0] else {
            panic!()
        };
        assert_eq!(&args[..3], ["download", "--chip", "nRF54L15"]);
        assert!(args.contains(&"--verify".to_string()));
    }

    #[test]
    fn unlisted_probe_target_requires_an_explicit_chip() {
        let d = Dir::new("nochip");
        let elf = write_elf(&d, 0);
        let e = plan(&inputs(Product::find("nu54").unwrap(), &elf, &d.0, &[]))
            .err()
            .unwrap();
        assert_eq!(e.code, "no-chip");
        let mut i = inputs(Product::find("nu54").unwrap(), &elf, &d.0, &[]);
        i.chip = Some("nRF54L15");
        assert!(plan(&i).is_ok());
    }

    #[test]
    fn dfu_plan_writes_a_bin_and_passes_the_flash_base_address() {
        let d = Dir::new("dfu");
        let elf = write_elf(&d, 0x0800_0000);
        let p = plan(&inputs(Product::find("nu80dk").unwrap(), &elf, &d.0, &[])).unwrap();
        assert_eq!(p.method, "dfu");
        let Action::Write { path, bytes } = &p.actions[0] else {
            panic!()
        };
        assert_eq!(
            (
                path.file_name().unwrap().to_str().unwrap(),
                bytes.as_slice()
            ),
            ("fw.bin", &[1u8, 2, 3, 4][..])
        );
        let Action::Run { args, .. } = &p.actions[1] else {
            panic!()
        };
        assert!(args.contains(&"0x08000000:leave".to_string()));
    }

    #[test]
    fn drag_drop_writes_hex_to_the_labelled_drive() {
        let d = Dir::new("dd");
        let drive = d.0.join("media/N54V2PRE");
        fs::create_dir_all(&drive).unwrap();
        let elf = write_elf(&d, 0);
        let roots = [d.0.join("media")];
        let p = plan(&inputs(
            Product::find("nu54vdk").unwrap(),
            &elf,
            &d.0,
            &roots,
        ))
        .unwrap();
        let Action::Write { path, bytes } = &p.actions[0] else {
            panic!()
        };
        assert_eq!(path, &drive.join("fw.hex"));
        assert!(String::from_utf8_lossy(bytes).ends_with(":00000001FF\n"));
    }

    #[test]
    fn explicit_method_must_be_documented_for_the_board() {
        let d = Dir::new("badm");
        let elf = write_elf(&d, 0);
        let mut i = inputs(Product::find("nu32").unwrap(), &elf, &d.0, &[]);
        i.method = Some("uf2");
        let e = plan(&i).err().unwrap();
        assert_eq!(e.code, "bad-method");
        assert_eq!(e.hint.as_deref(), Some("available: swd"));
    }

    #[test]
    fn execute_writes_files_and_reports_tool_failures() {
        let d = Dir::new("exec");
        let target = d.0.join("out/file.bin");
        execute(&Plan {
            method: "t",
            actions: vec![Action::Write {
                path: target.clone(),
                bytes: vec![7],
            }],
        })
        .unwrap();
        assert_eq!(fs::read(&target).unwrap(), vec![7]);
        let e = execute(&Plan {
            method: "t",
            actions: vec![Action::Run {
                program: "/nonexistent/tool".into(),
                args: vec![],
            }],
        })
        .err()
        .unwrap();
        assert_eq!(e.code, "tool-missing");
    }
}
