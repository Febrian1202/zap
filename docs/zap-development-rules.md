# Zap — Development Rules & Best Practices

Dokumen ini adalah checklist kebiasaan yang dipegang selama development, di luar roadmap fitur. Tujuannya: kode tetap rapi dan robust tanpa jadi excuse buat over-engineering.

---

## 1. Testing

### Unit test — wajib untuk semua kode di `core/`
Aturan sederhana: **setiap fungsi publik di `core/` harus punya minimal 1 unit test** sebelum dianggap "selesai", bukan ditambah belakangan.

Ditaruh di file yang sama, pakai `#[cfg(test)] mod tests`:

```rust
// src/core/storage.rs

pub fn save_request(req: &SavedRequest) -> Result<(), ZapError> {
    // ...
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load_roundtrip() {
        let req = SavedRequest {
            name: "test".into(),
            method: "GET".into(),
            url: "http://example.com".into(),
            headers: vec![],
            body: None,
        };
        save_request(&req).unwrap();
        let loaded = load_request("test").unwrap();
        assert_eq!(loaded.url, req.url);
    }
}
```

**Yang wajib ditest:**
- Fungsi save/load (roundtrip: simpan lalu load, hasilnya harus sama)
- Fungsi substitusi environment variable (`{{base_url}}` → nilai asli)
- Error case: file nggak ada, JSON corrupt, variable nggak ketemu

**Yang TIDAK perlu ditest secara unit:**
- Kode di `ui/` (event loop, rendering) — ini domainnya integration/manual testing, karena unit test buat TUI rendering biasanya lebih ribet daripada manfaatnya di skala project ini
- Fungsi trivial getter/setter tanpa logic

### Integration test — untuk alur end-to-end
Rust punya folder khusus `tests/` di root project (sejajar `src/`) buat integration test — ini otomatis dikompilasi terpisah dan mensimulasikan pemakaian dari luar crate.

```
zap/
├── src/
│   └── ...
└── tests/
    ├── request_flow.rs      # test kirim request end-to-end
    └── storage_flow.rs      # test save → list → load → delete
```

Contoh:

```rust
// tests/storage_flow.rs
use zap::core::storage::{save_request, list_requests, delete_request};

#[test]
fn full_crud_flow() {
    // pakai temp directory, jangan sentuh ~/.zap/ asli punya user
    let temp = tempfile::tempdir().unwrap();
    std::env::set_var("ZAP_HOME", temp.path());

    save_request(&sample_request("test1")).unwrap();
    assert_eq!(list_requests().unwrap().len(), 1);

    delete_request("test1").unwrap();
    assert_eq!(list_requests().unwrap().len(), 0);
}
```

**Penting:** integration test yang menyentuh file system HARUS pakai temp directory (crate `tempfile`), jangan pernah baca/tulis ke `~/.zap/` asli. Kalau ini kelewat, test kamu bisa ngerusak data asli kamu sendiri.

**Untuk test yang hit network beneran** (fungsi `send()`), pakai endpoint publik yang stabil (`https://httpbin.org/get`, dll), dan tandai dengan `#[ignore]` supaya nggak jalan otomatis tiap `cargo test` (karena butuh internet & bisa flaky) — jalanin manual pakai `cargo test -- --ignored` kalau perlu.

```rust
#[test]
#[ignore] // butuh koneksi internet, jalankan manual
fn send_real_get_request() {
    let req = Request::get("https://httpbin.org/get");
    let resp = send(&req).unwrap();
    assert_eq!(resp.status, 200);
}
```

### Kapan test dianggap cukup
Jangan obsesif kejar 100% coverage — itu sendiri bentuk over-engineering. Target realistis:
- Semua fungsi `core/` ada unit test buat "jalur normal" + minimal 1 error case
- Ada integration test buat setiap alur utama roadmap (save→load, environment substitution, dst)
- TUI cukup ditest manual (buka app, coba navigasi) — nggak perlu automated test kecuali kamu udah nyaman dengan itu nanti

---

## 2. Error Handling

- **Jangan pakai `.unwrap()` atau `.expect()` di kode production** (`core/`, `ui/`) kecuali kamu yakin 100% nggak mungkin gagal (misal parsing string literal yang udah pasti valid). Di kode test, `.unwrap()` boleh dan wajar.
- Bikin satu enum error per project, pakai crate `thiserror` biar nggak nulis `impl std::error::Error` manual:

```rust
// src/error.rs
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ZapError {
    #[error("gagal kirim request: {0}")]
    RequestFailed(#[from] reqwest::Error),

    #[error("gagal baca/tulis file: {0}")]
    Io(#[from] std::io::Error),

    #[error("gagal parse JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("request '{0}' tidak ditemukan")]
    RequestNotFound(String),

    #[error("variable environment '{0}' tidak ditemukan")]
    EnvVarNotFound(String),
}
```

