//! Configuration loading for cron-human
//!
//! Searches for config files in:
//! 1. `--config <path>` argument (handled by CLI)
//! 2. `$CRON_HUMAN_CONFIG` environment variable
//! 3. Current directory (./cron-human.yaml)
//! 4. XDG config dir (~/.config/cron-human/config.yaml)
//! 5. Home directory (~/.cron-human.yaml)
//!
//! Environment variables override file settings with CRON_HUMAN_ prefix.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// First day of week preference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FirstDayOfWeek {
    #[default]
    Monday,
    Sunday,
}

/// Output configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputConfig {
    /// Time format (12h or 24h)
    pub time_format: String,
    
    /// First day of week (monday or sunday)
    pub first_day_of_week: FirstDayOfWeek,
    
    /// Default timezone (local or IANA name)
    pub timezone: String,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            time_format: "12h".to_string(),
            first_day_of_week: FirstDayOfWeek::Monday,
            timezone: "local".to_string(),
        }
    }
}

/// Language/interpretation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LanguageConfig {
    /// Locale for natural language parsing
    pub locale: String,
    
    /// Business hours start (0-23)
    pub business_hours_start: u8,
    
    /// Business hours end (0-23)
    pub business_hours_end: u8,
}

impl Default for LanguageConfig {
    fn default() -> Self {
        Self {
            locale: "en-US".to_string(),
            business_hours_start: 9,
            business_hours_end: 17,
        }
    }
}

/// Default command behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DefaultsConfig {
    /// Number of runs to show by default in 'next' command
    pub next_count: usize,
    
    /// Enable strict validation by default
    pub strict_validation: bool,
}

impl Default for DefaultsConfig {
    fn default() -> Self {
        Self {
            next_count: 5,
            strict_validation: false,
        }
    }
}

/// Full configuration for cron-human (matches spec section 11.2)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Output/display preferences
    pub output: OutputConfig,
    
    /// Language/interpretation settings
    pub language: LanguageConfig,
    
    /// Default command behavior
    pub defaults: DefaultsConfig,
}

impl Config {
    /// Check if 24-hour time format is enabled
    pub fn use_24h(&self) -> bool {
        matches!(self.output.time_format.to_lowercase().as_str(), "24h" | "24" | "twentyfour")
    }
    
    /// Get timezone, returning None for "local"
    pub fn timezone(&self) -> Option<&str> {
        if self.output.timezone == "local" {
            None
        } else {
            Some(&self.output.timezone)
        }
    }
    
    /// Get business hours as a tuple (start, end)
    pub fn business_hours(&self) -> (u8, u8) {
        (self.language.business_hours_start, self.language.business_hours_end)
    }
}

/// Load configuration from files and environment
pub fn load_config() -> Config {
    load_config_with_path(None)
}

/// Load configuration with optional explicit path
pub fn load_config_with_path(explicit_path: Option<&PathBuf>) -> Config {
    let mut config = Config::default();
    
    // Try explicit path first
    if let Some(path) = explicit_path {
        if let Some(loaded) = load_from_file(path) {
            config = loaded;
        }
    } else {
        // Try loading from files in priority order
        let paths = config_paths();
        for path in paths {
            if let Some(loaded) = load_from_file(&path) {
                config = loaded;
                break;
            }
        }
    }
    
    // Apply environment overrides
    apply_env_overrides(&mut config);
    
    config
}

/// Get ordered list of config file paths to check
fn config_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    
    // Environment variable path (spec section 11.3)
    if let Ok(env_path) = std::env::var("CRON_HUMAN_CONFIG") {
        paths.push(PathBuf::from(env_path));
    }
    
    // Current directory
    paths.push(PathBuf::from("cron-human.yaml"));
    paths.push(PathBuf::from("cron-human.yml"));
    paths.push(PathBuf::from(".cron-human.yaml"));
    
    // XDG config directory
    if let Some(config_dir) = dirs::config_dir() {
        paths.push(config_dir.join("cron-human").join("config.yaml"));
        paths.push(config_dir.join("cron-human").join("config.yml"));
    }
    
    // Home directory
    if let Some(home) = dirs::home_dir() {
        paths.push(home.join(".cron-human.yaml"));
        paths.push(home.join(".cron-human.yml"));
    }
    
    paths
}

/// Try to load config from a file path
fn load_from_file(path: &PathBuf) -> Option<Config> {
    let content = fs::read_to_string(path).ok()?;
    serde_yaml::from_str(&content).ok()
}

