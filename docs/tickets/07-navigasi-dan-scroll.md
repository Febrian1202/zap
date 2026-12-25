# 07: Navigasi list dan scroll nyaman

**What to build:** Koleksi yang panjang dan response yang besar bisa dijelajahi tanpa tersesat, dengan urutan yang sama setiap kali Zap dibuka.

**Wireframe:** layar 1, 5 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [06: Tata letak layar kerja](06-tata-letak-layar-kerja.md)

**Status:** done

- [x] Request tampil berurutan menurut nama, sama di setiap kali buka, di TUI dan `zap list`
- [x] Panah atas/bawah dan `j`/`k` bekerja sama di Collection dan Response
- [x] Collection yang lebih panjang dari layar ikut bergeser sehingga item terpilih selalu terlihat
- [x] Nama yang terlalu panjang dipotong tanpa menutupi method
- [x] Baris response yang panjang dibungkus, tidak terpotong
- [x] Scroll response berhenti di akhir isi, dan kembali ke atas saat response baru datang
- [x] Scroll response 1 MB tetap terasa langsung, tanpa jeda yang bertambah di bagian bawah
