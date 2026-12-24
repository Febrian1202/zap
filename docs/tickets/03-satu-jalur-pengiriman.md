# 03: Satu jalur dari request tersimpan ke pengiriman

**What to build:** Request tersimpan berperilaku sama saat dijalankan dari CLI dan TUI. Ini prefactor supaya form request baru tidak menambah salinan konversi yang ketiga.

**Blocked by:** [01: Pemeriksaan kode hijau lagi](01-quality-gate-hijau.md)

**Status:** ready-for-agent

- [ ] Method HTTP didefinisikan di `core`, dan `core` tidak mengimpor apa pun dari CLI atau UI
- [ ] Konversi request tersimpan menjadi request siap kirim hanya ada di satu tempat, dipakai CLI dan TUI
- [ ] Method yang tidak dikenal menghasilkan error di CLI dan TUI, tidak dikirim sebagai GET
- [ ] File koleksi yang sudah ada tetap terbaca tanpa perubahan
- [ ] Ada test untuk semua method yang didukung dan satu method yang tidak dikenal
