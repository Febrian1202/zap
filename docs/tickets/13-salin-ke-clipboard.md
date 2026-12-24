# 13: Salin response ke clipboard

**What to build:** Pengguna menyalin isi tab yang aktif dengan satu tombol, tanpa ikut menyalin garis panel. Tidak menambah crate clipboard, sesuai rencana Fase 6 di `docs/`.

**Blocked by:** [12: Tab Body dan Headers](12-tab-body-headers.md)

**Status:** ready-for-agent

- [ ] Saat fokus di panel response, `c` atau `y` menyalin isi lengkap tab aktif, termasuk bagian di luar layar
- [ ] Bekerja lewat alat bawaan sistem: `wl-copy` di Wayland, `xclip` atau `xsel` di X11, `pbcopy` di macOS, dan `clip` di Windows
- [ ] Pesan singkat muncul saat berhasil
- [ ] Kalau tidak ada alat clipboard, pesan menyebut alat yang perlu dipasang dan Zap tetap berjalan
- [ ] Menekan tombol salin sebelum ada response tidak mengubah isi clipboard
