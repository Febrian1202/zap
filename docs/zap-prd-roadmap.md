# Zap — PRD & Roadmap (TUI Edition)

**Apa ini:** HTTP client di terminal dengan interface TUI (Text User Interface), alternatif Postman yang ringan — RAM & storage kecil, semua di terminal, nggak perlu Electron.

**Prinsip utama:** Bangun *logic* dulu (kirim request, simpan data) sebagai kode yang teruji dan independen, baru bungkus dengan TUI. Jangan debug "request gagal" dan "layout berantakan" secara bersamaan.

---

## 1. Problem Statement

Postman berat (RAM & storage besar) untuk kebutuhan yang sebenarnya sederhana: kirim request, lihat response, simpan request yang sering dipakai. Zap menyelesaikan itu dengan interface visual di terminal — tetap ringan, tetap cepat buka, tanpa akun cloud.

## 2. Target User

Kamu sendiri, dulu. Developer yang kerja di terminal dan mau interface yang lebih nyaman dari command satu-satu, tapi tetap jauh lebih ringan dari Postman.

## 3. Non-Goals (PENTING — baca ini kalau mulai tergoda nambah fitur)

Ini yang **sengaja TIDAK dibangun**, minimal sampai v1.0 kepake stabil:

- ❌ Mouse support di TUI (keyboard-only, standar tools TUI kayak `htop`/`lazygit`)
- ❌ Theming/custom color scheme — pakai palet warna default dulu
- ❌ Async runtime / concurrency (pakai `reqwest::blocking`, TUI tetap bisa responsif tanpa async di scope ini)
- ❌ Plugin system / scripting
- ❌ Cloud sync / team collaboration
- ❌ GraphQL, WebSocket, gRPC support
- ❌ Auth flow otomatis (OAuth2 dance, dll) — cukup manual header/token
- ❌ Split pane yang bisa di-resize manual — layout fixed dulu
- ❌ Multi-tab / multi-window di dalam TUI

Aturan sederhana: **kalau kamu belum pernah butuh fitur itu minggu ini, jangan desain sistem buat mengakomodasinya "nanti".**

## 4. Success Criteria

1. Kamu beneran berhenti buka Postman karena Zap udah cukup
2. TUI-nya kerasa responsif dan nggak buggy (state nggak nyangkut, layout nggak berantakan)
3. Setiap fase selesai dalam waktu wajar karena scope-nya ketat
4. Kamu paham *kenapa* setiap baris kode ada di sana

---

## 5. Arsitektur Tingkat Tinggi

Poin paling penting di project ini: **pisahkan logic dari tampilan**.

```
┌─────────────────────────┐
│   TUI Layer (ratatui)   │  ← cuma urusan render & input
├─────────────────────────┤
│   Core Logic (lib)      │  ← request, storage, environment
│   - tidak tahu apa itu  │     (bisa dites tanpa TUI sama sekali)
│     "layar" atau "key"  │
└─────────────────────────┘
```

Kenapa ini penting: kalau logic kirim-request kamu campur langsung dengan kode render TUI, setiap bug jadi susah dilacak — kamu nggak tahu apakah salah di HTTP call atau di rendering. Dengan dipisah, kamu bisa test logic pakai `cargo test` biasa, tanpa perlu jalanin TUI-nya.

---

## 6. Roadmap

### 🟢 Fase 0 — Setup (½ hari)
- `cargo new zap`
- Tambah dependency inti: `reqwest` (blocking, json), `serde`, `serde_json`
- Struct kosong `Request` dan `Response`

**Selesai kalau:** project compile, `cargo run` jalan tanpa error.

---

### 🟢 Fase 1 — Core logic: kirim request (TANPA UI, 1-3 hari)
**Tujuan:** logic inti jalan dan teruji, diakses lewat `cargo test` atau `main.rs` sementara yang sangat sederhana (bukan CLI penuh, cukup buat verifikasi manual).

Yang dibangun:
- Struct `Request { method, url, headers: Vec<(String, String)>, body: Option<String> }`
- Struct `Response { status, headers, body, duration }`
- Fungsi `send(request: &Request) -> Result<Response, ZapError>`
- Beberapa `#[test]` buat mastiin fungsi ini jalan bener (hit endpoint publik kayak httpbin.org)

**Konsep Rust:** struct, `Result<T, E>`, error handling, `Vec`.

**Kenapa belum ada UI sama sekali di fase ini:** karena kalau logic-nya belum benar, TUI di atasnya cuma bakal nampilin bug yang sama dengan tampilan yang lebih membingungkan untuk didebug.

**Selesai kalau:** kamu yakin fungsi `send()` reliable — test pass, dicoba manual ke beberapa endpoint beda.

---

### 🟢 Fase 2 — Storage logic (TANPA UI, 2-3 hari)
**Tujuan:** logic simpan/load data juga solid sebelum disentuh UI.

Yang dibangun:
- Struct `SavedRequest`, `Environment`
- Fungsi save/load ke `~/.zap/requests.json` dan `~/.zap/environments.json`
- Fungsi substitusi variable `{{base_url}}`

**Konsep Rust:** `serde`/`serde_json`, file I/O, `HashMap`, custom error enum.

