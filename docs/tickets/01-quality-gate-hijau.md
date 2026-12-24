# 01: Pemeriksaan kode hijau lagi

**What to build:** Siapa pun yang mulai kerja di Zap mendapat repo yang bersih: semua pemeriksaan lolos dan petunjuk untuk agent sesuai kondisi project sekarang.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, dan `cargo test` lolos semua
- [x] `AGENTS.md` menyebut fase dan struktur folder yang sebenarnya (Fase 5 selesai, `core/` dan `ui/` sudah ada), tanpa larangan membuat folder `ui/`
- [x] `dummy.txt` dihapus
- [x] Upgrade `dirs` ke 7.0.0 dipertahankan, dan build serta test lolos dengannya
