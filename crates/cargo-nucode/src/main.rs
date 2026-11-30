#![forbid(unsafe_code)]
mod cli;
mod doctor;
mod elf;
mod flash;
mod formats;
mod output;
mod project;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("nucode") {
        args.remove(0);
    }
    let json = args.iter().any(|a| a == "--json");
    if let Err(e) = cli::run(&args) {
        e.report(json);
        std::process::exit(1);
    }
}
