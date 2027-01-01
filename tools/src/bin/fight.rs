//! `cargo fight`: the fight test in the engine's window. It watches `fight.toml`.

use std::process::ExitCode;

fn main() -> ExitCode {
    play::main_with::<mole::fight::Fight>(play::Defaults {
        tuning: "fight.toml",
        assets: Some("assets"),
        out: "out/fight",
    })
}
