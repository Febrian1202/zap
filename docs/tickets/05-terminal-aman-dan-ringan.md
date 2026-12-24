# 05: Terminal aman dan ringan

**What to build:** Terminal selalu kembali normal setelah Zap ditutup, termasuk saat crash. Zap yang sedang diam tidak bekerja sama sekali.

**Blocked by:** [01: Pemeriksaan kode hijau lagi](01-quality-gate-hijau.md)

**Status:** ready-for-agent

- [ ] Terminal pulih saat keluar normal, saat ada error, dan saat panic
- [ ] Layar hanya digambar ulang setelah ada input, hasil request, perubahan ukuran terminal, atau waktu tunggu yang sedang ditampilkan
- [ ] Zap yang dibiarkan diam 2 detik tidak menulis apa pun ke terminal
- [ ] Mengubah ukuran terminal langsung menyesuaikan tampilan
