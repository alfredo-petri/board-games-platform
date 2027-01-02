use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    api::run(env::args_os().skip(1), env::vars_os().collect())
}
