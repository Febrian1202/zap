# 05: Terminal aman dan status bar

**What to build:** Terminal selalu kembali normal setelah Zap ditutup, termasuk saat crash. Environment aktif dan tombol yang tersedia selalu terbaca di baris bawah layar.

**Blocked by:** [01: Pemeriksaan kode hijau lagi](01-quality-gate-hijau.md)

**Status:** ready-for-agent

- [ ] Terminal pulih saat keluar normal, saat ada error, dan saat panic
- [ ] Popup environment berada di tengah layar secara horizontal dan vertikal
- [ ] Status bar di bawah menampilkan environment aktif dan petunjuk tombol sesuai mode atau panel yang aktif
- [ ] Nama environment aktif terbaca utuh di terminal selebar 80 kolom untuk nama sampai 20 karakter
- [ ] Tampilan tetap bisa dipakai di terminal 60x15
