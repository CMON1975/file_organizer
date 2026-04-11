use chrono::Utc;
use clap::Parser;
use colored::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// A CLI tool to organize files by type into categorized subdirectories
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Target directory to organize
    target_dir: Option<String>,

    /// Preview changes without moving files
    #[arg(long)]
    dry_run: bool,

    /// Scan subdirectories recursively
    #[arg(long)]
    recursive: bool,

    /// Show detailed output
    #[arg(long)]
    verbose: bool,

    /// Path to a custom config file
    #[arg(long)]
    config: Option<String>,

    /// Undo the last organize operation
    #[arg(long)]
    undo: bool,
}

// --- Config ---

#[derive(Deserialize, Debug)]
struct Config {
    categories: HashMap<String, Vec<String>>,
}

impl Config {
    fn load(path: &Path) -> Option<Self> {
        let contents = fs::read_to_string(path).ok()?;
        toml::from_str(&contents).ok()
    }

    fn default_config() -> Self {
        let mut categories = HashMap::new();
        categories.insert(
            "Images".to_string(),
            vec!["jpg", "jpeg", "png", "gif", "bmp", "webp", "svg"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );
        categories.insert(
            "Documents".to_string(),
            vec!["pdf", "doc", "docx", "txt", "md", "csv", "xlsx"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );
        categories.insert(
            "Audio".to_string(),
            vec!["mp3", "wav", "flac", "ogg", "aac"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );
        categories.insert(
            "Video".to_string(),
            vec!["mp4", "mov", "avi", "mkv", "webm"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );
        categories.insert(
            "Code".to_string(),
            vec!["rs", "py", "js", "ts", "html", "css", "c", "cpp", "h"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );
        categories.insert(
            "Archives".to_string(),
            vec!["zip", "tar", "gz", "rar", "7z"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );
        Config { categories }
    }

    fn get_category(&self, extension: &str) -> &str {
        let ext = extension.to_lowercase();
        for (category, extensions) in &self.categories {
            if extensions.iter().any(|e| e == &ext) {
                return category;
            }
        }
        "Other"
    }
}

fn resolve_config(args: &Args) -> Config {
    // 1. --config flag
    if let Some(ref path) = args.config {
        let p = Path::new(path);
        if let Some(cfg) = Config::load(p) {
            println!("{}", format!("Using config: {}", p.display()).dimmed());
            return cfg;
        } else {
            eprintln!(
                "{}",
                format!(
                    "Warning: could not load config at '{}', using defaults.",
                    path
                )
                .yellow()
            );
        }
    }

    // 2. ~/.config/file_organizer/config.toml
    if let Some(config_dir) = dirs::config_dir() {
        let default_path = config_dir.join("file_organizer").join("config.toml");
        if default_path.exists() {
            if let Some(cfg) = Config::load(&default_path) {
                println!(
                    "{}",
                    format!("Using config: {}", default_path.display()).dimmed()
                );
                return cfg;
            }
        }
    }

    // 3. Hardcoded defaults
    Config::default_config()
}

// --- Log ---

#[derive(Serialize, Deserialize, Debug)]
struct LogEntry {
    from: String,
    to: String,
    timestamp: String,
}

fn log_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("file_organizer")
        .join("history.log")
}

fn write_log(entries: &[LogEntry]) -> std::io::Result<()> {
    let path = log_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut lines = String::new();
    for entry in entries {
        lines.push_str(&serde_json::to_string(entry).unwrap());
        lines.push('\n');
    }
    fs::write(&path, lines)
}

fn read_log() -> std::io::Result<Vec<LogEntry>> {
    let path = log_path();
    if !path.exists() {
        return Ok(vec![]);
    }
    let contents = fs::read_to_string(&path)?;
    let entries = contents
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    Ok(entries)
}

fn undo(args: &Args) -> std::io::Result<()> {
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

// --- Organizer ---

fn organize(args: &Args, config: &Config) -> std::io::Result<()> {
    let target_str = match &args.target_dir {
        Some(d) => d,
        None => {
            eprintln!(
                "{}",
                "Error: target_dir is requred when not using --undo.".red()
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
                errors.push(format!("Could not creat {}: {}", dest_dir.display(), e));
                continue;
            }

            let actual_dest = if dest_path.exists() {
                let new_dest = resolve_conflict(&dest_path);
                if let Err(e) = fs::rename(path, &new_dest) {
                    errors.push(format!("Could not movve {}: {}", path.display(), e));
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

fn resolve_conflict(path: &PathBuf) -> PathBuf {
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

// --- Main ---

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
