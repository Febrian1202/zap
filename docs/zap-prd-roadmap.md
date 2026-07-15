# Zap — PRD & Roadmap

**Apa ini:** HTTP client di terminal, alternatif Postman yang ringan. Dipakai sendiri sehari-hari sekaligus jadi project belajar Rust.

**Prinsip utama:** Setiap fase harus jadi tools yang *beneran bisa dipakai*, bukan cuma latihan. Kalau sebuah fitur nggak dipakai minggu ini, jangan dibangun minggu ini.

---

## 1. Problem Statement

Postman berat (RAM & storage besar) untuk kebutuhan yang sebenarnya sederhana: kirim request, lihat response, simpan request yang sering dipakai. Zap menyelesaikan itu tanpa GUI Electron, tanpa akun cloud, tanpa fitur yang nggak dipakai.

## 2. Target User

Kamu sendiri, dulu. Developer yang kerja di terminal dan cuma butuh: kirim request → lihat response → simpan buat dipakai lagi.

## 3. Non-Goals (PENTING — baca ini kalau mulai tergoda nambah fitur)

Supaya nggak over-engineering, ini yang **sengaja TIDAK dibangun**, minimal sampai v1.0 kepake stabil:

- ❌ GUI/TUI interaktif (mulai dari CLI murni dulu)
- ❌ Async runtime / concurrency (pakai `reqwest::blocking`)
- ❌ Plugin system / scripting
- ❌ Cloud sync / team collaboration
- ❌ GraphQL, WebSocket, gRPC support
- ❌ Auth flow otomatis (OAuth2 dance, dll) — cukup manual header/token dulu
- ❌ Config format sendiri — pakai JSON yang udah ada tooling-nya (`serde_json`)
- ❌ Plugin/middleware architecture — kalau butuh fitur baru, tambah langsung, jangan bikin sistem "extensible" duluan

Aturan sederhana: **kalau kamu belum pernah butuh fitur itu minggu ini, jangan desain sistem buat mengakomodasinya "nanti".**

## 4. Success Criteria

Project ini dianggap berhasil kalau:
1. Kamu beneran uninstall/berhenti buka Postman karena Zap udah cukup
2. Setiap fase selesai dalam waktu wajar (bukan berbulan-bulan) karena scope-nya ketat
3. Kamu paham *kenapa* setiap baris kode ada di sana — bukan copy-paste dari tutorial

---

## 5. Roadmap

Setiap fase = 1 checkpoint yang harus "jalan dan dipakai" sebelum lanjut. Jangan mulai fase berikutnya kalau fase sebelumnya belum kamu pakai minimal beberapa kali.

### 🟢 Fase 0 — Setup (½ hari)
- `cargo new zap`
- Tambah dependency: `reqwest` (fitur `blocking`, `json`), `serde`, `serde_json`, `clap`
- Struct kosong `Request` dan `Response`, belum ada logic

**Selesai kalau:** project compile, `cargo run` jalan tanpa error.

---

### 🟢 Fase 1 — Core: kirim satu request (1-3 hari)
**Tujuan:** `zap get https://api.example.com` bisa jalan dan nampilin response.

Yang dibangun:
- Parsing argumen pakai `clap`: method (GET/POST/PUT/DELETE), URL
- Struct `Request { method, url, headers: Vec<(String, String)>, body: Option<String> }`
- Fungsi kirim request pakai `reqwest::blocking`
- Tampilkan: status code, headers, body (pretty-print kalau JSON)
- Support header via flag: `zap get URL -H "Authorization: Bearer xxx"`
- Support body via flag: `zap post URL -d '{"name":"budi"}'`

**Konsep Rust yang dipakai:** struct, `Result<T, E>` + error handling, `Vec` (buat headers), basic trait (mungkin `Display` custom buat response).

**Selesai kalau:** kamu ganti Postman buat hit API cepat-cepatan dengan ini, minimal seminggu.

**⚠️ Godaan yang harus ditolak di fase ini:** jangan mulai mikirin "collection", "environment", atau UI dulu. Fokus request-response doang.

---

### 🟢 Fase 2 — Save & load request (2-4 hari)
**Tujuan:** Request yang sering dipakai nggak perlu diketik ulang.

Yang dibangun:
- Struct `SavedRequest` (nama, method, url, headers, body)
- Simpan ke `~/.zap/requests.json` sebagai `Vec<SavedRequest>` atau `HashMap<String, SavedRequest>`
- Command baru:
  - `zap save <nama>` — simpan request terakhir yang dijalanin
  - `zap run <nama>` — jalanin request yang tersimpan
  - `zap list` — tampilin semua saved request
  - `zap delete <nama>`

