# 11: Tab Body multi-baris

**What to build:** Pengguna menulis dan mengubah body beberapa baris langsung di panel Request.

**Wireframe:** layar 2 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [09: Simpan, request baru, dan editan yang aman](09-simpan-dan-request-baru.md)

**Status:** done

- [x] Body bisa diketik, dihapus, dan dijelajahi dengan kursor di banyak baris, dan ikut bergeser kalau lebih panjang dari panel
- [x] Teks multi-baris yang ditempel masuk utuh, dan barisnya tidak dianggap sebagai tombol Enter atau kirim
- [x] `Ctrl+J`, `Ctrl+S`, `Ctrl+N`, `Ctrl+E`, dan `Ctrl+T` tetap berfungsi saat fokus di editor
- [x] Ada cara keluar dari editor dengan keyboard, dan tombolnya terlihat di status bar
- [x] Kalau Content-Type adalah JSON dan isinya tidak valid, muncul peringatan dengan nomor baris, tapi request tetap bisa dikirim. `{{variabel}}` tidak dianggap kesalahan
- [x] Body yang kosong dikirim sebagai tanpa body
- [x] Body tersimpan dan terbaca lagi persis sama, termasuk baris baru
