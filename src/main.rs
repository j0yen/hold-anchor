//! hold-anchor — establish one shared CARGO_TARGET_DIR for the wintermute fleet.
//!
//! Writes `<root>/.cargo/config.toml` with `build.target-dir = "<hold>"` so
//! every `cargo` invocation under `<root>` builds into one directory and
//! reuses any dependency another crate already built.

use anyhow::Result;
use clap::{Parser, Subcommand};
use sigpipe;

mod config;
mod lockcheck;
mod paths;
mod status;
mod verify;

#[derive(Parser)]
#[command(
    name = "hold-anchor",
    about = "Establish one shared CARGO_TARGET_DIR for the wintermute fleet",
    version
)]
struct Cli {
    /// Root of the fleet (default: ~/wintermute)
    #[arg(long, global = true)]
    root: Option<std::path::PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create or merge build.target-dir into <root>/.cargo/config.toml
    Apply {
        /// Custom hold directory (default: <root>/.hold/target)
        #[arg(long)]
        hold: Option<std::path::PathBuf>,

        /// Overwrite a conflicting build.target-dir
        #[arg(long)]
        force: bool,

        /// Path to hold-survey JSON for concurrency caveat
        #[arg(long)]
        survey: Option<std::path::PathBuf>,
    },

    /// Read-only report: anchored, hold path, hold size, verify result
    Status,

    /// Remove the build.target-dir key (does not delete hold contents)
    Unset,
}

fn main() -> Result<()> {
    // Safety: reset SIGPIPE to default so broken-pipe prints don't panic.
    unsafe { sigpipe::reset() };
    let cli = Cli::parse();

    let root = paths::resolve_root(cli.root.as_deref())?;
    let config_path = paths::config_path(&root);

    match cli.command {
        Command::Apply { hold, force, survey } => {
            let hold_dir = paths::hold_dir(&root, hold.as_deref());
            config::apply(&root, &config_path, &hold_dir, force)?;
            verify::verify(&root, &hold_dir)?;
            if let Some(survey_path) = survey {
                lockcheck::print_caveat(&survey_path)?;
            }
        }
        Command::Status => {
            status::print_status(&root, &config_path)?;
        }
        Command::Unset => {
            config::unset(&config_path)?;
        }
    }

    Ok(())
}