- Di layer `ui/`, error dari `core/` di-*match* dan ditampilkan sebagai pesan yang manusiawi (bukan `Debug` mentah) — jangan biarkan app crash/panic gara-gara request gagal.

---

## 3. Clippy & Formatting — dijalankan tiap sebelum commit

```bash
cargo fmt              # format otomatis sesuai standar Rust
cargo clippy -- -D warnings   # linter, treat semua warning sebagai error
```

Kalau mau lebih disiplin, bikin git pre-commit hook sederhana (opsional, jangan install tool tambahan yang berat buat ini):

```bash
# .git/hooks/pre-commit
#!/bin/sh
cargo fmt --check || exit 1
cargo clippy -- -D warnings || exit 1
```

---

## 4. Dokumentasi Kode

- Setiap fungsi publik di `core/` dikasih doc comment (`///`) yang jelasin **apa** fungsinya, bukan cuma restate nama fungsi:

```rust
/// Kirim HTTP request dan kembalikan Response.
/// Mengembalikan ZapError::RequestFailed kalau network gagal
/// atau server tidak merespons dalam waktu timeout.
pub fn send(request: &Request) -> Result<Response, ZapError> {
    // ...
}
```

- Jangan dokumentasi berlebihan buat fungsi private yang sudah jelas dari namanya — dokumentasi juga bisa over-engineering kalau kebanyakan.
- `README.md` di root wajib berisi: apa itu Zap, cara install, cara pakai dasar (contoh command/keybinding), bukan cuma placeholder kosong.

---

## 5. Commit & Git Practices

- Commit kecil dan fokus satu perubahan — jangan campur "nambah fitur X" dengan "refactor Y" di commit yang sama.
- Pesan commit pakai format jelas, contoh convention yang ringan (nggak perlu strict Conventional Commits kalau kerja solo, tapi pola ini membantu):
  ```
  feat: tambah fungsi save_request ke storage
  fix: environment variable tidak tersubstitusi di header
  test: tambah integration test untuk crud saved request
  refactor: pisahkan logic http ke module core/request
  ```
- Sebelum commit ke fase berikutnya di roadmap, pastikan `cargo test` dan `cargo clippy` bersih dulu.

---

## 6. Rust-specific Best Practices

- **Hindari `clone()` berlebihan** buat "menghindari error borrow checker". Kalau kamu nge-`clone()` di banyak tempat cuma buat lolos compile, itu sinyal desain ownership-nya perlu dipikir ulang — tapi di level project ini, `clone()` sesekali untuk data kecil (string pendek, struct kecil) itu wajar dan nggak perlu dihindari mati-matian. Jangan micro-optimize di awal.
- **Pakai `&str` untuk parameter fungsi, `String` untuk struct field** — pola umum di Rust: fungsi menerima referensi (`&str`), struct yang menyimpan data punya ownership (`String`).
- **Newtype pattern secukupnya** — kalau kamu ngerasa "URL ini gampang ketuker sama string biasa", boleh bikin `struct Url(String)`, tapi jangan bikin newtype buat semua hal dari awal. Ini nice-to-have, bukan keharusan di scope project ini.
- **Jangan bikin trait sebelum ada 2+ implementasi konkret yang butuh trait itu.** Contoh: jangan bikin trait `Storable` di awal "buat jaga-jaga nanti ada banyak jenis storage" — tunggu sampai kamu beneran punya 2 jenis storage yang perlu interface sama.
- **Gunakan `#[derive(Debug)]` di semua struct** dari awal — берguna banget buat debugging cepat (`println!("{:?}", data)`), murah, dan nggak ada downside.
- **Gunakan `#[derive(Clone)]` hanya kalau beneran perlu di-clone** — jangan derive semua trait "just in case".

---

## 7. Checklist Sebelum Naik ke Fase Berikutnya (Roadmap)

Sebelum pindah dari satu fase ke fase lain, pastikan:

- [ ] `cargo test` semua pass
- [ ] `cargo clippy -- -D warnings` bersih
- [ ] `cargo fmt --check` bersih
- [ ] Fungsi publik baru punya doc comment
- [ ] Kamu udah beneran pakai fitur itu minimal beberapa kali (bukan cuma "kelihatannya jalan")
- [ ] Nggak ada `.unwrap()`/`.expect()` yang nyelip di kode non-test

## 8. Dependency Tambahan untuk Testing (opsional tapi direkomendasikan)

| Kebutuhan | Crate | Kenapa |
|---|---|---|
| Custom error enum tanpa boilerplate | `thiserror` | Ngurangin kode `impl Error` manual |
| Temp directory di test | `tempfile` | Supaya integration test nggak sentuh `~/.zap/` asli |

Total dependency testing: 2 crate tambahan. Ini di luar hitungan "5 crate inti" dari PRD karena `dev-dependencies` nggak masuk ke binary final.
