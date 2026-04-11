use colored::*;
use std::fs;
use std::path::Path;

use crate::Args;
use crate::log::{log_path, read_log};

pub fn undo(args: &Args) -> std::io::Result<()> {
    let entries = read_log()?;

    if entries.is_empty() {
        println!("{}", "No operations to undo.".yellow());
        return Ok(());
    }

    let mut errors: Vec<String> = Vec::new();
    let mut count = 0;

    for entry in entries.iter().rev() {
        let from = Path::new(&entry.to);
        let to = Path::new(&entry.from);

        if !from.exists() {
            errors.push(format!("File no longer exists: {}", from.display()));
            continue;
        }

        if args.verbose {
            println!(
                "{} {} -> {}",
                "[UNDO]".magenta(),
                from.display(),
                to.display()
            );
        }

        if args.dry_run {
            println!(
                "{} {} -> {}",
                "[DRY RUN UNDO]".yellow(),
                from.display(),
                to.display()
            );
        } else {
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent)?;
            }
            if let Err(e) = fs::rename(from, to) {
                errors.push(format!("Could not move {}: {}", from.display(), e));
                continue;
            }
        }
        count += 1;
    }

    println!("\n{}", "=== Undo Summary ===".bold());
    println!("  Restored: {} file(s)", count);

    if !errors.is_empty() {
        println!("\n{}", "=== Errors ===".red().bold());
        for err in &errors {
            println!("  {}", err.red());
        }
    }

    if !args.dry_run {
        fs::write(log_path(), "")?;
        println!("{}", "\nLog cleared.".dimmed());
    } else {
        println!("\n{}", "[Dry run complete — no files were moved]".yellow());
    }

    Ok(())
}
