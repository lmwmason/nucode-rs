//! Project scaffolding and `nucode.toml` handling.

use crate::output::{CliError, Result};
use nucode_boards::{Product, Support};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Options<'a> {
    /// Path to a local nucode-rs checkout; when absent the crates.io versions are used.
    pub nucode_path: Option<&'a Path>,
}

fn dep(name: &str, opts: &Options, features: &str, subdir: &str) -> String {
    match opts.nucode_path {
        Some(root) => format!(
            "{name} = {{ path = \"{}\"{features} }}",
            root.join(subdir).display()
        ),
        None => format!("{name} = {{ version = \"0.1\"{features} }}"),
    }
}

/// Files of a new project, as (relative path, content).
pub fn render(name: &str, p: &Product, opts: &Options) -> Result<Vec<(&'static str, String)>> {
    let Some(mcu) = p.mcu.filter(|_| p.is_buildable()) else {
        let why = match p.support {
            Support::Blocked(r) | Support::NotApplicable(r) => r.to_string(),
            Support::Supported(_) => "product has no MCU".to_string(),
        };
        return Err(CliError::new(
            "not-buildable",
            format!("{} cannot be a firmware target: {why}", p.name),
        )
        .hint("run `cargo nucode boards` to list supported boards"));
    };
    let target = mcu.arch.rust_target();
    let cargo_toml = format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[dependencies]
{nucode}
embassy-executor = {{ version = "0.10", features = ["platform-cortex-m", "executor-thread", "defmt"] }}
cortex-m = {{ version = "0.7", features = ["critical-section-single-core"] }}
cortex-m-rt = "0.7"
defmt = "1"
defmt-rtt = "1"
panic-probe = {{ version = "1", features = ["print-defmt"] }}

[build-dependencies]
{boards}

[profile.release]
debug = 2
lto = true
opt-level = "s"
codegen-units = 1

[profile.dev]
opt-level = "s"
"#,
        nucode = dep(
            "nucode",
            opts,
            &format!(", features = [\"{}\", \"defmt\"]", p.id),
            "crates/nucode"
        ),
        boards = dep(
            "nucode-boards",
            opts,
            ", features = [\"std\"]",
            "crates/nucode-boards"
        ),
    );
    let main_rs = if p.leds.is_empty() {
        r#"#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(_board: Board) {
    loop {
        defmt::info!("alive");
        delay_ms(1000).await;
    }
}
"#
    } else {
        r#"#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut led = board.led;

    loop {
        led.toggle();
        delay_ms(500).await;
    }
}
"#
    };
    Ok(vec![
        ("Cargo.toml", cargo_toml),
        (
            ".cargo/config.toml",
            format!("[build]\ntarget = \"{target}\"\n\n[env]\nDEFMT_LOG = \"info\"\n"),
        ),
        (
            "build.rs",
            format!(
                "fn main() {{\n    nucode_boards::emit::emit_link_config(\"{}\", true);\n}}\n",
                p.id
            ),
        ),
        ("src/main.rs", main_rs.to_string()),
        ("nucode.toml", format!("board = \"{}\"\n", p.id)),
        (".gitignore", "/target\n".to_string()),
    ])
}

pub fn create(dir: &Path, name: &str, p: &Product, opts: &Options) -> Result<()> {
    if dir.join("Cargo.toml").exists() {
        return Err(CliError::new(
            "exists",
            format!("{} already contains a Cargo.toml", dir.display()),
        ));
    }
    for (rel, content) in render(name, p, opts)? {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| io("create", parent, e))?;
        }
        fs::write(&path, content).map_err(|e| io("write", &path, e))?;
    }
    Ok(())
}

fn io(what: &str, path: &Path, e: std::io::Error) -> CliError {
    CliError::new("io", format!("cannot {what} {}: {e}", path.display()))
}

/// A project directory with a valid `nucode.toml`.
pub struct Project {
    pub dir: PathBuf,
    pub product: &'static Product,
    pub package: String,
}

fn toml_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"'))
    })
}

impl Project {
    pub fn load(dir: &Path) -> Result<Self> {
        let cfg = fs::read_to_string(dir.join("nucode.toml")).map_err(|_| {
            CliError::new("no-project", "no nucode.toml in this directory".into())
                .hint("run inside a project created by `cargo nucode new`, or `cargo nucode init --board <id>`")
        })?;
        let id = toml_value(&cfg, "board").ok_or_else(|| {
            CliError::new(
                "bad-config",
                "nucode.toml has no `board = \"...\"` line".into(),
            )
        })?;
        let product = Product::find(id).ok_or_else(|| {
            CliError::new(
                "unknown-board",
                format!("nucode.toml names unknown board `{id}`"),
            )
            .hint("run `cargo nucode boards` for valid ids")
        })?;
        if !product.is_buildable() {
            return Err(CliError::new(
                "not-buildable",
                format!("{} is not a buildable target", product.name),
            ));
        }
        let manifest = fs::read_to_string(dir.join("Cargo.toml"))
            .map_err(|_| CliError::new("no-project", "no Cargo.toml in this directory".into()))?;
        let package = toml_value(&manifest, "name")
            .ok_or_else(|| CliError::new("bad-config", "Cargo.toml has no package name".into()))?
            .to_string();
        let project = Self {
            dir: dir.to_path_buf(),
            product,
            package,
        };
        project.validate(&manifest)?;
        Ok(project)
    }

