use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

// Struct yang akan disimpan/dibaca dari JSON
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SavedRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<String>,
    pub body: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Environment {
    pub name: String,
    pub vars: HashMap<String, String>,
}

// Helper untuk mendapatkan folder ~/.zap/
fn get_storage_path(filename: &str) -> PathBuf {
    let mut path = dirs::home_dir().expect("Could not find home directory");

    path.push(".zap");

    // Pastikan folder .zap sudah ada
    if !path.exists() {
        fs::create_dir_all(&path).expect("Faile to create .zap directory");
    }

    path.push(filename);
    path
}

// ---- Urusan History (Request Terakhir) ---

pub fn save_last_request(req: &SavedRequest) {
    let path = get_storage_path("history.json");
    let data = serde_json::to_string_pretty(req).unwrap();
    fs::write(path, data).expect("Failed to save history");
}

pub fn load_last_request() -> Option<SavedRequest> {
    let path = get_storage_path("history.json");
    if !path.exists() {
        return None;
    }
    let data = fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&data).ok()
}

// --- Urusan Koleksi (zap save, zap run, zap list) ---
pub fn load_collection() -> HashMap<String, SavedRequest> {
    let path = get_storage_path("request.json");
    if !path.exists() {
        return HashMap::new();
    }
    let data = fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&data).unwrap_or_else(|_| HashMap::new())
}

pub fn save_collection(collection: &HashMap<String, SavedRequest>) {
    let path = get_storage_path("request.json");
    let data = serde_json::to_string_pretty(collection).unwrap();
    fs::write(path, data).expect("Failed to save collection");
}

// -- Urusan Environment ---

pub fn load_environment() -> Vec<Environment> {
    let path = get_storage_path("environment.json");
    if !path.exists() {
        return Vec::new();
    }
    let data = fs::read_to_string(&path).unwrap_or_default();
    serde_json::from_str(&data).unwrap_or_else(|_| Vec::new())
}

pub fn save_environment(envs: &[Environment]) {
    let path = get_storage_path("environment.json");
    let data = serde_json::to_string_pretty(envs).unwrap();
    fs::write(path, data).expect("Failed to save environment");
}
