# Zap — Struktur Folder (TUI Edition)

Prinsip utama struktur ini: **pisahkan logic (core) dari tampilan (TUI)**. Ini bukan cuma soal rapi-rapian folder — ini yang bikin kamu bisa `cargo test` logic tanpa perlu jalanin TUI, dan bikin debug jauh lebih gampang (bug di HTTP call vs bug di rendering jadi jelas bedanya).

---

## Struktur untuk Fase 0-2 (core logic dulu, belum ada UI)

```
zap/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── README.md
└── src/
    ├── main.rs          # sementara: cuma buat manual testing logic, BUKAN TUI/CLI penuh
    ├── request.rs       # struct Request, fungsi send()
    ├── response.rs      # struct Response
    ├── storage.rs       # save/load SavedRequest & Environment ke/dari JSON
    └── error.rs         # custom error enum (ZapError)
```

Di tahap ini jangan bikin folder `ui/` dulu — belum ada isinya, dan folder kosong cuma bikin bingung.

---

## Struktur mulai Fase 3 (TUI mulai masuk)

Di sinilah pemisahan core vs UI mulai kelihatan jelas:

```
zap/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── README.md
└── src/
    ├── main.rs                  # entry point, cuma manggil app::run()
    ├── error.rs                 # ZapError enum (dipakai core & UI)
    │
    ├── core/                    # LOGIC — tidak tahu apa itu "layar" atau "keyboard"
    │   ├── mod.rs
    │   ├── request.rs           # struct Request, fungsi send()
    │   ├── response.rs          # struct Response
    │   └── storage.rs           # SavedRequest, Environment, save/load JSON
    │
    └── ui/                      # TAMPILAN — cuma render & handle input
        ├── mod.rs
        ├── app.rs                # struct App (state utama: mode, selected item, dst)
        ├── event.rs              # baca keyboard input, terjemahkan jadi Action
        ├── layout.rs             # susunan panel (list kiri, detail kanan, dst)
        └── views/
            ├── mod.rs
            ├── list_view.rs      # render panel list saved request
            ├── detail_view.rs    # render panel response/detail
            └── form_view.rs      # render form input request baru (Fase 4+)
```

**Aturan pemisahan yang wajib dijaga:**
- Kode di `core/` **tidak boleh** import apapun dari `ratatui` atau `crossterm`. Kalau kamu ketemu kondisi di mana `core/` "butuh tahu" soal UI, itu tanda ada logic yang salah taruh.
- Kode di `ui/` boleh manggil fungsi dari `core/`, tapi nggak sebaliknya.
- `struct App` di `ui/app.rs` boleh nyimpen data dari `core` (misal `Vec<SavedRequest>` yang lagi ditampilin), tapi App sendiri adalah konsep UI (dia nyimpen "state layar"), bukan konsep bisnis logic.

---

## Kapan mulai pecah lebih detail lagi (Fase 6+, opsional)

Kalau `views/` udah mulai banyak dan tiap view logic-nya kompleks (misal butuh sub-komponen), baru pertimbangkan:

```
    └── ui/
        ├── ...
        └── widgets/              # komponen kecil yang dipakai berulang antar view
            ├── mod.rs
            ├── status_bar.rs
            └── loading_spinner.rs
```

Jangan bikin folder `widgets/` dari awal — baru relevan kalau ada komponen yang beneran dipakai di 2+ tempat berbeda.

---

## File pendukung

### `.gitignore`
```
/target
```
`Cargo.lock` sebaiknya **di-commit** untuk project binary (bukan di-ignore).

### Lokasi data user
```
~/.zap/
├── request.json        # saved requests
├── environment.json    # environment variables
└── history.json        # request terakhir yang dikirim lewat `zap req`
```
Pakai crate `dirs` buat resolve path `home_dir()` secara cross-platform. Kalau variabel `ZAP_HOME` diisi, ketiga file itu ada langsung di folder tersebut, bukan di `~/.zap/`.

---

## Sinyal kapan struktur ini perlu direfactor lagi

- `ui/app.rs` udah lebih dari ~200 baris → mulai pecah state jadi beberapa struct kecil per "mode"
- Ada logic yang ditulis dua kali di dua `view` berbeda → waktunya jadi `widgets/`
- Kamu bingung sendiri nyari "ini logic HTTP-nya di mana" → tanda ada kode `core` yang nyasar ke `ui`

## Aturan umum

1. **Core duluan, UI belakangan** — jangan bikin folder `ui/` sebelum `core/` udah teruji jalan (lihat roadmap Fase 1-2).
2. **`mod.rs` cuma re-export**, jangan taruh logic di situ.
3. Refactor struktur itu **reaktif** (respons ke rasa sakit nyata), bukan proaktif (nyiapin struktur "ideal" sebelum dibutuhkan).
