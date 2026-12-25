# Zap — PRD & Roadmap

**Apa ini:** HTTP client di terminal dengan tampilan dan alur kerja seperti [Posting](https://github.com/darrenburns/posting), tapi secepat aplikasi native. Ditulis dengan Rust, satu binary, tanpa akun cloud.

**Prinsip utama:** logic dulu, tampilan belakangan. Kirim request dan simpan data harus teruji tanpa TUI, supaya "request gagal" dan "layout berantakan" tidak di-debug bersamaan.

*Dirombak 2026-12-25: arah produk berubah dari "list + popup form" menjadi layar kerja ala Posting.*

---

## 1. Masalah

- **Postman** berat di RAM dan storage untuk kebutuhan yang sebenarnya sederhana.
- **Posting** tampilannya bagus dan alurnya enak, tapi terasa tersendat.
- **Bruno** mulus, tapi harus keluar dari terminal.

Zap mengisi celahnya: alur kerja Posting, kemulusan Bruno, tetap di terminal.

Pengukuran 2026-12-25 di laptop yang sama, terminal 130x38, dengan dua request tersimpan:

| | Posting 2.11.1 | Zap sekarang (release) |
|---|---|---|
| Waktu buka (median) | 2.090 ms | 8 ms |
| Respons tombol (median) | 28,4 ms | 0,6 ms |
| Memori | 69 MB | 3 MB |

Zap saat ini jauh lebih sederhana daripada Posting, jadi angkanya wajar naik. Batas atasnya ada di bagian 4.

## 2. Target pengguna

Kamu sendiri, dulu. Developer yang kerja di terminal, mengetes API sambil ngoding, dan ingin mengedit lalu mengirim request tanpa pindah aplikasi.

## 3. Non-goals

Sengaja tidak dibangun, walaupun Posting punya sebagian:

- ❌ Script sebelum/sesudah request, dan sistem plugin
- ❌ Tema yang bisa diganti; satu palet yang memakai warna terminal
- ❌ Impor OpenAPI dan Postman
- ❌ Memantau perubahan file secara otomatis
- ❌ Dukungan mouse
- ❌ Panel yang bisa di-resize manual, dan membuka beberapa request sekaligus
- ❌ Async runtime. Request jalan di worker thread, jadi UI tidak ikut menunggu
- ❌ GraphQL, WebSocket, gRPC
- ❌ Auth otomatis seperti OAuth2. Basic dan Bearer manual **termasuk** cakupan
- ❌ Cloud sync dan kolaborasi tim

Aturannya tetap: **kalau kamu belum butuh fitur itu minggu ini, jangan desain sistem untuk mengakomodasinya "nanti".**

## 4. Kriteria sukses

1. Kamu berhenti membuka Bruno, Posting, dan Postman untuk kerja harian.
2. Zap terasa mulus, dan itu diukur pada build release:

   | Ukuran | Batas |
   |---|---|
   | Waktu buka dengan 100 request tersimpan | di bawah 50 ms |
   | Respons tombol saat mengetik atau pindah fokus (p95) | di bawah 5 ms |
   | Scroll response 1 MB (p95) | di bawah 16 ms |
   | Memori saat diam | di bawah 20 MB |

3. UI tetap menerima tombol selama request berjalan.
4. Tidak ada data yang hilang diam-diam: file rusak, gagal simpan, dan editan yang belum disimpan selalu diberitahukan.
5. Kamu paham *kenapa* setiap baris kode ada di sana.

---

## 5. Pengalaman pengguna

### 5.1 Layar utama

```
  POST ▾   {{host}}/api/login                                         Kirim
╭─ Collection ─────────╮╭─ Request · login * ──────────────────────────────────╮
│   buat-user     POST ││  Headers  [Body]  Query  Auth                        │
│   daftar-user    GET ││                                                      │
│ > login         POST ││  {                                                   │
│   profil         GET ││    "user": "budi",                                   │
│                      ││    "sandi": "{{sandi}}"                              │
│                      ││  }                                                   │
│                      │╰──────────────────────────────────────────────────────╯
│                      │╭─ Response · 200 OK · 145 ms ─────────────────────────╮
│                      ││  [Body]  Headers                                     │
│                      ││  {                                                   │
│                      ││    "token": "eyJhbGciOi..."                          │
│                      ││  }                                                   │
╰──────────────────────╯╰──────────────────────────────────────────────────────╯
 Env: dev         ^J kirim  ^S simpan  ^N baru  ^E env  Tab pindah  ^C keluar
```

- **URL bar:** method, URL, dan status kirim.
- **Collection:** request tersimpan, urut nama.
- **Request:** semua bagian request diedit langsung di sini, bukan lewat popup.
- **Response:** status, durasi, dan isi response terakhir.
- **Status bar:** environment aktif, tombol yang berlaku untuk fokus saat ini, dan pesan singkat.

Tab dan fokus harus bisa dikenali tanpa mengandalkan warna saja.

Istilah HTTP dan nama panel memakai bahasa Inggris (Headers, Body, Response). Aksi, pesan, dan judul popup memakai bahasa Indonesia.

Wireframe semua layar: [`docs/wireframes/zap-layar-kerja.png`](wireframes/zap-layar-kerja.png).

### 5.2 Alur kerja utama

1. Buka Zap. Fokus langsung di URL bar.
2. Ketik URL, pilih method, isi header, body, query, atau auth bila perlu.
3. `Ctrl+J` mengirim **apa yang tampil di layar**, tersimpan atau belum.
4. Baca response, ubah request, kirim lagi.
5. `Ctrl+S` menyimpan. Request yang belum bernama meminta nama dulu.

### 5.3 Tombol

| Tombol | Aksi |
|---|---|
| `Ctrl+J` | Kirim request. Enter di URL bar juga mengirim |
| `Ctrl+S` | Simpan |
| `Ctrl+N` | Request baru |
| `Ctrl+T` | Pilih method |
| `Ctrl+E` | Pilih environment |
| `Tab` / `Shift+Tab` | Pindah fokus antar bagian |
| `h` / `l` atau kiri / kanan | Ganti tab, saat fokus di baris tab. Ganti jenis auth, saat fokus di baris jenis |
| `j` / `k` atau panah | Bergerak di list dan response |
| `Enter` | Buka request, saat fokus di Collection |
| `d` | Hapus request, saat fokus di Collection, dengan konfirmasi |
| `r` | Ganti nama request, saat fokus di Collection |
| `Ctrl+D` | Hapus baris, saat fokus di daftar header atau query |
| `y` | Salin isi tab response yang aktif |
| `Esc` | Tutup popup, atau berhenti menunggu request yang sedang berjalan |
| `Ctrl+C` | Keluar |

Tombol huruf tanpa `Ctrl` hanya berlaku kalau fokus tidak di isian teks. Semua karakter harus bisa diketik di URL, header, body, query, dan auth.

### 5.4 Editan yang belum disimpan

Request yang berubah ditandai `*`. Pindah request, membuat request baru, atau keluar saat ada perubahan memunculkan pilihan: simpan, buang, atau batal.

### 5.5 Terminal kecil

Harus nyaman di 80x24. Di bawah itu Collection disembunyikan, dan hanya panel yang sedang fokus yang ditampilkan penuh. Di bawah 60x15 cukup tampilkan pesan bahwa terminal terlalu kecil.

---

## 6. Kebutuhan fungsional

### Request
- Method: GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS. Method yang tidak dikenal adalah error.
- Header dan query berupa daftar nama dan nilai, bisa ditambah, diedit, dan dihapus. Nama yang sama boleh muncul lebih dari sekali.
- Body teks multi-baris. JSON yang tidak valid diberi peringatan, tapi tetap bisa dikirim.
- Auth: tanpa auth, Basic, atau Bearer. Kalau diisi, auth menggantikan header Authorization yang ditulis manual, dan pengguna diberi tahu.
- Redirect diikuti, dan batas waktunya 30 detik.

### Environment
- `{{variabel}}` berlaku di URL, header, query, body, dan auth.
- Variabel yang tidak ditemukan membatalkan pengiriman, dengan pesan yang menyebut namanya.

### Response
- Status, durasi sampai body selesai dibaca, header (termasuk yang ganda), dan body.
- JSON dirapikan. Baris panjang dibungkus.
- Hanya response dari pengiriman terakhir yang tampil. Response yang terlambat dari request lama diabaikan.
- Error jaringan tampil sebagai pesan yang bisa dimengerti di panel Response.

### Penyimpanan
- Data ada di `~/.zap/` (`request.json`, `environment.json`, `history.json`), atau di folder yang ditentukan `ZAP_HOME`.
- File lama tetap terbaca setelah query dan auth ditambahkan.
- File rusak tidak pernah ditimpa. Kegagalan menulis tidak merusak file lama.
- Isi file berupa teks biasa, termasuk token. Dokumentasi menyarankan menyimpan rahasia di environment, bukan langsung di request.

### CLI
`zap req`, `save`, `list`, dan `run` tetap bekerja dengan data yang sama. `zap` tanpa perintah membuka TUI.

---

## 7. Arsitektur

```
┌──────────────────────────┐
│   src/ui  (ratatui)      │  state layar, input, gambar
├──────────────────────────┤
│   src/core               │  request, response, storage, environment
│   tidak tahu soal layar  │  dites dengan cargo test biasa
└──────────────────────────┘
```

- `core` tidak mengimpor `ratatui`, `crossterm`, `ui`, atau `cli`.
- Event loop berjalan sinkron. Request dikirim di worker thread, dan hasilnya kembali lewat channel dengan nomor urut, supaya response lama bisa dikenali.
- Layar hanya digambar ulang kalau ada yang berubah, bukan terus-menerus.
- Request yang diedit adalah salinan kerja (draft) yang terpisah dari data tersimpan.
- `reqwest::blocking` tidak bisa dibatalkan di tengah jalan. `Esc` berarti berhenti menunggu dan mengabaikan hasilnya.

Posting hanya dijadikan acuan tata letak dan alur. Kodenya tidak disalin.

---

## 8. Roadmap

### ✅ Fase 0-5 — Fondasi (selesai Juli 2026)
Kirim request, simpan dan muat data, substitusi environment, perintah CLI, TUI dua panel, dan pemilih environment. Form request baru dari Fase 4 belum sempat dibuat, dan digantikan oleh Fase 7.

### Fase 6 — Kokohkan fondasi
**Tujuan:** yang sudah ada bisa dipercaya sebelum layar baru dibangun di atasnya.

- Storage aman, `ZAP_HOME`, dan error tanpa panic
- Satu jalur dari request tersimpan ke pengiriman, dipakai CLI dan TUI
- Durasi asli, variabel tidak ditemukan jadi error, response lama diabaikan
- Terminal pulih saat crash
- Gambar ulang hanya saat ada perubahan

**Selesai kalau:** semua kebutuhan Environment, Response, dan Penyimpanan di bagian 6 terpenuhi untuk fitur yang sudah ada.

### Fase 7 — Layar kerja ala Posting
**Tujuan:** membuat, mengedit, mengirim, dan menyimpan request tanpa keluar dari satu layar.

Urutannya, dan setiap langkah harus sudah bisa dipakai:
1. Tata letak baru: URL bar, Collection, Request, Response, status bar. Request tersimpan tampil dan bisa dikirim.
2. Edit URL dan method, lalu kirim draft.
3. Simpan, request baru, tanda `*`, dan perlindungan editan yang belum disimpan.
4. Tab Headers dan Query.
5. Tab Body dengan editor multi-baris.
6. Tab Auth: Basic dan Bearer.
7. Tab response Body dan Headers, dan salin ke clipboard.
8. Hapus dan ganti nama request.
9. Terminal kecil, dan pengukuran terhadap batas di bagian 4.

**Selesai kalau:** alur di bagian 5.2 bisa dijalankan penuh untuk POST berisi JSON dengan Bearer token, dan semua batas di bagian 4 terpenuhi.

### 🛑 Checkpoint
Pakai Zap beberapa hari untuk kerja beneran. Catat setiap kali terpaksa membuka Bruno atau Posting, dan alasannya. Kalau tidak pernah, project ini boleh dianggap selesai.

### Fase 8 — Pilihan setelah checkpoint
Ambil hanya yang catatannya membuktikan perlu:
- Mode lompat (`Ctrl+O`) ke bagian mana pun
- Command palette (`Ctrl+P`) dan cari request
- Riwayat request
- Cari teks di response, dan warna sintaks JSON
- Tab Cookies
- Salin sebagai curl, dan tempel curl ke URL bar
- Buka body di `$EDITOR`
- Pelengkap otomatis nama `{{variabel}}`
- Folder di dalam koleksi
- Body form (`x-www-form-urlencoded`)

---

## 9. Aturan anti over-engineering

1. **Logic dulu, UI belakangan.** Tulis dan tes logic tanpa TUI, baru sambungkan.
2. **YAGNI.** Pakai widget bawaan Ratatui selama cukup. Jangan buat "generic widget" atau layout engine sendiri.
3. **Satu langkah, satu tujuan.** Langkah di Fase 7 tidak digabung dalam satu pengerjaan.
4. **State sesederhana mungkin.** Satu `App` sebagai pemilik state, dan boleh dipecah menjadi beberapa struct per panel.
5. **Mirip Posting bukan alasan.** "Posting punya ini" tidak cukup untuk menambah fitur di luar Fase 7.
6. **Dependency baru wajib dijawab:** apa memang butuh crate ini?

## 10. Tech stack

| Kebutuhan | Crate | Catatan |
|---|---|---|
| HTTP | `reqwest` (blocking) | Basic dan Bearer sudah bawaan |
| Data | `serde`, `serde_json` | |
| TUI | `ratatui`, `crossterm` | |
| Editor body | `ratatui-textarea` | Baru di Fase 7. Dari tim Ratatui, versi 0.9 cocok dengan Ratatui 0.30 |
| Error | `thiserror` | Baru di Fase 6 |
| Folder home | `dirs` | |
| Argumen CLI | `clap` | |
| Test | `tempfile` | Hanya dev-dependency, baru di Fase 6 |

Clipboard memakai alat bawaan sistem (`wl-copy`, `xclip`, `xsel`, `pbcopy`, `clip`), tanpa crate tambahan.

## 11. Dokumen terkait

- `docs/tickets/`: pecahan pekerjaan dari roadmap ini.
- `docs/zap-development-rules.md`: aturan testing, error, dan gaya kode.
- `docs/zap-folder-structure.md`: aturan struktur folder.
- `docs/zap-phase-6-plans.md`: rencana lama, ditulis sebelum perombakan ini. Tab response dan clipboard-nya sekarang masuk Fase 7, dan PRD ini yang berlaku kalau keduanya berbeda.
