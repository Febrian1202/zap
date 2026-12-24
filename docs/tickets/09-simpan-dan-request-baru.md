# 09: Simpan, request baru, dan editan yang aman

**What to build:** Pengguna menyimpan hasil editannya, memulai request baru, dan tidak pernah kehilangan editan tanpa ditanya.

**Wireframe:** layar 2, 8, 9 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [02: Data tersimpan dengan aman](02-storage-aman.md), [08: Edit URL dan method, lalu kirim](08-edit-url-dan-method.md)

**Status:** ready-for-agent

- [ ] Request yang berbeda dari versi tersimpan ditandai `*`, dan tandanya hilang kalau editan dikembalikan atau disimpan
- [ ] `Ctrl+S` menyimpan request yang sudah bernama tanpa bertanya, dan meminta nama untuk yang belum
- [ ] Nama kosong atau yang sudah dipakai ditolak dengan pesan di popup, dan request lama tidak berubah
- [ ] `Ctrl+N` membuka request kosong tanpa nama
- [ ] Membuka request lain, `Ctrl+N`, dan `Ctrl+C` saat ada editan memunculkan pilihan simpan, buang, atau batal
- [ ] Memilih simpan pada request tanpa nama meminta nama dulu, lalu melanjutkan aksi semula
- [ ] Kalau penyimpanan gagal, pesannya tampil, editan tetap ada, dan aksi semula tidak dilanjutkan
- [ ] Request yang baru disimpan langsung muncul dan terpilih di Collection, dan tetap ada setelah Zap dibuka ulang
