#![windows_subsystem = "windows"]
use std::{
    env,
    process::{Command, ExitCode},
};
fn main() -> ExitCode {
    let Ok(path) = env::current_exe() else {
        return ExitCode::FAILURE;
    };
    let game = path.parent().unwrap().join("game");
    let mut launch = Command::new(game.join("godot.exe"));
    launch.current_dir(&game).args(["--path", "client"]);
    let switches: Vec<String> = env::args()
        .skip(1)
        .filter(|a| matches!(a.as_str(), "--smoke" | "--campaign" | "--standins"))
        .collect();
    if switches.iter().any(|a| a == "--smoke" || a == "--campaign") {
        launch.arg("--headless");
    }
    if !switches.is_empty() {
        launch.arg("--").args(switches);
    }
    match launch.status() {
        Ok(exit) if exit.success() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
