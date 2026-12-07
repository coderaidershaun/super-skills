//! The whole command line surface (D10): four commands, parsed by clap and converted to library types.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use super_skills::{Harness, InitMode, ServeOptions};

#[derive(Parser)]
#[command(name = "super-skills", version, about, disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serve the tools over MCP on stdio
    Mcp(ServeArgs),
    /// Run one tool: JSON arguments on stdin, one JSON line on stdout
    Call {
        /// Name of the tool
        tool: String,
        #[command(flatten)]
        serve: ServeArgs,
    },
    /// Register the server in a project for one harness
    Init {
        harness: HarnessArg,
        /// Write nothing; name each file
        #[arg(long)]
        dry_run: bool,
    },
    /// Check a folder of skills
    Check {
        /// Folder of skill folders
        folder: PathBuf,
    },
}

#[derive(Args)]
struct ServeArgs {
    /// Folder of skill folders; may be repeated, the earlier one wins
    #[arg(long = "library", value_name = "FOLDER")]
    libraries: Vec<PathBuf>,
    /// Leave the embedded library out
    #[arg(long)]
    only: bool,
    /// Where `ingest` writes, relative to the root of each call
    #[arg(long, value_name = "DIR")]
    store: Option<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
enum HarnessArg {
    Claude,
    Codex,
    Agy,
}

impl From<ServeArgs> for ServeOptions {
    fn from(args: ServeArgs) -> Self {
        ServeOptions {
            libraries: args.libraries,
            only_given_libraries: args.only,
            store: args.store,
        }
    }
}

impl From<HarnessArg> for Harness {
    fn from(arg: HarnessArg) -> Self {
        match arg {
            HarnessArg::Claude => Harness::Claude,
            HarnessArg::Codex => Harness::Codex,
            HarnessArg::Agy => Harness::Agy,
        }
    }
}

/// Parses the arguments of the process and runs the chosen command.
pub fn run() -> ExitCode {
    match Cli::parse().command {
        Command::Mcp(serve) => super_skills::serve::mcp::run(&serve.into()),
        Command::Call { tool, serve } => super_skills::serve::call::run(&tool, &serve.into()),
        Command::Init { harness, dry_run } => {
            let mode = if dry_run {
                InitMode::DryRun
            } else {
                InitMode::Write
            };
            super_skills::init::run(harness.into(), mode)
        }
        Command::Check { folder } => super_skills::check::run(&folder),
    }
}
