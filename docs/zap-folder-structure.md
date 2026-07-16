# Zap — Struktur Folder

Struktur ini dirancang tumbuh bertahap sesuai roadmap, bukan langsung dibuat lengkap dari awal. Jangan bikin folder kosong "buat nanti" — tambah struktur baru cuma pas beneran dibutuhkan.

---

## Struktur untuk Fase 0-2 (mulai dari sini)

```
zap/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── README.md
└── src/
    ├── main.rs          # entry point, parsing CLI args, panggil fungsi lain
    ├── cli.rs           # definisi struct clap (Command, Args)
    ├── request.rs       # struct Request, logic kirim HTTP request
    ├── response.rs      # struct Response, logic format/print output
    ├── storage.rs       # save/load SavedRequest ke/dari JSON
    └── error.rs         # custom error enum (ZapError)
```

**Kenapa flat kayak gini** (bukan langsung bikin folder `src/commands/`, `src/models/`, dst)?
Karena di Fase 0-2 jumlah file kamu masih sedikit (5-6 file). Bikin nested folder buat 5 file itu udah over-engineering — nambah kompleksitas navigasi tanpa manfaat nyata.

---

## Kapan mulai split ke folder (baru relevan mulai Fase 3+)

Kalau `src/` udah mulai kerasa penuh (misal >8-10 file), baru refactor ke:

```
zap/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── README.md
└── src/
    ├── main.rs
    ├── cli.rs                   # definisi clap commands
    ├── error.rs                 # ZapError enum
    ├── http/
    │   ├── mod.rs
    │   ├── request.rs           # struct Request + logic kirim
    │   └── response.rs          # struct Response + formatting
    ├── storage/
    │   ├── mod.rs
    │   ├── requests.rs          # SavedRequest, save/load
    │   └── environments.rs      # Environment, save/load
    └── commands/                # opsional: kalau logic tiap command mulai panjang
        ├── mod.rs
        ├── run.rs
        ├── save.rs
        └── env.rs
```

**Sinyal kamu sudah waktunya pindah ke struktur ini:**
- `main.rs` udah lebih dari ~150-200 baris
- Kamu kesulitan nyari "logic environment ada di mana ya" karena numpuk di satu file
- Ada 2+ konsep berbeda (request storage vs environment storage) yang campur di satu file `storage.rs`

---

## File pendukung yang perlu ada dari awal

### `.gitignore`
```
/target
```
Catatan: untuk project **binary** (bukan library), `Cargo.lock` sebaiknya **di-commit** ke git, bukan di-ignore — beda dari kebiasaan pada library crate.

### Lokasi data user
Data seperti saved request dan environment **bukan disimpan di folder project**, tapi di home directory user:

```
~/.zap/
├── requests.json       # saved requests (Fase 2)
└── environments.json   # environment variables (Fase 3)
```

Pakai crate `dirs` (ringan, cuma butuh satu fungsi: `dirs::home_dir()`) buat resolve path ini secara cross-platform — jangan hardcode path seperti `/home/user/...`.

---

## Aturan biar struktur nggak kebablasan

1. **Jangan bikin folder kosong "buat nanti"** — folder `commands/` baru dibuat pas kamu beneran nulis command ketiga, bukan disiapkan dari Fase 0.
2. **`mod.rs` cuma buat re-export**, jangan taruh logic di situ.
3. **Satu file = satu tanggung jawab jelas.** Kalau `request.rs` udah mulai ngurusin storage juga, itu tanda harus dipisah.
4. Refactor struktur folder itu **reaktif** (respons terhadap rasa sakit nyata: file kepanjangan, susah dicari), bukan **proaktif** (nyiapin struktur "ideal" di awal sebelum ada kebutuhan).
