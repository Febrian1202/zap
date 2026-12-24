# 04: Hasil request bisa dipercaya

**What to build:** Yang tampil di layar benar-benar hasil dari request terakhir yang dikirim, dengan durasi sebenarnya. Variabel yang salah ketik ketahuan sebelum request keluar.

**Blocked by:** [01: Pemeriksaan kode hijau lagi](01-quality-gate-hijau.md)

**Status:** ready-for-agent

- [ ] Durasi dihitung dari mulai kirim sampai body selesai dibaca, lalu tampil di TUI dan CLI
- [ ] `{{variabel}}` yang tidak ada di environment aktif, atau dipakai tanpa environment, menghasilkan error yang menyebut nama variabelnya, dan request tidak dikirim
- [ ] Aturan itu berlaku untuk URL, header, dan body; test lama yang mengharapkan placeholder dibiarkan utuh ikut disesuaikan
- [ ] Menekan Enter berkali-kali tidak membuat response lama menggantikan response yang lebih baru
- [ ] Body yang gagal dibaca tampil sebagai error, bukan sebagai isi response
