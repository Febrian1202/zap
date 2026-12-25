# 15: Terminal kecil dan batas kecepatan

**What to build:** Zap nyaman di terminal kecil, dan kemulusannya dibuktikan dengan angka terhadap batas di PRD.

**Wireframe:** layar 14, 15 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [07: Navigasi list dan scroll nyaman](07-navigasi-dan-scroll.md), [10: Tab Headers dan Query](10-tab-headers-dan-query.md), [11: Tab Body multi-baris](11-tab-body.md), [12: Tab Auth Basic dan Bearer](12-tab-auth.md), [13: Tab response dan salin ke clipboard](13-response-headers-dan-salin.md), [14: Hapus dan ganti nama request](14-hapus-dan-ganti-nama.md)

**Status:** done

- [x] Di bawah 80x24, Collection disembunyikan dan hanya panel yang fokus tampil penuh; Collection tetap bisa dibuka lewat fokus
- [x] Semua tab dan popup bisa dipakai di 60x15, dan di bawah itu tampil pesan bahwa terminal terlalu kecil
- [x] Ada cara mengukur yang bisa diulang untuk waktu buka, respons tombol, scroll, dan memori, dijalankan pada build release
- [x] Waktu buka dengan 100 request di bawah 50 ms
- [x] Respons tombol p95 di bawah 5 ms, dan scroll response 1 MB p95 di bawah 16 ms
- [x] Memori saat diam di bawah 20 MB
- [x] Hasil pengukuran dicatat di tiket ini, termasuk yang tidak tercapai

## Hasil pengukuran

2026-12-26, build release, AMD Ryzen 5 6600H, Fedora 44, terminal semu 130x38. Semua batas tercapai.

| Ukuran | Hasil | Batas |
|---|---|---|
| Waktu buka, 100 request (median) | 7.2 ms | di bawah 50 ms |
| Waktu buka, 100 request (terlama) | 8.2 ms | di bawah 50 ms |
| Mengetik di URL dan body (p95) | 1.5 ms | di bawah 5 ms |
| Pindah fokus (p95) | 1.4 ms | di bawah 5 ms |
| Scroll response 1 MB (p95) | 1.4 ms | di bawah 16 ms |
| Memori saat diam (terbesar) | 6.3 MB | di bawah 20 MB |
| Memori setelah response 1 MB | 12.2 MB | tidak ada |

Ukur ulang dengan `python3 scripts/measure.py`, sekitar 10 detik. Yang diukur adalah waktu sampai Zap selesai mengirim gambar ke terminal, jadi waktu terminal menampilkannya tidak termasuk. Waktu buka diukur saat binary sudah ada di cache disk.
