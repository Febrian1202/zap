# 15: Terminal kecil dan batas kecepatan

**What to build:** Zap nyaman di terminal kecil, dan kemulusannya dibuktikan dengan angka terhadap batas di PRD.

**Wireframe:** layar 14, 15 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [07: Navigasi list dan scroll nyaman](07-navigasi-dan-scroll.md), [10: Tab Headers dan Query](10-tab-headers-dan-query.md), [11: Tab Body multi-baris](11-tab-body.md), [12: Tab Auth Basic dan Bearer](12-tab-auth.md), [13: Tab response dan salin ke clipboard](13-response-headers-dan-salin.md), [14: Hapus dan ganti nama request](14-hapus-dan-ganti-nama.md)

**Status:** ready-for-agent

- [ ] Di bawah 80x24, Collection disembunyikan dan hanya panel yang fokus tampil penuh; Collection tetap bisa dibuka lewat fokus
- [ ] Semua tab dan popup bisa dipakai di 60x15, dan di bawah itu tampil pesan bahwa terminal terlalu kecil
- [ ] Ada cara mengukur yang bisa diulang untuk waktu buka, respons tombol, scroll, dan memori, dijalankan pada build release
- [ ] Waktu buka dengan 100 request di bawah 50 ms
- [ ] Respons tombol p95 di bawah 5 ms, dan scroll response 1 MB p95 di bawah 16 ms
- [ ] Memori saat diam di bawah 20 MB
- [ ] Hasil pengukuran dicatat di tiket ini, termasuk yang tidak tercapai
