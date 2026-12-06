//! Binary entry point: parse the command line, then hand the exit code of the command to the process.

mod cli;

fn main() -> std::process::ExitCode {
    cli::run()
}
