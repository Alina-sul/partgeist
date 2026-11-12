//! Thin dev CLI: parse args, hand off to `commands`, report errors.

mod commands;

fn main() {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = commands::run(&args) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
