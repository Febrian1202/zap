# 08: Header dan body di form

**What to build:** Request POST dengan header dan body JSON bisa dibuat penuh dari TUI, tanpa perlu perintah `zap req`.

**Blocked by:** [07: Buat request baru dari TUI](07-form-request-baru.md)

**Status:** ready-for-agent

- [ ] Pengguna bisa menambah lebih dari satu header dan menghapusnya
- [ ] Header yang tidak berformat `Nama: nilai` ditolak dengan pesan sebelum disimpan
- [ ] Body opsional dan cukup satu baris teks; body kosong disimpan sebagai tanpa body
- [ ] `{{variabel}}` di header dan body diganti nilai environment aktif saat dikirim
- [ ] Request POST dengan header dan body JSON yang dibuat dari form sampai ke server sesuai isian
