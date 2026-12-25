# 12: Tab Auth Basic dan Bearer

**What to build:** Pengguna mengirim request dengan Basic atau Bearer auth tanpa menulis header Authorization sendiri.

**Wireframe:** layar 4 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [09: Simpan, request baru, dan editan yang aman](09-simpan-dan-request-baru.md)

**Status:** done

- [x] Jenis auth bisa dipilih: tanpa auth, Basic (user dan sandi), atau Bearer (token)
- [x] Header Authorization yang terkirim benar untuk Basic dan Bearer
- [x] `{{variabel}}` berlaku di semua isian auth
- [x] Kalau header Authorization juga ditulis manual di tab Headers, hanya satu yang terkirim, dan pengguna diberi tahu yang mana
- [x] Auth ikut tersimpan, dipakai juga oleh `zap run`, dan file koleksi lama tanpa auth tetap terbaca
- [x] Layar menyarankan menyimpan rahasia di environment
