use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zone {
    pub id: String,
    pub name: String,
    pub edge: Edge,
    pub size: u32,
    pub color: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ZoneConfig {
    pub left: Option<Zone>,
    pub right: Option<Zone>,
    pub top: Option<Zone>,
    pub bottom: Option<Zone>,
}

impl ZoneConfig {
    pub fn get(&self, edge: &Edge) -> &Option<Zone> {
        match edge {
            Edge::Left => &self.left,
            Edge::Right => &self.right,
            Edge::Top => &self.top,
            Edge::Bottom => &self.bottom,
        }
    }

    pub fn set(&mut self, edge: &Edge, zone: Option<Zone>) {
        match edge {
            Edge::Left => self.left = zone,
            Edge::Right => self.right = zone,
            Edge::Top => self.top = zone,
            Edge::Bottom => self.bottom = zone,
        }
    }

    pub fn all(&self) -> Vec<&Zone> {
        [&self.left, &self.right, &self.top, &self.bottom]
            .iter()
            .filter_map(|z| z.as_ref())
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MatchType {
    Exe,
    Title,
    Class,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub zone_id: String,
    pub match_type: MatchType,
    pub pattern: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: u32,
    pub zones: ZoneConfig,
    pub rules: Vec<Rule>,
    pub auto_start: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            zones: ZoneConfig::default(),
            rules: Vec::new(),
            auto_start: false,
        }
    }
}

impl AppConfig {
    fn config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ZoneDesk")
    }

    fn config_path() -> PathBuf {
        Self::config_dir().join("config.json")
    }

    pub fn lock_path() -> PathBuf {
        Self::config_dir().join("dirty.lock")
    }

    pub fn load_or_default() -> Self {
        let path = Self::config_path();
        if path.exists() {
            match fs::read_to_string(&path) {
                Ok(content) => match serde_json::from_str::<AppConfig>(&content) {
                    Ok(config) => return config,
                    Err(e) => log::error!("Config parse error, using defaults: {}", e),
                },
                Err(e) => log::error!("Config read error, using defaults: {}", e),
            }
        }
        AppConfig::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, json).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn write_lock() {
        let path = Self::lock_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&path, "locked");
    }

    pub fn remove_lock() {
        let _ = fs::remove_file(Self::lock_path());
    }

    pub fn check_crash_recovery() -> bool {
        Self::lock_path().exists()
    }
}
