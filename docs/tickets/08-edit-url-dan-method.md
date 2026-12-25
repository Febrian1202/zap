# 08: Edit URL dan method, lalu kirim

**What to build:** Pengguna mengetik URL, memilih method, dan mengirimnya langsung dari layar kerja, dengan atau tanpa request tersimpan. Request yang tersimpan tidak berubah.

**Wireframe:** layar 1, 6, 13 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [06: Tata letak layar kerja](06-tata-letak-layar-kerja.md)

**Status:** done

- [x] Fokus awal ada di URL bar, dan semua karakter bisa diketik di sana, termasuk `q`, `j`, `k`, dan `{{host}}`
- [x] Kursor bisa digeser, dan URL yang lebih panjang dari ruangnya ikut bergeser bersama kursor
- [x] `Ctrl+T` membuka pilihan method, dan semua method yang didukung ada di sana
- [x] Pengiriman memakai isi layar, bukan versi yang tersimpan
- [x] URL kosong atau tidak valid menghasilkan pesan, dan tidak ada yang dikirim
- [x] Mengedit dan mengirim tidak mengubah file koleksi
