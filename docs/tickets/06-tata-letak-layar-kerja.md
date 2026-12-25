# 06: Tata letak layar kerja

**What to build:** Zap terbuka dengan tata letak baru: URL bar, Collection, Request, Response, dan status bar. Pengguna membuka request tersimpan, melihat isinya di panel Request, mengirimnya, dan melihat hasilnya. Mengedit belum termasuk tiket ini.

**Wireframe:** layar 1, 7, 11, 12, 13, 15 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [03: Satu jalur dari request tersimpan ke pengiriman](03-satu-jalur-pengiriman.md), [04: Hasil request bisa dipercaya](04-hasil-request-dipercaya.md), [05: Terminal aman dan ringan](05-terminal-aman-dan-ringan.md)

**Status:** done

- [x] Lima bagian tampil sesuai wireframe di 80x24 dan 120x34
- [x] `Tab` dan `Shift+Tab` memindahkan fokus; panel yang fokus dan tab yang aktif dapat dikenali tanpa warna
- [x] Enter di Collection membuka request itu ke URL bar dan panel Request, tanpa mengirimnya
- [x] `Ctrl+J` mengirim request yang sedang dibuka dari fokus mana pun, begitu juga Enter di URL bar
- [x] Status dan durasi tampil di judul panel Response, dan error tampil di isi panelnya
- [x] `Ctrl+E` membuka popup environment tepat di tengah layar, dan environment aktif tampil di status bar
- [x] Petunjuk tombol di status bar mengikuti fokus; kalau tidak muat, sebagian disembunyikan dan nama environment tetap terbaca
- [x] `Ctrl+C` keluar
- [x] Koleksi kosong menampilkan petunjuk, bukan panel kosong
- [x] Skill `zap-tui-check` disesuaikan dengan tombol baru (keluar, environment, kirim), dan langkah-langkahnya sudah dijalankan
