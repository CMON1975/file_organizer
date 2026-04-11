use clap::Parser;
use colored::*;

mod config;
mod log;
mod organizer;
mod undo;

use config::resolve_config;
use organizer::organize;
use undo::undo;

/// A CLI tool to organize files by type into categorized subdirectories
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Target directory to organize
    pub target_dir: Option<String>,

    /// Preview changes without moving files
    #[arg(long)]
    pub dry_run: bool,

    /// Scan subdirectories recursively
    #[arg(long)]
    pub recursive: bool,

    /// Show detailed output
    #[arg(long)]
    pub verbose: bool,

    /// Path to a custom config file
    #[arg(long)]
    pub config: Option<String>,

    /// Undo the last organize operation
    #[arg(long)]
    pub undo: bool,
}

fn main() {
    let args = Args::parse();

    if args.undo {
        if let Err(e) = undo(&args) {
            eprintln!("{} {}", "Fatal error:".red().bold(), e);
            std::process::exit(1);
        }
        return;
    }

    let config = resolve_config(&args);
    if let Err(e) = organize(&args, &config) {
        eprintln!("{} {}", "Fatal error:".red().bold(), e);
        std::process::exit(1);
    }
}
