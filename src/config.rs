use colored::*;
use dirs;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::Args;

#[derive(Deserialize, Debug)]
pub struct Config {
    pub categories: HashMap<String, Vec<String>>,
}

impl Config {
    pub fn load(path: &Path) -> Option<Self> {
        let contents = fs::read_to_string(path).ok()?;
        toml::from_str(&contents).ok()
    }

    pub fn default_config() -> Self {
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

    pub fn get_category(&self, extension: &str) -> &str {
        let ext = extension.to_lowercase();
        for (category, extensions) in &self.categories {
            if extensions.iter().any(|e| e == &ext) {
                return category;
            }
        }
        "Other"
    }
}

pub fn resolve_config(args: &Args) -> Config {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_has_expected_categories() {
        let config = Config::default_config();
        assert!(config.categories.contains_key("Images"));
        assert!(config.categories.contains_key("Documents"));
        assert!(config.categories.contains_key("Audio"));
        assert!(config.categories.contains_key("Video"));
        assert!(config.categories.contains_key("Code"));
        assert!(config.categories.contains_key("Archives"));
    }

    #[test]
    fn test_get_category_known_extensions() {
        let config = Config::default_config();
        assert_eq!(config.get_category("jpg"), "Images");
        assert_eq!(config.get_category("pdf"), "Documents");
        assert_eq!(config.get_category("mp3"), "Audio");
        assert_eq!(config.get_category("mp4"), "Video");
        assert_eq!(config.get_category("rs"), "Code");
        assert_eq!(config.get_category("zip"), "Archives");
    }

    #[test]
    fn test_get_category_case_insensitive() {
        let config = Config::default_config();
        assert_eq!(config.get_category("JPG"), "Images");
        assert_eq!(config.get_category("PDF"), "Documents");
    }

    #[test]
    fn test_get_category_unknown_extension() {
        let config = Config::default_config();
        assert_eq!(config.get_category("xyz"), "Other");
        assert_eq!(config.get_category(""), "Other");
    }
}
