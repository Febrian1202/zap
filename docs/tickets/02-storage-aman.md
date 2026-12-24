# 02: Data tersimpan dengan aman

**What to build:** Koleksi request dan environment tidak bisa hilang diam-diam. Kalau file JSON rusak atau tidak bisa dibaca, pengguna melihat pesan yang menyebut file mana yang bermasalah, dan isi file itu tidak disentuh.

**Blocked by:** [01: Pemeriksaan kode hijau lagi](01-quality-gate-hijau.md)

**Status:** ready-for-agent

- [ ] File JSON yang rusak menghasilkan error yang menyebut nama filenya, di CLI maupun saat membuka TUI
- [ ] `zap save` tidak mengubah file koleksi yang rusak
- [ ] File yang belum ada tetap dianggap koleksi kosong, bukan error
- [ ] Penulisan yang gagal di tengah jalan tidak merusak file lama
- [ ] Tidak ada `unwrap` atau `expect` di kode storage selain test; kegagalan dikembalikan sebagai `ZapError` yang memakai `thiserror`
- [ ] `ZAP_HOME` menentukan folder data; tanpa variabel itu tetap memakai `~/.zap`
- [ ] Ada test simpan-lalu-baca, file rusak, dan file tidak ada, semuanya di folder sementara
- [ ] Nama file yang dipakai sekarang (`request.json`, `environment.json`, `history.json`) dipertahankan, dan dokumen di `docs/` disamakan dengannya
- [ ] Catatan di `AGENTS.md` bahwa `ZAP_HOME` belum berfungsi dihapus
