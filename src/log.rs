use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug)]
pub struct LogEntry {
    pub from: String,
    pub to: String,
    pub timestamp: String,
}

pub fn log_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("file_organizer")
        .join("history.log")
}

pub fn write_log(entries: &[LogEntry]) -> std::io::Result<()> {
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

pub fn read_log() -> std::io::Result<Vec<LogEntry>> {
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
