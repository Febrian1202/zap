use crate::core::error::ZapError;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;

const HISTORY_FILE: &str = "history.json";
const COLLECTION_FILE: &str = "request.json";
const ENVIRONMENT_FILE: &str = "environment.json";

// Struct yang akan disimpan/dibaca dari JSON
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct SavedRequest {
    pub method: String,
    pub url: String,
    // Tidak ada di file dari versi lama, dan tidak ditulis kalau kosong.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub query: Vec<QueryParam>,
    pub headers: Vec<String>,
    pub body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<Auth>,
}

/// Satu parameter query. Nilainya disimpan sebelum di-encode.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct QueryParam {
    pub name: String,
    pub value: String,
}

/// Isian auth. Semuanya boleh berisi `{{variabel}}`.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Auth {
    Basic { user: String, password: String },
    Bearer { token: String },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Environment {
    pub name: String,
    pub vars: HashMap<String, String>,
}

/// Folder data Zap beserta file JSON di dalamnya.
#[derive(Debug)]
pub struct Storage {
    dir: PathBuf,
}

impl Storage {
    /// Pakai folder dari `ZAP_HOME`, atau `~/.zap` kalau variabel itu tidak diisi.
    pub fn from_env() -> Result<Self, ZapError> {
        let dir = resolve_dir(env::var_os("ZAP_HOME"), dirs::home_dir())?;
        Ok(Self::at(dir))
    }

    /// Pakai folder tertentu. Folder baru dibuat saat pertama kali menulis.
    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Simpan request terakhir, menggantikan yang sebelumnya.
    pub fn save_last_request(&self, req: &SavedRequest) -> Result<(), ZapError> {
        write_json(&self.dir.join(HISTORY_FILE), req)
    }

    /// Request terakhir, atau `None` kalau belum pernah ada.
    pub fn load_last_request(&self) -> Result<Option<SavedRequest>, ZapError> {
        read_json(&self.dir.join(HISTORY_FILE))
    }

    /// Simpan seluruh koleksi request.
    pub fn save_collection(
        &self,
        collection: &BTreeMap<String, SavedRequest>,
    ) -> Result<(), ZapError> {
        write_json(&self.dir.join(COLLECTION_FILE), collection)
    }

    /// Koleksi request, urut nama. File yang belum ada berarti koleksi kosong.
    pub fn load_collection(&self) -> Result<BTreeMap<String, SavedRequest>, ZapError> {
        Ok(read_json(&self.dir.join(COLLECTION_FILE))?.unwrap_or_default())
    }

    /// Tambah request baru, lalu kembalikan koleksi terbaru. Nama yang kosong atau
    /// sudah dipakai ditolak. Spasi di tepi nama dibuang.
    pub fn add_request(
        &self,
        name: &str,
        req: &SavedRequest,
    ) -> Result<BTreeMap<String, SavedRequest>, ZapError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ZapError::EmptyName);
        }
        let mut collection = self.load_collection()?;
        if collection.contains_key(name) {
            return Err(ZapError::NameTaken);
        }
        collection.insert(name.to_string(), req.clone());
        self.save_collection(&collection)?;
        Ok(collection)
    }

    /// Simpan request dengan nama ini, menggantikan isi lamanya kalau ada, lalu
    /// kembalikan koleksi terbaru.
    pub fn update_request(
        &self,
        name: &str,
        req: &SavedRequest,
    ) -> Result<BTreeMap<String, SavedRequest>, ZapError> {
        let mut collection = self.load_collection()?;
        collection.insert(name.to_string(), req.clone());
        self.save_collection(&collection)?;
        Ok(collection)
    }

    /// Ganti nama request, lalu kembalikan koleksi terbaru. Nama baru yang kosong atau
    /// milik request lain ditolak. Spasi di tepi nama baru dibuang.
    pub fn rename_request(
        &self,
        old: &str,
        new: &str,
    ) -> Result<BTreeMap<String, SavedRequest>, ZapError> {
        let new = new.trim();
        if new.is_empty() {
            return Err(ZapError::EmptyName);
        }
        let mut collection = self.load_collection()?;
        if new != old && collection.contains_key(new) {
            return Err(ZapError::NameTaken);
        }
        let Some(req) = collection.remove(old) else {
            return Err(ZapError::RequestNotFound(old.to_string()));
        };
        collection.insert(new.to_string(), req);
        if new != old {
            self.save_collection(&collection)?;
        }
        Ok(collection)
    }

    /// Hapus request, lalu kembalikan koleksi terbaru. Request yang memang sudah tidak
    /// ada bukan error, dan file-nya tidak ditulis ulang.
    pub fn delete_request(&self, name: &str) -> Result<BTreeMap<String, SavedRequest>, ZapError> {
        let mut collection = self.load_collection()?;
        if collection.remove(name).is_some() {
            self.save_collection(&collection)?;
        }
        Ok(collection)
    }

    /// Simpan seluruh daftar environment.
    pub fn save_environment(&self, envs: &[Environment]) -> Result<(), ZapError> {
        write_json(&self.dir.join(ENVIRONMENT_FILE), envs)
    }

    /// Daftar environment. File yang belum ada berarti daftar kosong.
    pub fn load_environment(&self) -> Result<Vec<Environment>, ZapError> {
        Ok(read_json(&self.dir.join(ENVIRONMENT_FILE))?.unwrap_or_default())
    }
}

