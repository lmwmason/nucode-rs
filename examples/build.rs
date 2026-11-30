fn main() {
    let boards: Vec<String> = std::env::vars()
        .filter_map(|(k, _)| {
            k.strip_prefix("CARGO_FEATURE_NU")
                .map(|r| format!("nu{}", r.to_lowercase()))
        })
        .collect();
    let [board] = boards.as_slice() else {
        panic!(
            "enable exactly one board feature, for example --features nu40dk (found {boards:?})"
        );
    };
    nucode_boards::emit::emit_link_config(board, true);
}
