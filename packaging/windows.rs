#![windows_subsystem = "windows"]
use std::{
    env,
    os::windows::process::CommandExt,
    process::{Command, ExitCode, Stdio},
};
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
fn main() -> ExitCode {
    let Ok(path) = env::current_exe() else {
        return ExitCode::FAILURE;
    };
    let game = path.parent().unwrap().join("game");
    let mut launch = Command::new("cmd.exe");
    launch
        .creation_flags(CREATE_NO_WINDOW)
        .current_dir(&game)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .args(["/D", "/C", "godot.exe", "--path", "client"]);
    let switches: Vec<String> = env::args()
        .skip(1)
        .filter(|a| matches!(a.as_str(), "--smoke" | "--campaign" | "--soak" | "--standins"))
        .collect();
    if switches
        .iter()
        .any(|a| matches!(a.as_str(), "--smoke" | "--campaign" | "--soak"))
    {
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
