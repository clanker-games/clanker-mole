//! `cargo house`: Number 9 in the engine's window. It watches `house.toml`.

use std::process::ExitCode;

fn main() -> ExitCode {
    play::main_with::<mole::house::House>(play::Defaults {
        tuning: "house.toml",
        assets: Some("assets"),
        out: "out/house",
    })
}
