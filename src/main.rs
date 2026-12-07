//! Binary entry point: hands the arguments of the process to the library crate, and the exit code it returns to the process.

fn main() -> std::process::ExitCode {
    super_skills::run(std::env::args_os())
}
