# 13: Tab response dan salin ke clipboard

**What to build:** Pengguna melihat header response di tab terpisah, dan menyalin isi tab yang aktif dengan satu tombol tanpa ikut menyalin garis panel.

**Wireframe:** layar 5 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [07: Navigasi list dan scroll nyaman](07-navigasi-dan-scroll.md)

**Status:** ready-for-agent

- [ ] Panel Response punya tab Body dan Headers, dan berpindah tab mengembalikan scroll ke atas
- [ ] Header yang muncul lebih dari sekali, misalnya `Set-Cookie`, tampil semua di TUI dan CLI
- [ ] `y` menyalin isi lengkap tab aktif, termasuk bagian di luar layar, lalu menampilkan pesan singkat
- [ ] Bekerja lewat `wl-copy` di Wayland, `xclip` atau `xsel` di X11, `pbcopy` di macOS, dan `clip` di Windows, tanpa crate tambahan
- [ ] Kalau tidak ada alat clipboard, pesan menyebut alat yang perlu dipasang dan Zap tetap berjalan
- [ ] Menekan `y` sebelum ada response tidak mengubah isi clipboard
