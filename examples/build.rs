fn main() {
    let boards: Vec<String> = std::env::vars()
        .filter_map(|(k, _)| {
            k.strip_prefix("CARGO_FEATURE_NU")
                .map(|r| format!("nu{}", r.to_lowercase()))
        })
        .map(|f| f.strip_suffix("_ble").map(str::to_string).unwrap_or(f))
        .collect();
    let [board] = boards.as_slice() else {
        panic!(
            "enable exactly one board feature, for example --features nu40dk (found {boards:?})"
        );
    };
    nucode_boards::emit::emit_link_config(board, true);

    let product = nucode_boards::Product::find(board).expect("known board");
    let family = match product.mcu.expect("buildable board has an MCU").family {
        nucode_boards::Family::Nrf52 => "chip_nrf52",
        nucode_boards::Family::Nrf53 => "chip_nrf53",
        nucode_boards::Family::Nrf91 => "chip_nrf91",
        nucode_boards::Family::Nrf54L | nucode_boards::Family::Nrf54Lm => "chip_nrf54",
        _ => "chip_stm32",
    };
    println!("cargo:rustc-cfg={family}");
    println!("cargo:rustc-cfg=board_{board}");
    println!("cargo:rustc-check-cfg=cfg(chip_nrf52, chip_nrf53, chip_nrf91, chip_nrf54, chip_stm32)");
    println!("cargo:rustc-check-cfg=cfg(board_nu32, board_nu40, board_nu40dk, board_nu53, board_nu95, board_nu54, board_nu54v, board_nu54vdk, board_nu54np, board_nu80dk)");
}
