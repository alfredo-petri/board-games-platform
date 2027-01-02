use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tokio::time::timeout;

/// The binary with these arguments, separated by spaces, and only these variables.
pub fn command(arguments: &str, variables: &[(&str, &str)]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_board-games-api"));
    command
        .args(arguments.split(' '))
        .env_clear()
        .envs(variables.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    command
}

/// Runs the binary to its end. Returns whether it succeeded and everything it wrote.
pub async fn finish(arguments: &str, variables: &[(&str, &str)]) -> (bool, String) {
    let output = timeout(
        Duration::from_secs(30),
        command(arguments, variables).output(),
    )
    .await
    .expect("the process must end by itself")
    .expect("run the binary");
    let mut written = String::from_utf8_lossy(&output.stdout).into_owned();
    written.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.success(), written)
}
