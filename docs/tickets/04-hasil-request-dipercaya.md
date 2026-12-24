# 04: Hasil request bisa dipercaya

**What to build:** Yang tampil di layar benar-benar hasil dari pengiriman terakhir, dengan durasi sebenarnya. Variabel yang salah ketik ketahuan sebelum request keluar.

**Wireframe:** layar 11, 12 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [01: Pemeriksaan kode hijau lagi](01-quality-gate-hijau.md)

**Status:** ready-for-agent

- [ ] Durasi dihitung dari mulai kirim sampai body selesai dibaca, lalu tampil di TUI dan CLI
- [ ] `{{variabel}}` yang tidak ada di environment aktif, atau dipakai tanpa environment, menghasilkan error yang menyebut nama variabelnya, dan request tidak dikirim
- [ ] Aturan itu berlaku untuk URL, header, dan body; test lama yang mengharapkan placeholder dibiarkan utuh ikut disesuaikan
- [ ] Mengirim dua kali berturut-turut selalu menampilkan hasil pengiriman kedua, walaupun yang pertama selesai belakangan
- [ ] `Esc` berhenti menunggu request yang sedang berjalan, dan hasilnya diabaikan kalau tetap datang
- [ ] Body yang gagal dibaca tampil sebagai error, bukan sebagai isi response
