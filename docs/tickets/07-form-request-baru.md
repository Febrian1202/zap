# 07: Buat request baru dari TUI

**What to build:** Pengguna membuka form dari TUI, mengisi nama, method, dan URL, lalu menyimpan. Request itu langsung muncul di list, terpilih, dan bisa dikirim dengan Enter tanpa keluar dari Zap.

**Blocked by:** [02: Data tersimpan dengan aman](02-storage-aman.md), [03: Satu jalur dari request tersimpan ke pengiriman](03-satu-jalur-pengiriman.md)

**Status:** ready-for-agent

- [ ] Form bisa dibuka juga saat koleksi masih kosong, dan tombolnya terlihat di layar
- [ ] Pengguna bisa pindah antar isian, memilih method, menghapus karakter, dan membatalkan dengan Esc tanpa menyimpan
- [ ] Semua karakter bisa diketik di isian teks, termasuk `q`, `e`, `j`, `k`, dan `{{host}}`
- [ ] Nama atau URL kosong ditolak dengan pesan, dan isian lain tidak hilang
- [ ] Nama yang sudah dipakai ditolak dengan pesan, dan request lama tidak berubah
- [ ] Gagal menyimpan ditampilkan sebagai pesan di form
- [ ] Request baru tetap ada setelah Zap ditutup dan dibuka lagi
