# Rencana Ekstensi: QoL, Clipboard, dan Tabbed Response (Fase 6)

Fase ini berfokus pada fitur-fitur "Quality of Life" (QoL) yang menyempurnakan interaksi pengguna dengan TUI, merapikan presentasi data, dan memberikan jalan keluar untuk batasan teknis terminal klasik.

---

## 1. Tabbed Response Container (Pemisahan Konten Response)

**Masalah:** Saat ini data HTTP Status, Durasi, dan Body digabung dalam satu widget `Paragraph` di panel kanan, membuatnya terlihat padat dan menyulitkan pembacaan jika kita ingin menambahkan informasi Headers atau Cookies.
**Solusi:** Merombak panel kanan menjadi struktur Tab, sementara indikator status dan durasi dipindahkan ke *border title* panel.

### Desain Layout (Opsi A)
Panel kanan tetap menggunakan **satu garis pinggir (*border*) besar** yang menampung semuanya agar visual tetap bersih.
- **Header Border:** Menampilkan judul panel beserta status kode dan durasi (misal: ` Details / Response (2) | Status: 200 OK | 145ms `).
- **Sub-widget Atas:** Menampilkan komponen `Tabs` (misal: `[Body] [Headers]`).
- **Sub-widget Bawah:** Menampilkan widget `Paragraph` dengan teks yang berubah-ubah (dinamis) tergantung dari tab yang sedang aktif.

### Aturan Keyboard (Keybinds)
Karena berpindah fokus *panel* sudah menggunakan `Tab` / `Kiri` / `Kanan`, kita akan menggunakan pintasan khusus saat pengguna sedang **fokus di panel Response**:
- `t`: Toggle (memutar) ke tab berikutnya secara siklik (Body -> Headers -> Body).
- `h` / `l` : Geser tab ke kiri / kanan (standar navigasi Vim).
- `Shift + Kiri` / `Shift + Kanan` : Geser tab ke kiri / kanan (alternatif).

### Tugas Teknis:
- [ ] **State (`App`):** Tambahkan enum `ResponseTab { Body, Headers }` dan logika pergantiannya (`next_response_tab`, `prev_response_tab`).
- [ ] **UI (`draw_ui`):** Implementasikan *nested layout* vertikal (1 baris untuk tab, sisanya untuk konten) menggunakan `Layout::split` pada `chunks[1]`.
- [ ] **UI (`draw_ui`):** Pindahkan teks `res.status` dan `res.duration` ke variabel *title* dari `Block` milik panel kanan.
- [ ] **Wiring (`event loop`):** Tambahkan deteksi tombol `t`, `h`, `l`, serta `Shift+Left/Right` pada cabang *match* saat `app.active_panel` adalah `Response`.

---

## 2. Copy to Clipboard (Zero-Dependency)

**Masalah:** Susah menyeleksi dan menyalin baris teks response (terutama JSON) menggunakan mouse karena elemen border TUI dan panel kiri ikut terseleksi.
**Solusi:** Menambahkan pintasan keyboard untuk menyalin teks respons (tab yang sedang aktif) langsung ke clipboard sistem operasi.

### Desain Implementasi: "Zero-Dependency Clipboard"
Sesuai dengan aturan "Anti Over-Engineering", kita akan meminimalkan penggunaan crate *clipboard* eksternal. Sebagai gantinya, kita akan memanfaatkan `std::process::Command` bawaan Rust untuk memanggil utilitas clipboard sistem operasi:

1. **Linux (X11):** Menggunakan `xclip` atau `xsel`.
2. **Linux (Wayland):** Menggunakan `wl-copy`.
3. **macOS:** Menggunakan `pbcopy`.
4. **Windows:** Menggunakan `clip`.

### Alur Kerja (Workflow)
1. Di Event Loop, tekan `c` (copy) ATAU `y` (yank) saat fokus berada di panel Response.
2. TUI memeriksa `active_response_tab` (Apakah user sedang melihat Body atau Headers?).
3. Ambil teks yang sesuai dari `app.active_response`.
4. Eksekusi utilitas clipboard sistem melalui `stdin` pipa (`Stdio::piped()`).
5. (Opsional): Ubah teks status di UI sesaat menjadi "Tersalin ke Clipboard!" sebagai *feedback*.

### Tugas Teknis:
- [ ] **Modul (`core/clipboard.rs`):** Buat fungsi utilitas `copy_to_clipboard(text: &str)` dengan deteksi *binary* OS yang aman (tidak *panic* jika program tidak ditemukan).
- [ ] **State (`App`):** (Opsional) Tambahkan status notifikasi kilat.
- [ ] **Wiring (`event loop`):** Pasang *keybind* `c` / `y` yang merespons terhadap data dari *tab* yang sedang aktif.

