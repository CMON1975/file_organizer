use chrono::Utc;
use colored::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::Args;
use crate::config::Config;
use crate::log::{LogEntry, write_log};

pub fn organize(args: &Args, config: &Config) -> std::io::Result<()> {
    let target_str = match &args.target_dir {
        Some(d) => d,
        None => {
            eprintln!(
                "{}",
                "Error: target_dir is required when not using --undo.".red()
            );
            std::process::exit(1);
        }
    };

    let target = Path::new(target_str);

    if !target.exists() || !target.is_dir() {
        eprintln!("{}", "Error: target is not a valid directory.".red());
        std::process::exit(1);
    }

    let mut stats: HashMap<&str, u32> = HashMap::new();
    let mut errors: Vec<String> = Vec::new();
    let mut log_entries: Vec<LogEntry> = Vec::new();

    let walker: Box<dyn Iterator<Item = walkdir::DirEntry>> = if args.recursive {
        Box::new(
            WalkDir::new(target)
                .min_depth(1)
                .into_iter()
                .filter_map(|e| e.ok()),
        )
    } else {
        Box::new(
            WalkDir::new(target)
                .min_depth(1)
                .max_depth(1)
                .into_iter()
                .filter_map(|e| e.ok()),
        )
    };

    for entry in walker {
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let category = config.get_category(ext);

        let dest_dir = target.join(category);
        let dest_path = dest_dir.join(path.file_name().unwrap());

        if args.verbose && !args.dry_run {
            println!(
                "{} {} -> {}",
                "[MOVE]".cyan(),
                path.display(),
                dest_path.display()
            );
        }

        if args.dry_run {
            println!(
                "{} {} -> {}",
                "[DRY RUN]".yellow(),
                path.display(),
                dest_path.display()
            );
        } else {
            if let Err(e) = fs::create_dir_all(&dest_dir) {
                errors.push(format!("Could not create {}: {}", dest_dir.display(), e));
                continue;
            }

            let actual_dest = if dest_path.exists() {
                let new_dest = resolve_conflict(&dest_path);
                if let Err(e) = fs::rename(path, &new_dest) {
                    errors.push(format!("Could not move {}: {}", path.display(), e));
                    continue;
                }
                new_dest
            } else {
                if let Err(e) = fs::rename(path, &dest_path) {
                    errors.push(format!("Could not move {}: {}", path.display(), e));
                    continue;
                }
                dest_path.clone()
            };

            log_entries.push(LogEntry {
                from: path.to_string_lossy().to_string(),
                to: actual_dest.to_string_lossy().to_string(),
                timestamp: Utc::now().to_rfc3339(),
            });
        }

        *stats.entry(category).or_insert(0) += 1;
    }

    if !args.dry_run && !log_entries.is_empty() {
        if let Err(e) = write_log(&log_entries) {
            eprintln!(
                "{}",
                format!("Warning: could not write log: {}", e).yellow()
            );
        }
    }

    println!("\n{}", "=== Summary ===".bold());

    for (category, count) in &stats {
        println!("  {}: {} file(s)", category.green(), count);
    }

    if !errors.is_empty() {
        println!("\n{}", "=== Errors ===".red().bold());
        for err in &errors {
            println!("  {}", err.red());
        }
    }

    if args.dry_run {
        println!("\n{}", "[Dry run complete — no files were moved]".yellow());
    }

    Ok(())
}

pub fn resolve_conflict(path: &PathBuf) -> PathBuf {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let parent = path.parent().unwrap();

    let mut counter = 1;
    loop {
        let new_name = if ext.is_empty() {
            format!("{}_{}", stem, counter)
        } else {
            format!("{}_{}.{}", stem, counter, ext)
        };
        let candidate = parent.join(new_name);
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_resolve_conflict_single_conflict() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("photo.jpg");
        // create the conflicting file
        fs::write(&path, "").unwrap();
        let result = resolve_conflict(&path);
        assert_eq!(result, dir.path().join("photo_1.jpg"));
    }

    #[test]
    fn test_resolve_conflict_multiple_conflicts() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("photo.jpg");
        fs::write(&path, "").unwrap();
        fs::write(dir.path().join("photo_1.jpg"), "").unwrap();
        fs::write(dir.path().join("photo_2.jpg"), "").unwrap();
        let result = resolve_conflict(&path);
        assert_eq!(result, dir.path().join("photo_3.jpg"));
    }

    #[test]
    fn test_resolve_conflict_no_extension() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("README");
        fs::write(&path, "").unwrap();
        let result = resolve_conflict(&path);
        assert_eq!(result, dir.path().join("README_1"));
    }
}
