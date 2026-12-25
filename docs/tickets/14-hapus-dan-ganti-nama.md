# 14: Hapus dan ganti nama request

**What to build:** Pengguna merapikan koleksinya langsung dari Collection.

**Wireframe:** layar 8, 10 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [09: Simpan, request baru, dan editan yang aman](09-simpan-dan-request-baru.md)

**Status:** done

- [x] `d` meminta konfirmasi yang menyebut nama request; hanya `y` yang menghapus, Enter tidak
- [x] `r` mengganti nama tanpa meninggalkan salinan lama; nama kosong atau milik request lain ditolak
- [x] Setelah menghapus, pilihan tetap di item yang ada, termasuk saat menghapus item terakhir atau satu-satunya
- [x] Menghapus request yang sedang dibuka tidak membuang isinya dari layar; isinya menjadi request tanpa nama yang belum disimpan
- [x] Mengganti nama request yang sedang diedit tidak menghilangkan editannya
- [x] Kalau penyimpanan gagal, Collection tetap sama dengan isi file dan pesannya tampil
