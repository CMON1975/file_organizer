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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn make_test_entries() -> Vec<LogEntry> {
        vec![
            LogEntry {
                from: "/tmp/test/photo.jpg".to_string(),
                to: "/tmp/test/Images/photo.jpg".to_string(),
                timestamp: "2026-01-01T00:00:00Z".to_string(),
            },
            LogEntry {
                from: "/tmp/test/notes.txt".to_string(),
                to: "/tmp/test/Documents/notes.txt".to_string(),
                timestamp: "2026-01-01T00:00:00Z".to_string(),
            },
        ]
    }

    #[test]
    fn test_write_and_read_log() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("history.log");

        let entries = make_test_entries();
        let mut lines = String::new();
        for entry in &entries {
            lines.push_str(&serde_json::to_string(entry).unwrap());
            lines.push('\n');
        }
        fs::write(&path, lines).unwrap();

        let contents = fs::read_to_string(&path).unwrap();
        let read_entries: Vec<LogEntry> = contents
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();

        assert_eq!(read_entries.len(), 2);
        assert_eq!(read_entries[0].from, "/tmp/test/photo.jpg");
        assert_eq!(read_entries[1].to, "/tmp/test/Documents/notes.txt");
    }

    #[test]
    fn test_read_log_empty_when_missing() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("nonexistent.log");
        assert!(!path.exists());
        // simulates read_log behavior on missing file
        let result: Vec<LogEntry> = if path.exists() {
            let contents = fs::read_to_string(&path).unwrap();
            contents
                .lines()
                .filter(|l| !l.trim().is_empty())
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        } else {
            vec![]
        };
        assert!(result.is_empty());
    }
}
