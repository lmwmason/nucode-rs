fn main() {
    let id = std::env::args().nth(1).expect("product id");
    let p = nucode_boards::Product::find(&id).expect("known product");
    let mcu = p.mcu.expect("product has an MCU");
    let all: Vec<_> = mcu
        .hal
        .features
        .iter()
        .chain(p.extra_hal_features)
        .copied()
        .collect();
    println!("{}", all.join(" "));
}