fn resolve_dir(zap_home: Option<OsString>, home: Option<PathBuf>) -> Result<PathBuf, ZapError> {
    match zap_home.filter(|dir| !dir.is_empty()) {
        Some(dir) => Ok(dir.into()),
        None => home
            .map(|home| home.join(".zap"))
            .ok_or(ZapError::HomeNotFound),
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, ZapError> {
    let data = match fs::read(path) {
        Ok(data) => data,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(ZapError::ReadFile {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    serde_json::from_slice(&data)
        .map(Some)
        .map_err(|source| ZapError::CorruptFile {
            path: path.to_path_buf(),
            source,
        })
}

fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), ZapError> {
    serde_json::to_vec_pretty(value)
        .map_err(io::Error::from)
        .and_then(|data| replace_file(path, &data))
        .map_err(|source| ZapError::WriteFile {
            path: path.to_path_buf(),
            source,
        })
}

/// Tulis ke file sementara di folder yang sama, lalu ganti file lama dengan
/// `rename`. Kegagalan di tengah jalan hanya mengenai file sementara.
fn replace_file(path: &Path, data: &[u8]) -> io::Result<()> {
    // `rename` ke sebuah symlink akan menghapus link-nya, jadi tulis ke file tujuannya.
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)?;
    }

    let mut temp = target.clone().into_os_string();
    temp.push(format!(".{}.tmp", process::id()));
    let temp = PathBuf::from(temp);

    let result = write_synced(&temp, &target, data).and_then(|()| fs::rename(&temp, &target));
    if result.is_err() {
        // Error aslinya yang penting; gagal membersihkan sisa file tidak menutupinya.
        let _ = fs::remove_file(&temp);
    }
    result
}

fn write_synced(temp: &Path, target: &Path, data: &[u8]) -> io::Result<()> {
    let mut file = File::create(temp)?;
    // File bisa berisi token, jadi izin yang sudah diperketat user harus terbawa.
    if let Ok(metadata) = fs::metadata(target) {
        file.set_permissions(metadata.permissions())?;
    }
    file.write_all(data)?;
    file.sync_all()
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
            query: vec![],
            headers: vec!["Content-Type: application/json".to_string()],
            body: Some("{\"hello\":\"world\"}".to_string()),
            auth: None,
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

    fn sample_request() -> SavedRequest {
        SavedRequest {
            method: "GET".to_string(),
            url: "http://example.test/".to_string(),
            query: vec![],
            headers: vec!["Accept: */*".to_string()],
            body: None,
            auth: None,
        }
    }

    #[test]
    fn last_request_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        // Folder yang belum ada harus dibuat saat menyimpan.
        let storage = Storage::at(dir.path().join("baru"));

        storage.save_last_request(&sample_request()).unwrap();

        let loaded = storage.load_last_request().unwrap().unwrap();
        assert_eq!(loaded.url, "http://example.test/");
        assert_eq!(loaded.headers, ["Accept: */*"]);
    }

    #[test]
    fn collection_roundtrip_replaces_the_old_content() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        let old = BTreeMap::from([("lama".to_string(), sample_request())]);
        let new = BTreeMap::from([("baru".to_string(), sample_request())]);

        storage.save_collection(&old).unwrap();
        storage.save_collection(&new).unwrap();

        let loaded = storage.load_collection().unwrap();
        assert_eq!(loaded.keys().collect::<Vec<_>>(), ["baru"]);
    }

    fn names(collection: &BTreeMap<String, SavedRequest>) -> Vec<&str> {
        collection.keys().map(String::as_str).collect()
    }

    #[test]
    fn added_request_joins_what_is_already_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());

        storage.add_request("b", &sample_request()).unwrap();
        // Proses lain, misalnya `zap save`, menulis ke file yang sama.
        Storage::at(dir.path())
            .add_request("a", &sample_request())
            .unwrap();
        let returned = storage.add_request("  c ", &sample_request()).unwrap();

        assert_eq!(names(&returned), ["a", "b", "c"]);
        assert_eq!(storage.load_collection().unwrap(), returned);
    }

    #[test]
    fn empty_or_taken_name_is_refused_and_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        storage.add_request("login", &sample_request()).unwrap();
        let before = fs::read(dir.path().join(COLLECTION_FILE)).unwrap();
        let mut other = sample_request();
        other.url = "http://lain.test/".to_string();

        for name in ["", "  "] {
            let error = storage.add_request(name, &other).unwrap_err();
            assert!(matches!(error, ZapError::EmptyName), "{error}");
        }
        for name in ["login", " login "] {
            let error = storage.add_request(name, &other).unwrap_err();
            assert!(matches!(error, ZapError::NameTaken), "{error}");
        }

        let after = fs::read(dir.path().join(COLLECTION_FILE)).unwrap();
        assert_eq!(after, before);
    }

    #[test]
    fn updated_request_replaces_only_itself() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        storage.add_request("a", &sample_request()).unwrap();
        storage.add_request("b", &sample_request()).unwrap();
        let mut edited = sample_request();
        edited.method = "POST".to_string();

        let returned = storage.update_request("b", &edited).unwrap();

        assert_eq!(returned["a"], sample_request());
        assert_eq!(returned["b"], edited);
        assert_eq!(storage.load_collection().unwrap(), returned);
    }

    #[test]
    fn renamed_request_leaves_no_copy_behind() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        let mut login = sample_request();
        login.method = "POST".to_string();
        storage.add_request("login", &login).unwrap();
        storage.add_request("profil", &sample_request()).unwrap();

        let returned = storage.rename_request("login", " masuk ").unwrap();

        assert_eq!(names(&returned), ["masuk", "profil"]);
        assert_eq!(returned["masuk"], login);
        assert_eq!(storage.load_collection().unwrap(), returned);
        // Nama yang sama bukan milik request lain, jadi tidak ditolak.
        assert_eq!(storage.rename_request("masuk", "masuk").unwrap(), returned);
    }

    #[test]
    fn refused_rename_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        storage.add_request("login", &sample_request()).unwrap();
        storage.add_request("profil", &sample_request()).unwrap();
        let before = fs::read(dir.path().join(COLLECTION_FILE)).unwrap();

        let empty = storage.rename_request("login", "  ").unwrap_err();
        let taken = storage.rename_request("login", " profil ").unwrap_err();
        let missing = storage.rename_request("hilang", "baru").unwrap_err();

        assert!(matches!(empty, ZapError::EmptyName), "{empty}");
        assert!(matches!(taken, ZapError::NameTaken), "{taken}");
        assert!(matches!(missing, ZapError::RequestNotFound(name) if name == "hilang"));
        let after = fs::read(dir.path().join(COLLECTION_FILE)).unwrap();
        assert_eq!(after, before);
    }

    #[test]
    fn deleted_request_is_gone_and_the_rest_stays() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        storage.add_request("login", &sample_request()).unwrap();
        storage.add_request("profil", &sample_request()).unwrap();

        let returned = storage.delete_request("login").unwrap();

        assert_eq!(names(&returned), ["profil"]);
        assert_eq!(storage.load_collection().unwrap(), returned);
        assert_eq!(storage.delete_request("login").unwrap(), returned);
        assert!(storage.delete_request("profil").unwrap().is_empty());
    }

    #[test]
    fn saving_a_request_leaves_a_corrupt_collection_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        fs::write(dir.path().join(COLLECTION_FILE), "{rusak").unwrap();

        for result in [
            storage.add_request("a", &sample_request()),
            storage.update_request("a", &sample_request()),
            storage.rename_request("a", "b"),
            storage.delete_request("a"),
        ] {
            assert!(matches!(result, Err(ZapError::CorruptFile { .. })));
        }

        let content = fs::read_to_string(dir.path().join(COLLECTION_FILE)).unwrap();
        assert_eq!(content, "{rusak");
    }

    #[test]
    fn environment_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        let vars = HashMap::from([("host".to_string(), "http://example.test".to_string())]);

        storage
            .save_environment(&[Environment {
                name: "dev".to_string(),
                vars: vars.clone(),
            }])
            .unwrap();

        let loaded = storage.load_environment().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].name, "dev");
        assert_eq!(loaded[0].vars, vars);
    }

    #[test]
    fn old_collection_still_loads_and_is_written_back_the_same() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        let old = r#"{"a":{"method":"GET","url":"http://x/","headers":["A: 1"],"body":null}}"#;
        fs::write(dir.path().join(COLLECTION_FILE), old).unwrap();

        let collection = storage.load_collection().unwrap();
        assert!(collection["a"].query.is_empty());
        assert_eq!(collection["a"].auth, None);

        storage.save_collection(&collection).unwrap();
        let written = fs::read_to_string(dir.path().join(COLLECTION_FILE)).unwrap();
        assert!(!written.contains("query"), "{written}");
        assert!(!written.contains("auth"), "{written}");
    }

    #[test]
    fn query_is_saved_in_order_with_repeated_names() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        let mut request = sample_request();
        request.query = [("tag", "b"), ("tag", "a & c")]
            .map(|(name, value)| QueryParam {
                name: name.to_string(),
                value: value.to_string(),
            })
            .to_vec();

        storage.add_request("cari", &request).unwrap();

        assert_eq!(storage.load_collection().unwrap()["cari"], request);
    }

    #[test]
    fn auth_is_saved_and_loaded_the_same() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());

        for auth in [
            Auth::Basic {
                user: "budi".to_string(),
                password: " {{sandi}} ".to_string(),
            },
            Auth::Bearer {
                token: "{{token}}".to_string(),
            },
        ] {
            let mut request = sample_request();
            request.auth = Some(auth);
            storage.update_request("a", &request).unwrap();

            assert_eq!(storage.load_collection().unwrap()["a"], request);
        }
    }

    #[test]
    fn body_is_saved_exactly_as_written() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());

        for body in ["{\n\t\"a\": \"é\"\n}\n\n", "satu\r\ndua\r\n", "\n", " "] {
            let mut request = sample_request();
            request.body = Some(body.to_string());
            storage.update_request("a", &request).unwrap();

            let loaded = storage.load_collection().unwrap();
            assert_eq!(loaded["a"].body.as_deref(), Some(body));
        }
    }

    #[test]
    fn missing_files_load_as_empty() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());

        assert!(storage.load_last_request().unwrap().is_none());
        assert!(storage.load_collection().unwrap().is_empty());
        assert!(storage.load_environment().unwrap().is_empty());
    }

    #[test]
    fn corrupt_files_are_errors_naming_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::at(dir.path());
        // File kosong juga rusak: itu bekas penulisan yang terpotong.
        for (file, content) in [
            (HISTORY_FILE, "{"),
            (COLLECTION_FILE, ""),
            (ENVIRONMENT_FILE, "{}"),
        ] {
            fs::write(dir.path().join(file), content).unwrap();
        }

        for (error, file) in [
            (storage.load_last_request().unwrap_err(), HISTORY_FILE),
            (storage.load_collection().unwrap_err(), COLLECTION_FILE),
            (storage.load_environment().unwrap_err(), ENVIRONMENT_FILE),
        ] {
            assert!(matches!(error, ZapError::CorruptFile { .. }), "{error}");
            assert!(error.to_string().contains(file), "{error}");
        }
    }

    #[test]
    fn unreadable_file_is_an_error_not_an_empty_collection() {
        let dir = tempfile::tempdir().unwrap();
        // Folder bernama request.json ada, tapi tidak bisa dibaca sebagai file.
        fs::create_dir(dir.path().join(COLLECTION_FILE)).unwrap();

        let error = Storage::at(dir.path()).load_collection().unwrap_err();

        assert!(matches!(error, ZapError::ReadFile { .. }), "{error}");
        assert!(error.to_string().contains(COLLECTION_FILE), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn saving_keeps_symlink_and_permissions() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("dotfiles.json");
        let link = dir.path().join(COLLECTION_FILE);
        fs::write(&real, "{}").unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        symlink(&real, &link).unwrap();
        let storage = Storage::at(dir.path());

        let collection = BTreeMap::from([("login".to_string(), sample_request())]);
        storage.save_collection(&collection).unwrap();

        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert!(fs::read_to_string(&real).unwrap().contains("login"));
        assert_eq!(
            fs::metadata(&real).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn zap_home_wins_over_home() {
        let home = Some(PathBuf::from("/home/user"));

        let custom = resolve_dir(Some("/data/zap".into()), home.clone()).unwrap();
        assert_eq!(custom, PathBuf::from("/data/zap"));

        for unset in [None, Some(OsString::new())] {
            let default = resolve_dir(unset, home.clone()).unwrap();
            assert_eq!(default, PathBuf::from("/home/user/.zap"));
        }

        assert!(matches!(
            resolve_dir(None, None),
            Err(ZapError::HomeNotFound)
        ));
    }
}
