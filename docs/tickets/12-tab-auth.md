# 12: Tab Auth Basic dan Bearer

**What to build:** Pengguna mengirim request dengan Basic atau Bearer auth tanpa menulis header Authorization sendiri.

**Wireframe:** layar 4 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [09: Simpan, request baru, dan editan yang aman](09-simpan-dan-request-baru.md)

**Status:** ready-for-agent

- [ ] Jenis auth bisa dipilih: tanpa auth, Basic (user dan sandi), atau Bearer (token)
- [ ] Header Authorization yang terkirim benar untuk Basic dan Bearer
- [ ] `{{variabel}}` berlaku di semua isian auth
- [ ] Kalau header Authorization juga ditulis manual di tab Headers, hanya satu yang terkirim, dan pengguna diberi tahu yang mana
- [ ] Auth ikut tersimpan, dipakai juga oleh `zap run`, dan file koleksi lama tanpa auth tetap terbaca
- [ ] Layar menyarankan menyimpan rahasia di environment
