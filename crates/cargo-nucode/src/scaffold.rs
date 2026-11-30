use nucode_boards::Board;
use std::fs;
use std::path::Path;

pub fn render(name: &str, b: &Board) -> Vec<(&'static str, String)> {
    let time_driver = if b.mcu == "nRF54L15" {
        "time-driver-grtc"
    } else {
        "time-driver-rtc1"
    };
    let target = b.arch.rust_target();
    let cargo_toml = format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[dependencies]
embassy-executor = {{ version = "0.10", features = ["platform-cortex-m", "executor-thread"] }}
embassy-nrf = {{ version = "0.11", features = ["{feat}", "{time_driver}", "gpiote", "defmt"] }}
embassy-time = "0.5"
cortex-m = {{ version = "0.7", features = ["critical-section-single-core"] }}
cortex-m-rt = "0.7"
defmt = "1"
defmt-rtt = "1"
panic-probe = {{ version = "1", features = ["print-defmt"] }}

[profile.release]
debug = 2
lto = true
opt-level = "s"
"#,
        feat = b.embassy_nrf_feature,
    );
    let config = format!(
        r#"[build]
target = "{target}"

[target.{target}]
rustflags = ["-C", "link-arg=-Tlink.x", "-C", "link-arg=-Tdefmt.x"]

[env]
DEFMT_LOG = "info"
"#
    );
    let mut memory = String::from("MEMORY\n{\n");
    for m in b.memory {
        memory.push_str(&format!(
            "  {} : ORIGIN = {:#010x}, LENGTH = {:#x}\n",
            m.name, m.origin, m.length
        ));
    }
    memory.push_str("}\n");

    let main_rs = match b.leds.first() {
        Some(led) => format!(
            r#"#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_nrf::gpio::{{Level, Output, OutputDrive}};
use embassy_time::Timer;
use panic_probe as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {{
    let p = embassy_nrf::init(Default::default());
    let mut led = Output::new(p.P{}_{:02}, Level::Low, OutputDrive::Standard);
    loop {{
        led.toggle();
        Timer::after_millis(500).await;
    }}
}}
"#,
            led.pin.port, led.pin.pin
        ),
        None => String::from(
            r#"#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_time::Timer;
use panic_probe as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let _p = embassy_nrf::init(Default::default());
    loop {
        defmt::info!("alive");
        Timer::after_millis(1000).await;
    }
}
"#,
        ),
    };
    let build_rs = r#"use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::copy("memory.x", out.join("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");
}
"#
    .to_string();
    vec![
        ("Cargo.toml", cargo_toml),
        (".cargo/config.toml", config),
        ("memory.x", memory),
        ("build.rs", build_rs),
        ("src/main.rs", main_rs),
        ("nucode.toml", format!("board = \"{}\"\n", b.id)),
        (".gitignore", "/target\n".to_string()),
    ]
}

pub fn create(dir: &Path, name: &str, b: &Board) -> Result<(), String> {
    if dir.join("Cargo.toml").exists() {
        return Err(format!("{} already contains a Cargo.toml", dir.display()));
    }
    for (rel, content) in render(name, b) {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!(
        "created {} for {} ({})",
        dir.display(),
        b.name,
        b.arch.rust_target()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucode_boards::BOARDS;

    #[test]
    fn every_board_renders_all_files() {
        for b in BOARDS {
            let files = render("demo", b);
            assert_eq!(files.len(), 7, "{}", b.id);
            let memory = &files.iter().find(|f| f.0 == "memory.x").unwrap().1;
            assert!(memory.contains("FLASH") && memory.contains("RAM"));
            let toml = &files.iter().find(|f| f.0 == "Cargo.toml").unwrap().1;
            assert!(toml.contains(b.embassy_nrf_feature));
        }
    }

    #[test]
    fn led_pin_comes_from_board_definition() {
        let main = render("demo", &nucode_boards::NU54V_DK)
            .into_iter()
            .find(|f| f.0 == "src/main.rs")
            .unwrap()
            .1;
        assert!(main.contains("p.P2_09"));
    }
}