**Konsep Rust yang dipakai:** `serde`/`serde_json` (serialize/deserialize), file I/O, `HashMap`, error handling yang lebih matang (file not found, JSON corrupt, dll pakai custom error enum).

**Selesai kalau:** kamu punya minimal 5-10 saved request yang beneran kamu pakai berulang, dan udah nggak buka Postman buat itu.

**⚠️ Godaan yang harus ditolak:** jangan mulai bikin "folder/collection" nested dulu. Flat list aja cukup sampai kamu ngerasa beneran butuh grouping.

---

### 🟡 Fase 3 — Environment variables (2-3 hari)
**Tujuan:** URL/token beda antara dev/staging/prod tanpa edit manual tiap kali.

Yang dibangun:
- Struct `Environment { name: String, vars: HashMap<String, String> }`
- Simpan di `~/.zap/environments.json`
- Substitusi `{{base_url}}` di URL/header/body sebelum request dikirim
- Command: `zap env set dev base_url=http://localhost:3000`, `zap run <nama> --env dev`

**Konsep Rust yang dipakai:** string parsing/replace, trait (misal `Resolvable` untuk hal yang bisa disubstitusi), lifetime mulai kerasa kalau kamu pakai `&str` di beberapa tempat.

**Selesai kalau:** kamu switch environment tanpa edit file manual.

**Checkpoint keputusan:** Setelah fase ini, **BERHENTI dan evaluasi**. Kalau Fase 0-3 udah cukup buat kebutuhan harian kamu, project ini boleh dianggap "selesai" — nggak wajib lanjut ke fase berikutnya. Banyak tools bagus berhenti di sini.

---

### 🟡 Fase 4 — Quality of life (opsional, pilih yang kepake aja)
Jangan bangun semuanya sekaligus — pilih 1-2 yang paling kamu butuh:
- Request history (log ke file, `zap history`)
- Response time & size display
- `--verbose` flag buat lihat raw request yang dikirim
- Export/import saved requests (biar bisa share ke device lain)

---

### 🔴 Fase 5 — TUI (opsional, level lanjut, HANYA kalau Fase 1-4 udah dipakai lama dan stabil)
**Tujuan:** interface visual di terminal kayak Postman, pakai `ratatui`.

**⚠️ Ini fase paling gampang bikin over-engineering.** Cuma masuk sini kalau:
1. Kamu udah pakai versi CLI selama minimal beberapa minggu
2. Kamu punya rasa frustrasi konkret ("capek ketik command terus") — bukan sekadar "kayaknya keren"
3. Kamu udah nyaman dengan struct/trait/error handling dari fase sebelumnya

Konsep baru: event loop, state management, mungkin mulai kenalan sama pattern yang lebih kompleks.

---

## 6. Aturan Anti Over-Engineering (pegang ini selama development)

1. **YAGNI (You Aren't Gonna Need It)** — jangan bikin abstraksi/trait/generic buat "kemungkinan nanti dipakai". Bikin konkret dulu, refactor ke abstrak kalau pola yang sama muncul 3x.
2. **Satu fase, satu tujuan** — jangan campur "bikin save request" sama "bikin environment" di PR/commit yang sama.
3. **Kalau ragu, jangan bikin config-nya dulu** — hardcode dulu, baru bikin configurable kalau kamu beneran ganti-ganti value itu.
4. **Dependency baru = pertanyaan wajib:** "apa saya beneran butuh crate ini, atau saya bisa tulis 10 baris sendiri?" Untuk hal kecil (string manipulation dasar, dll), tulis sendiri — itu justru bagian dari belajar.
5. **Cek command lain dulu sebelum bikin fitur baru** — mungkin `httpie`/`curl` udah punya flag yang kamu butuh, cek dulu konvensinya biar Zap familiar dipakai.

## 7. Tech Stack Final

| Kebutuhan | Crate | Kenapa |
|---|---|---|
| HTTP client | `reqwest` (blocking) | Paling mature, blocking mode = nggak perlu async dulu |
| Serialize/deserialize | `serde` + `serde_json` | Standard di ekosistem Rust |
| CLI parsing | `clap` (derive API) | Auto-generate `--help`, validasi argumen |
| TUI (fase 5 aja) | `ratatui` | Kalau beneran sampai situ |

Total dependency inti sampai Fase 3: **4 crate**. Kalau kamu udah nambah lebih dari 8-10 crate sebelum Fase 3 selesai, itu sinyal kamu over-engineering.
