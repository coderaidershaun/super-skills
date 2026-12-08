//! Provides the command line of six commands, parsed by clap, to support the one public function of the crate
//! so that each command reaches the entry function of its job.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::builder::PossibleValuesParser;
use clap::{Args, Parser, Subcommand};

use crate::init::InitMode;
use crate::serve::ServeOptions;

#[derive(Parser)]
#[command(name = "super-skills", version, about, disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// The end of `call --help`: the tools, and where their arguments go.
const CALL_EXAMPLES: &str = "\
Tools: head, search, describe, ingest. The JSON arguments go on stdin, never on the command line:
  echo '{\"include\":[\"tree\"]}' | super-skills call head
  echo '{\"requests\":[{\"id\":\"t\",\"needs\":[\"error messages\"]}]}' | super-skills call search
  echo '{\"skills\":[\"<skill>\"]}' | super-skills call describe
  echo '{\"root\":\"/abs/project\",\"items\":[{\"skill\":\"<skill>\"}]}' | super-skills call ingest
The `tools/list` of `super-skills mcp` gives the schema of each tool.";

#[derive(Subcommand)]
enum Command {
    /// Serve the tools over MCP on stdio
    Mcp(ServeArgs),
    /// Run one tool: JSON arguments on stdin, one JSON line on stdout
    #[command(after_help = CALL_EXAMPLES)]
    Call {
        /// Name of the tool: head, search, describe or ingest
        tool: String,
        #[command(flatten)]
        serve: ServeArgs,
    },
    /// Register the server in a project for one harness, or for every harness when none is named
    Init {
        #[arg(value_parser = PossibleValuesParser::new(crate::init::harness_names()))]
        harness: Option<String>,
        /// Write nothing; name each file
        #[arg(long)]
        dry_run: bool,
    },
    /// List every served skill: its name, its layer and a short description
    List {
        /// Layer of the skills to list: atom, molecule or organism; may be repeated. Left out: every layer
        #[arg(long = "layer", value_name = "LAYER", value_parser = PossibleValuesParser::new(crate::serve::layer_names()))]
        layers: Vec<String>,
        #[command(flatten)]
        libraries: LibraryArgs,
    },
    /// Copy whole skills into the skills folder of each harness, so the harness lists them as its own
    Add {
        /// Names of the skills, as `list` prints them
        #[arg(required = true, value_name = "SKILL")]
        skills: Vec<String>,
        /// Harness whose skills folder gets the skills; may be repeated. Left out: .claude/skills and .agents/skills
        #[arg(long = "for", value_name = "HARNESS", value_parser = PossibleValuesParser::new(crate::init::harness_names()))]
        harnesses: Vec<String>,
        /// Replace a skill folder that holds other files
        #[arg(long)]
        force: bool,
        /// Write nothing; name each skill folder
        #[arg(long)]
        dry_run: bool,
        /// Add too each skill that the named skills link to, and each skill that those link to
        #[arg(long)]
        with_links: bool,
        #[command(flatten)]
        libraries: LibraryArgs,
    },
    /// Check a folder of skills
    Check {
        /// Folder of skill folders
        folder: PathBuf,
    },
}

#[derive(Args)]
struct LibraryArgs {
    /// Folder of skill folders; may be repeated, the earlier one wins
    #[arg(long = "library", value_name = "FOLDER")]
    libraries: Vec<PathBuf>,
    /// Leave the embedded library out
    #[arg(long)]
    only: bool,
}

#[derive(Args)]
struct ServeArgs {
    #[command(flatten)]
    libraries: LibraryArgs,
    /// Where `ingest` writes, relative to the root of each call
    #[arg(long, value_name = "DIR")]
    store: Option<PathBuf>,
}

impl From<LibraryArgs> for ServeOptions {
    fn from(args: LibraryArgs) -> Self {
        ServeOptions {
            libraries: args.libraries,
            only_given_libraries: args.only,
            store: None,
        }
    }
}

impl From<ServeArgs> for ServeOptions {
    fn from(args: ServeArgs) -> Self {
        ServeOptions {
            store: args.store,
            ..args.libraries.into()
        }
    }
}

/// Runs one `super-skills` command line and returns the exit code of the process.
/// `args` holds every argument of the process, the program name first, as `std::env::args_os()` gives them.
/// For `--help`, `--version` and a command line that the parser refuses, it prints and ends the process itself.
pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    match Cli::parse_from(args).command {
        Command::Mcp(serve) => crate::serve::mcp(&serve.into()),
        Command::Call { tool, serve } => crate::serve::call(&tool, &serve.into()),
        Command::Init { harness, dry_run } => {
            let mode = if dry_run {
                InitMode::DryRun
            } else {
                InitMode::Write
            };
            crate::init::run(harness.as_deref(), mode)
        }
        Command::List { layers, libraries } => crate::serve::list(&layers, &libraries.into()),
        Command::Add {
            skills,
            harnesses,
            force,
            dry_run,
            with_links,
            libraries,
        } => {
            let folders = crate::init::skills_folders(&harnesses);
            let options = libraries.into();
            crate::serve::add(&skills, &folders, force, dry_run, with_links, &options)
        }
        Command::Check { folder } => crate::check::run(&folder),
    }
}