**Selesai kalau:** kamu bisa manggil fungsi-fungsi ini dari test dan hasilnya konsisten (data ke-save, ke-load balik dengan benar).

---

### 🟡 Fase 3 — TUI Shell: layout dasar + navigasi (3-5 hari)
**Tujuan:** kerangka TUI nyala — bisa dibuka, dinavigasi, ditutup dengan bersih. **Belum ada fungsi kirim request beneran di fase ini.**

Yang dibangun:
- Setup `ratatui` + `crossterm`
- Layout dasar 2 panel: kiri = list saved request, kanan = area detail/response (statis dulu, isinya dummy)
- Event loop: baca keyboard input, render ulang
- Navigasi dasar: panah atas/bawah buat pilih item di list, `q` buat keluar
- State management sederhana: satu struct `App` yang nyimpen "lagi di layar mana", "item mana yang dipilih"

**Konsep baru:** event loop, state management, `enum` buat merepresentasikan "mode" (misal `AppMode::List`, `AppMode::Detail`)

**⚠️ Godaan yang harus ditolak:** jangan mulai wiring ke logic HTTP dulu. Fokus TUI-nya bisa nyala, dinavigasi, keluar dengan bersih (nggak ngerusak terminal pas exit).

**Selesai kalau:** kamu bisa buka Zap, navigasi list pakai keyboard, keluar dengan `q`, terminal kembali normal.

---

### 🟡 Fase 4 — Hubungkan TUI ke Core Logic (3-5 hari)
**Tujuan:** TUI dari Fase 3 disambung ke logic dari Fase 1-2. Ini titik di mana Zap jadi tools yang beneran berfungsi penuh.

Yang dibangun:
- List di panel kiri nampilin `SavedRequest` beneran dari `~/.zap/requests.json`
- Tekan Enter di salah satu item → kirim request beneran → tampilin `Response` di panel kanan
- Loading indicator sederhana selagi request diproses (karena blocking call bisa kerasa "freeze" sebentar — kasih pesan "Sending...")
- Form sederhana buat bikin request baru (input method, url, headers) — bisa mulai dari yang sangat basic (single-line text input)

**Konsep baru:** menghubungkan dua layer (UI dan logic) tanpa nyampur tanggung jawabnya, handling error di level UI (misal network timeout ditampilin sebagai pesan, bukan bikin app crash)

**Selesai kalau:** kamu bisa pilih saved request di TUI, tekan Enter, dan liat response beneran muncul di layar — tanpa keluar dari TUI sama sekali.

---

### 🟡 Fase 5 — Environment switching di TUI (2-3 hari)
**Tujuan:** ganti environment (dev/staging/prod) langsung dari dalam TUI.

Yang dibangun:
- Panel/popup kecil buat pilih environment aktif
- Indikator environment aktif di header/status bar
- Substitusi variable otomatis dipakai pas request dikirim dari TUI

**Checkpoint keputusan:** Setelah fase ini, **berhenti dan evaluasi**. Kalau Fase 0-5 udah cukup buat kebutuhan harian kamu, project ini boleh dianggap "selesai". Fase di bawah ini murni opsional.

---

### 🔴 Fase 6 — Quality of life (opsional, pilih yang kepake aja)
Jangan bangun semuanya sekaligus:
- Request history panel
- Response search/filter di dalam body yang panjang (misal JSON gede)
- Syntax highlighting buat JSON response
- Export/import saved requests
- Status bar dengan shortcut hint (kayak di `lazygit`)

---

## 7. Aturan Anti Over-Engineering

1. **Logic dulu, UI belakangan** — setiap fitur baru, tulis dan tes logic-nya dulu tanpa TUI, baru sambungkan ke UI.
2. **YAGNI** — jangan bikin sistem "generic widget" atau "custom layout engine" sendiri. Pakai widget bawaan `ratatui` (List, Paragraph, Block) selama masih cukup.
3. **Satu fase, satu tujuan** — jangan campur "bikin form input" dengan "bikin environment switcher" di kerjaan yang sama.
4. **State app sesederhana mungkin** — satu struct `App` yang jelas isinya apa aja, jangan sebar state ke banyak tempat.
5. **Dependency baru = pertanyaan wajib:** apa saya beneran butuh crate ini?

## 8. Tech Stack Final

| Kebutuhan | Crate | Kenapa |
|---|---|---|
| HTTP client | `reqwest` (blocking) | Mature, blocking mode = nggak perlu async |
| Serialize/deserialize | `serde` + `serde_json` | Standard di ekosistem Rust |
| TUI framework | `ratatui` | Paling populer & aktif maintained untuk TUI Rust |
| Terminal backend | `crossterm` | Dipakai `ratatui`, cross-platform |
| Resolve home dir | `dirs` | Untuk path `~/.zap/` cross-platform |

Total dependency inti sampai Fase 5: **5 crate**. Kalau kamu nambah lebih dari 8-10 crate sebelum Fase 5 selesai, itu sinyal over-engineering.

**Catatan soal `clap`:** karena interface utama sekarang TUI, `clap` jadi opsional — cuma dipakai kalau kamu mau tambah sedikit command-line flag di luar TUI (misal `zap --version` atau shortcut `zap run <nama>` tanpa buka TUI penuh). Nggak wajib ada dari awal.
