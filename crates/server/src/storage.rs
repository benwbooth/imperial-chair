use imperial_protocol::{
    default_starter_routines, ensure_builtin_routines, CaptureRecord, CaptureSummary, Routine,
};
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

pub fn captures_dir() -> PathBuf {
    data_dir().join("captures")
}

fn sanitize_capture_id(id: &str) -> Result<String, String> {
    if id.is_empty()
        || id.len() > 80
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Invalid capture ID".into());
    }
    Ok(id.to_string())
}

pub fn save_capture(rec: &CaptureRecord) -> Result<(), String> {
    let id = sanitize_capture_id(&rec.id)?;
    let dir = captures_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create_dir_all captures failed: {e}"))?;
    let path = dir.join(format!("{id}.json"));
    let json = serde_json::to_string_pretty(rec)
        .map_err(|e| format!("serialize capture failed: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("write capture failed: {e}"))?;
    info!(
        "Saved telemetry capture '{}' ({} samples, {} frames) to {}",
        rec.program_name,
        rec.sample_count,
        rec.frames.len(),
        path.display()
    );
    Ok(())
}

pub fn load_capture(id: &str) -> Result<CaptureRecord, String> {
    let id = sanitize_capture_id(id)?;
    let path = captures_dir().join(format!("{id}.json"));
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read capture '{id}': {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("Failed to parse capture '{id}': {e}"))
}

pub fn delete_capture(id: &str) -> Result<(), String> {
    let id = sanitize_capture_id(id)?;
    let path = captures_dir().join(format!("{id}.json"));
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Failed to delete capture '{id}': {e}"))?;
    }
    Ok(())
}

pub fn load_capture_summaries() -> Vec<CaptureSummary> {
    let dir = captures_dir();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(rec) = serde_json::from_str::<CaptureRecord>(&text) {
                out.push(rec.to_summary());
            }
        }
    }
    out.sort_by(|a, b| b.started_at_ms.cmp(&a.started_at_ms));
    out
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
