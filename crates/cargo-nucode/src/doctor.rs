//! Host environment diagnostics and target detection.

use crate::flash;
use crate::output::esc;
use std::path::PathBuf;
use std::process::Command;

pub struct Check {
    pub name: String,
    pub ok: bool,
    /// A missing optional tool is reported but does not fail the run.
    pub required: bool,
    pub detail: String,
    pub fix: Option<String>,
}

fn tool_version(program: &str, arg: &str) -> Option<String> {
    let out = Command::new(program).arg(arg).output().ok()?;
    out.status.success().then(|| {
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string()
    })
}

fn dirs_contain(dirs: &[&str], needle: &str) -> bool {
    dirs.iter().any(|d| {
        std::fs::read_dir(d).is_ok_and(|rd| {
            rd.flatten()
                .any(|e| e.file_name().to_string_lossy().contains(needle))
        })
    })
}

pub fn checks() -> Vec<Check> {
    let installed = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let mut v = Vec::new();
    for t in ["thumbv7em-none-eabihf", "thumbv8m.main-none-eabihf"] {
        let ok = installed.lines().any(|l| l == t);
        v.push(Check {
            name: format!("rust target {t}"),
            ok,
            required: true,
            detail: String::new(),
            fix: (!ok).then(|| format!("rustup target add {t}")),
        });
    }
    let probe = tool_version(&flash::probe_rs_program(), "--version");
    v.push(Check {
        name: "probe-rs".into(),
        ok: probe.is_some(),
        required: true,
        detail: probe.clone().unwrap_or_default(),
        fix: probe
            .is_none()
            .then(|| "cargo install probe-rs-tools --locked".to_string()),
    });
    let dfu = tool_version(&flash::dfu_util_program(), "--version");
    v.push(Check {
        name: "dfu-util (NU-80 DK DFU flashing)".into(),
        ok: dfu.is_some(),
        required: false,
        detail: dfu.clone().unwrap_or_default(),
        fix: dfu.is_none().then(|| {
            "install dfu-util with your package manager (Fedora: sudo dnf install dfu-util)"
                .to_string()
        }),
    });
    if cfg!(target_os = "linux") {
        let ok = dirs_contain(
            &[
                "/etc/udev/rules.d",
                "/usr/lib/udev/rules.d",
                "/lib/udev/rules.d",
            ],
            "probe-rs",
        );
        v.push(Check {
            name: "probe-rs udev rules".into(),
            ok,
            required: false,
            detail: String::new(),
            fix: (!ok).then(|| "install https://probe.rs/files/69-probe-rs.rules into /etc/udev/rules.d and run `sudo udevadm control --reload`".to_string()),
        });
    }
    v
}

pub fn checks_json(c: &[Check]) -> String {
    let items: Vec<_> = c
        .iter()
        .map(|c| {
            let fix = c
                .fix
                .as_deref()
                .map(|f| format!("\"{}\"", esc(f)))
                .unwrap_or_else(|| "null".into());
            format!(
                "{{\"name\":\"{}\",\"ok\":{},\"required\":{},\"detail\":\"{}\",\"fix\":{fix}}}",
                esc(&c.name),
                c.ok,
                c.required,
                esc(&c.detail)
            )
        })
        .collect();
    format!("{{\"checks\":[{}]}}", items.join(","))
}

pub struct Detected {
    pub probes: Vec<String>,
    pub uf2_drives: Vec<(PathBuf, String)>,
}

/// Lists attached debug probes (via probe-rs) and mounted UF2 drives.
pub fn detect(roots: &[PathBuf]) -> Detected {
    let probes = Command::new(flash::probe_rs_program())
        .arg("list")
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| l.trim_start().starts_with('['))
                .map(|l| l.trim().to_string())
                .collect()
        })
        .unwrap_or_default();
    let mut drives = Vec::new();
    for r in roots {
        let Ok(rd) = std::fs::read_dir(r) else {
            continue;
        };
        for e in rd.flatten() {
            if let Ok(t) = std::fs::read_to_string(e.path().join("INFO_UF2.TXT")) {
                let id = t
                    .lines()
                    .find_map(|l| l.strip_prefix("Board-ID:"))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                drives.push((e.path(), id));
            }
        }
    }
    Detected {
        probes,
        uf2_drives: drives,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_marks_optional_tools_and_escapes_text() {
        let c = [Check {
            name: "a\"b".into(),
            ok: false,
            required: false,
            detail: String::new(),
            fix: Some("run x".into()),
        }];
        assert_eq!(
            checks_json(&c),
            "{\"checks\":[{\"name\":\"a\\\"b\",\"ok\":false,\"required\":false,\"detail\":\"\",\"fix\":\"run x\"}]}"
        );
    }

    #[test]
    fn detect_reads_uf2_board_ids() {
        let d = std::env::temp_dir().join(format!("nucode-detect-{}", std::process::id()));
        let drive = d.join("DRIVE");
        std::fs::create_dir_all(&drive).unwrap();
        std::fs::write(
            drive.join("INFO_UF2.TXT"),
            "Model: x\nBoard-ID: BARAM-NU40\n",
        )
        .unwrap();
        let found = detect(std::slice::from_ref(&d));
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(found.uf2_drives.len(), 1);
        assert_eq!(found.uf2_drives[0].1, "BARAM-NU40");
    }
}
