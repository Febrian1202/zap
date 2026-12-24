# 09: Edit dan hapus request dari TUI

**What to build:** Pengguna memperbaiki atau membuang request tersimpan langsung dari list. Edit memakai form yang sama dengan request baru.

**Blocked by:** [08: Header dan body di form](08-form-header-dan-body.md)

**Status:** ready-for-agent

- [ ] Edit membuka form yang sudah terisi nama, method, URL, header, dan body request terpilih
- [ ] Membatalkan edit tidak mengubah apa pun
- [ ] Nama bisa diganti tanpa meninggalkan salinan lama; mengganti ke nama milik request lain ditolak
- [ ] Hapus meminta konfirmasi yang menyebut nama request, dan hanya menghapus request itu
- [ ] Setelah menghapus, pilihan tetap di item yang ada, termasuk saat menghapus item terakhir atau satu-satunya
- [ ] Kalau penyimpanan gagal, list di layar tetap sama dengan isi file dan pesannya tampil