/// Apply environment variable overrides (spec section 11.3)
fn apply_env_overrides(config: &mut Config) {
    // CRON_HUMAN_TIMEZONE - Default timezone
    if let Ok(val) = std::env::var("CRON_HUMAN_TIMEZONE") {
        config.output.timezone = val;
    }
    
    // CRON_HUMAN_24H - Use 24-hour format (spec section 11.3)
    if let Ok(val) = std::env::var("CRON_HUMAN_24H") {
        if matches!(val.to_lowercase().as_str(), "1" | "true" | "yes") {
            config.output.time_format = "24h".to_string();
        } else {
            config.output.time_format = "12h".to_string();
        }
    }
}

/// Create a default config file at the given path
pub fn create_default_config(path: &PathBuf) -> std::io::Result<()> {
    let config = Config::default();
    let content = serde_yaml::to_string(&config)
        .map_err(std::io::Error::other)?;
    
    // Add header comment
    let full_content = format!(
        "# cron-human configuration\n\
         # See: https://github.com/sudokatie/cron-human\n\n\
         {content}"
    );
    
    // Create parent directories if needed
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    
    fs::write(path, full_content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    
    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.output.time_format, "12h");
        assert_eq!(config.output.first_day_of_week, FirstDayOfWeek::Monday);
        assert_eq!(config.output.timezone, "local");
        assert_eq!(config.language.locale, "en-US");
        assert_eq!(config.language.business_hours_start, 9);
        assert_eq!(config.language.business_hours_end, 17);
        assert_eq!(config.defaults.next_count, 5);
        assert!(!config.defaults.strict_validation);
    }
    
    #[test]
    fn test_use_24h() {
        let mut config = Config::default();
        assert!(!config.use_24h());
        
        config.output.time_format = "24h".to_string();
        assert!(config.use_24h());
        
        config.output.time_format = "24".to_string();
        assert!(config.use_24h());
    }
    
    #[test]
    fn test_timezone() {
        let mut config = Config::default();
        assert!(config.timezone().is_none());
        
        config.output.timezone = "America/New_York".to_string();
        assert_eq!(config.timezone(), Some("America/New_York"));
    }
    
    #[test]
    fn test_business_hours() {
        let config = Config::default();
        assert_eq!(config.business_hours(), (9, 17));
    }
    
    #[test]
    fn test_config_schema_matches_spec() {
        // Verify YAML serialization matches spec section 11.2
        let config = Config::default();
        let yaml = serde_yaml::to_string(&config).unwrap();
        
        assert!(yaml.contains("output:"));
        assert!(yaml.contains("time_format:"));
        assert!(yaml.contains("first_day_of_week:"));
        assert!(yaml.contains("timezone:"));
        assert!(yaml.contains("language:"));
        assert!(yaml.contains("locale:"));
        assert!(yaml.contains("business_hours_start:"));
        assert!(yaml.contains("business_hours_end:"));
        assert!(yaml.contains("defaults:"));
        assert!(yaml.contains("next_count:"));
        assert!(yaml.contains("strict_validation:"));
    }
    
    #[test]
    fn test_env_override_timezone() {
        let mut config = Config::default();
        env::set_var("CRON_HUMAN_TIMEZONE", "Europe/London");
        apply_env_overrides(&mut config);
        assert_eq!(config.output.timezone, "Europe/London");
        env::remove_var("CRON_HUMAN_TIMEZONE");
    }
    
    #[test]
    fn test_env_override_24h() {
        // Clean slate to avoid race with parallel tests
        env::remove_var("CRON_HUMAN_24H");
        let mut config = Config::default();
        env::set_var("CRON_HUMAN_24H", "true");
        apply_env_overrides(&mut config);
        let result = config.output.time_format.clone();
        env::remove_var("CRON_HUMAN_24H");
        assert_eq!(result, "24h");
    }
    
    #[test]
    fn test_env_override_24h_false() {
        // Clean slate to avoid race with parallel tests
        env::remove_var("CRON_HUMAN_24H");
        let mut config = Config::default();
        config.output.time_format = "24h".to_string();
        env::set_var("CRON_HUMAN_24H", "false");
        apply_env_overrides(&mut config);
        let result = config.output.time_format.clone();
        env::remove_var("CRON_HUMAN_24H");
        assert_eq!(result, "12h");
    }
    
    #[test]
    fn test_config_paths_includes_env_var() {
        env::set_var("CRON_HUMAN_CONFIG", "/custom/path/config.yaml");
        let paths = config_paths();
        assert!(paths.iter().any(|p| p.to_string_lossy().contains("/custom/path/config.yaml")));
        env::remove_var("CRON_HUMAN_CONFIG");
    }
    
    #[test]
    fn test_config_paths_not_empty() {
        let paths = config_paths();
        assert!(!paths.is_empty());
        // Should have at least current dir paths
        assert!(paths.iter().any(|p| p.to_string_lossy().contains("cron-human.yaml")));
    }
}