    /// Checks that the manifest agrees with `nucode.toml`.
    fn validate(&self, manifest: &str) -> Result<()> {
        let feature = format!("\"{}\"", self.product.id);
        let enables = manifest
            .lines()
            .any(|l| l.trim_start().starts_with("nucode ") && l.contains(&feature));
        if !enables {
            return Err(CliError::new(
                "board-mismatch",
                format!(
                    "Cargo.toml does not enable the `{}` feature of the nucode dependency",
                    self.product.id
                ),
            )
            .hint("nucode.toml and the nucode dependency must name the same board"));
        }
        if !self.dir.join("build.rs").exists() {
            return Err(CliError::new(
                "no-build-rs",
                "build.rs is missing; it generates the linker memory map".into(),
            )
            .hint("restore it with `nucode_boards::emit::emit_link_config(\"<board>\", true)`"));
        }
        Ok(())
    }

    pub fn target(&self) -> &'static str {
        self.product.mcu.map(|m| m.arch.rust_target()).unwrap_or("")
    }

    pub fn elf(&self, release: bool) -> PathBuf {
        self.dir
            .join("target")
            .join(self.target())
            .join(if release { "release" } else { "debug" })
            .join(&self.package)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Options<'static> {
        Options {
            nucode_path: Some(Path::new("/sdk")),
        }
    }

    #[test]
    fn project_files_use_sdk_and_board_feature() {
        let files = render("demo", Product::find("nu40dk").unwrap(), &opts()).unwrap();
        let toml = &files.iter().find(|f| f.0 == "Cargo.toml").unwrap().1;
        assert!(toml.contains(
            "nucode = { path = \"/sdk/crates/nucode\", features = [\"nu40dk\", \"defmt\"] }"
        ));
        assert!(!toml.contains("embassy-nrf"));
        let build = &files.iter().find(|f| f.0 == "build.rs").unwrap().1;
        assert!(build.contains("emit_link_config(\"nu40dk\", true)"));
    }

    #[test]
    fn registry_dependency_is_used_without_a_path() {
        let files = render(
            "demo",
            Product::find("nu32").unwrap(),
            &Options { nucode_path: None },
        )
        .unwrap();
        let toml = &files.iter().find(|f| f.0 == "Cargo.toml").unwrap().1;
        assert!(toml.contains("nucode = { version = \"0.1\", features = [\"nu32\", \"defmt\"] }"));
    }

    #[test]
    fn bare_modules_get_a_heartbeat_not_a_blinky() {
        let main = render("d", Product::find("nu40").unwrap(), &opts())
            .unwrap()
            .into_iter()
            .find(|f| f.0 == "src/main.rs")
            .unwrap()
            .1;
        assert!(main.contains("defmt::info!(\"alive\")") && !main.contains("board.led"));
        let main = render("d", Product::find("nu54vdk").unwrap(), &opts())
            .unwrap()
            .into_iter()
            .find(|f| f.0 == "src/main.rs")
            .unwrap()
            .1;
        assert!(main.contains("board.led"));
    }

    #[test]
    fn target_follows_the_mcu_architecture() {
        let cfg = |id| {
            render("d", Product::find(id).unwrap(), &opts())
                .unwrap()
                .into_iter()
                .find(|f| f.0 == ".cargo/config.toml")
                .unwrap()
                .1
        };
        assert!(cfg("nu54vdk").contains("thumbv8m.main-none-eabihf"));
        assert!(cfg("nu80dk").contains("thumbv7em-none-eabihf"));
    }

    #[test]
    fn every_buildable_product_renders() {
        for p in nucode_boards::PRODUCTS.iter().filter(|p| p.is_buildable()) {
            assert!(render("d", p, &opts()).is_ok(), "{}", p.id);
        }
    }

    #[test]
    fn non_mcu_products_are_refused_with_the_reason() {
        for (id, needle) in [
            ("nu80", "transceiver"),
            ("ncm8p", "Linux"),
            ("nu57", "GitBook file attachment"),
            ("nuimu", "sensor"),
        ] {
            let e = render("d", Product::find(id).unwrap(), &opts())
                .err()
                .unwrap();
            assert_eq!(e.code, "not-buildable");
            assert!(e.message.contains(needle), "{id}: {}", e.message);
        }
    }

    #[test]
    fn toml_values_ignore_spacing_and_quotes() {
        assert_eq!(toml_value("board =  \"nu40dk\"\n", "board"), Some("nu40dk"));
        assert_eq!(toml_value("[package]\nname = \"x\"\n", "name"), Some("x"));
        assert_eq!(toml_value("a = 1", "board"), None);
    }
}
