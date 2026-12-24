# 10: Tab Headers dan Query

**What to build:** Pengguna menambah, mengubah, dan menghapus header serta parameter query dalam bentuk daftar nama dan nilai.

**Wireframe:** layar 3 di [`docs/wireframes/zap-layar-kerja.png`](../wireframes/zap-layar-kerja.png)

**Blocked by:** [09: Simpan, request baru, dan editan yang aman](09-simpan-dan-request-baru.md)

**Status:** ready-for-agent

- [ ] Baris bisa ditambah lewat baris kosong terakhir, diedit, dan dihapus dengan `Ctrl+D`
- [ ] Enter pindah dari nama ke nilai, lalu ke baris berikutnya
- [ ] Nama yang sama boleh muncul lebih dari sekali, dan semuanya terkirim
- [ ] Baris dengan nilai tapi tanpa nama ditolak dengan pesan saat dikirim
- [ ] Query digabungkan dengan benar ke URL yang sudah punya query sendiri, dan karakter khusus di-encode
- [ ] `{{variabel}}` berlaku di header dan query
- [ ] Query ikut tersimpan, dipakai juga oleh `zap run`, dan file koleksi lama tanpa query tetap terbaca
