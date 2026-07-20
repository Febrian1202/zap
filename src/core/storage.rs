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

// Unit test untuk storage.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_saved_request() {
        let req = SavedRequest {
            method: "POST".to_string(),
            url: "http://api.com".to_string(),
            headers: vec!["Content-Type: application/json".to_string()],
            body: Some("{\"hello\":\"world\"}".to_string()),
        };

        // Tes apakah struct ini bisa sukses diubah jadi format JSON
        let json_result = serde_json::to_string(&req);
        assert!(json_result.is_ok());

        let json_str = json_result.unwrap();
        // Cek bahwa body dan method-nya ada di dalam JSON string
        assert!(json_str.contains("\"POST\""));
        assert!(json_str.contains(r#"\"hello\":\"world\""#));
    }

    #[test]
    fn test_deserialize_environment() {
        // Anggaplah kita baca string ini dari file JSON
        let mock_json = r#"
        {
            "name": "prod",
            "vars": {
                "host": "api.prod.com",
                "apikey": "secret123"
            }
        }
        "#;

        // Coba parsing kembali jadi struct Rust
        let env_result: Result<Environment, _> = serde_json::from_str(mock_json);
        assert!(env_result.is_ok());

        let env = env_result.unwrap();
        assert_eq!(env.name, "prod");
        assert_eq!(env.vars.get("host").unwrap(), "api.prod.com");
    }
}
