use imperial_protocol::{default_starter_routines, ensure_builtin_routines, Routine};
use std::path::PathBuf;
use std::sync::OnceLock;
use tracing::{info, warn};

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn init_data_dir(dir: Option<PathBuf>) {
    let resolved = dir.unwrap_or_else(|| {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("imperial-chair")
    });
    let _ = DATA_DIR.set(resolved);
}

pub fn data_dir() -> PathBuf {
    DATA_DIR.get().cloned().unwrap_or_else(|| {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("imperial-chair")
    })
}

pub fn routines_file_path() -> PathBuf {
    data_dir().join("routines.json")
}

pub fn sessions_file_path() -> PathBuf {
    data_dir().join("sessions.json")
}

pub fn auth_file_path() -> PathBuf {
    data_dir().join("auth.json")
}

pub fn load_routines() -> Vec<Routine> {
    let path = routines_file_path();
    if path.exists() {
        match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<Vec<Routine>>(&text) {
                Ok(list) if !list.is_empty() => return ensure_builtin_routines(list),
                Ok(_) => {}
                Err(e) => warn!(
                    "Failed to parse {}: {e}; using starter routines",
                    path.display()
                ),
            },
            Err(e) => warn!(
                "Failed to read {}: {e}; using starter routines",
                path.display()
            ),
        }
    }
    let defaults = default_starter_routines();
    let _ = save_routines(&defaults);
    defaults
}

pub fn save_routines(routines: &[Routine]) -> Result<(), String> {
    let path = routines_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create_dir_all failed: {e}"))?;
    }
    let json = serde_json::to_string_pretty(routines)
        .map_err(|e| format!("serialize routines failed: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("write routines failed: {e}"))?;
    info!("Saved {} routine(s) to {}", routines.len(), path.display());
    Ok(())
}
