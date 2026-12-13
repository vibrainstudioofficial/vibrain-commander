# 05 — Rencana Pengembangan (Development Plan) & Pengujian

Dokumen ini merinci tahapan implementasi **Commander** secara inkremental sehingga di setiap milestone aplikasi selalu bisa dicompile, dijalankan, dan langsung diuji secara nyata di Windows.

---

## 1. Roadmap Milestone

### Milestone 0 — Setup Environment & Kerangka Window Retro
**Tujuan:** Memastikan toolchain Rust bekerja dan jendela GUI `eframe` tampil dengan gaya dasar Norton Commander.
- [ ] Install Visual Studio Build Tools & Rust (`rustup`) mengikuti [01-setup-windows.md](./01-setup-windows.md).
- [ ] Inisialisasi proyek Cargo (`Cargo.toml`) dengan `eframe`, `egui`, `egui_extras`.
- [ ] Implementasi `src/theme.rs` (palet warna Retro NC, font monospace tajam, `rounding = 0.0`).
- [ ] Tampilkan skeleton layar utama: Menu Bar atas, dua kotak panel biru sejajar dengan double-border, Command Line bawah, dan Function Key Bar (`1Help` .. `10Quit`).
- **Kriteria selesai:** `cargo run` membuka window retro NC bersih, `F10` menutup aplikasi dengan rapi.

### Milestone 1 — Dual-Pane Browsing, Virtual Table & Drive Switcher
**Tujuan:** Menjelajahi filesystem Windows secara cepat dan nyaman via keyboard.
- [ ] Implementasi `src/fs/entry.rs`, `src/fs/listing.rs`, dan `src/fs/drives.rs` (Win32 drive list, free space, atribut hidden/system).
- [ ] Implementasi `PaneState` dengan virtual scrolling (`egui_extras::TableBuilder`).
- [ ] Navigasi lengkap: `Tab`, `Up`/`Down`, `PageUp`/`PageDown`, `Home`/`End`, `Enter` (masuk folder / buka file via `open`), `Backspace`, `Ctrl+\`.
- [ ] Ingat posisi kursor folder sebelumnya saat naik ke parent (`..`).
- [ ] Sorting (`Ctrl+F3`..`Ctrl+F7` + klik header kolom) & toggle hidden files (`Ctrl+H`).
- [ ] Popup **Drive Picker** (`Alt+F1` / `Alt+F2`) lengkap dengan navigasi panah dan shortcut huruf drive.
- [ ] Swap panel (`Ctrl+U`), refresh (`Ctrl+R`), samakan panel (`Alt+S`).
- **Kriteria selesai:** Bisa berpindah antar drive `C:\` dan `D:\`, membuka folder berisi ribuan file tanpa lag, dan membuka file dengan aplikasi default Windows.

### Milestone 2 — Multi-Select, Quick Filter & Footer Detail
**Tujuan:** Mendukung pemilihan banyak file ala Norton Commander secara akurat.
- [ ] Toggle seleksi item dengan `Insert` / `Space` (warna kuning `#FFFF55` + kursor otomatis turun).
- [ ] Seleksi massal: `Numpad +` (wildcard add), `Numpad -` (wildcard remove), `Numpad *` (invert), `Ctrl+A` (select all).
- [ ] Mode **Quick Filter** (`Ctrl+S` atau `/`) dengan indikator bar filter di bagian bawah panel aktif, `Esc` untuk reset.
- [ ] Footer panel menampilkan detail file aktif atau ringkasan jumlah & total byte item terpilih + free space drive.
- **Kriteria selesai:** User dapat memfilter dan memilih puluhan file dengan kombinasi wildcard & `Insert` secara instan.

### Milestone 3 — Operasi File Inti (`F3–F8`) & Background Worker
**Tujuan:** Semua operasi manajemen file utama berjalan aman, interaktif, dan non-blocking.
- [ ] `F7` **MkDir**: dialog input, dukung nested directory, refresh & sorot folder baru.
- [ ] `F8` / `Shift+F8` **Delete**: dialog konfirmasi merah, hapus ke **Recycle Bin** (`trash`) secara default atau hapus permanen untuk `Shift+F8`.
- [ ] `F5` **Copy** & `F6` **Move/Rename** (`Shift+F6` inline/quick rename):
  - Background worker thread (`std::thread` + `mpsc`) dengan copy per-chunk agar progress bar byte-akurat & mendukung tombol **Cancel**.
  - Dialog resolusi konflik: `Overwrite`, `Overwrite All`, `Skip`, `Skip All`, `Cancel`.
  - Penanganan otomatis move lintas drive (`C:\` ↔ `D:\`).
- [ ] `F3` **Built-in File Viewer**: baca file teks dengan aman (batas chunk/streaming), word-wrap toggle, pencarian teks.
- [ ] `F4` / `Shift+F4` **External Editor**: buka/buat file di editor sesuai `config.toml` (default `notepad.exe`).
- **Kriteria selesai:** Copy/Move folder besar menampilkan progress bar halus tanpa membuat UI hang, bisa dibatalkan di tengah jalan, dan `F8` memindahkan file ke Recycle Bin Windows.

### Milestone 4 — Command Line, User Menu, Config & Polish
**Tujuan:** Melengkapi pengalaman Norton Commander yang utuh dan siap pakai harian.
- [ ] **Mini Command Line** di atas F-key bar: jalankan command di direktori panel aktif, riwayat perintah (`Alt+Up`/`Alt+Down`), `Ctrl+Enter` sisip nama file.
- [ ] `F1` **Help Modal** & `F2` **User Menu** (Open Terminal here, Copy full path, Create empty file, Hitung ukuran folder aktif).
- [ ] `F9` **Pull-down Menu Bar** fungsional via keyboard & mouse.
- [ ] **Konfigurasi Persisten (`config.toml`)**: simpan & muat ulang path terakhir kedua panel, ukuran window, editor default, opsi hidden files, dan konfirmasi keluar.
- [ ] Penanganan edge-case Windows (folder protected, permission denied, drive belum siap, path panjang) + optimasi release binary.
- **Kriteria selesai:** Aplikasi siap dikemas sebagai single binary `commander.exe` untuk pemakaian sehari-hari.

---

## 2. Strategi Pengujian (Testing)

### 2.1 Automated Tests (`cargo test`)
Karena logika filesystem dan state dipisahkan dari UI (`egui`), pengujian otomatis berfokus pada:
- **Unit test `src/fs/listing.rs`**: sorting (Name, Ext, Size, Modified, Asc/Desc), grouping direktori di atas file, filtering hidden files & quick filter.
- **Unit test `src/fs/ops.rs`** (menggunakan `tempfile::TempDir`):
  - Copy file tunggal & direktori bersarang (nested).
  - Resolusi konflik (`Overwrite` vs `Skip`).
  - Pembatalan di tengah operasi via `cancel_flag`.
  - Rename & Move (termasuk fallback copy+delete).
  - MkDir normal & nested (`a/b/c`).
- **Unit test `src/state/pane.rs`**: pergerakan kursor, batas indeks pada folder kosong, toggle seleksi (`Insert`), invert selection (`*`), wildcard match (`*.rs`).

### 2.2 Checklist QA Manual di Windows
Sebelum merilis setiap milestone:
- [ ] Navigasi penuh tanpa mouse (dari buka aplikasi hingga copy/move/delete/quit).
- [ ] Buka folder besar (mis. `C:\Windows\System32` dengan ribuan file) — pastikan scrolling tetap halus.
- [ ] Copy/Move file lintas drive (mis. `C:\` ↔ `D:\`) dan uji tombol **Cancel** di tengah proses.
- [ ] Uji akses folder terproteksi (mis. `C:\System Volume Information`) — pastikan muncul error rapi, tidak crash.
- [ ] Uji `F8` memastikan file benar-benar masuk ke Windows Recycle Bin dan bisa di-restore.
- [ ] Tutup dan buka kembali aplikasi — pastikan path terakhir kedua panel & konfigurasi tersimpan.

---

## 3. Profil Build Release (`Cargo.toml`)

Untuk menghasilkan binary `.exe` tunggal yang kecil dan cepat saat siap dipakai harian:

```toml
[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
strip = true
```

Perintah build:

```powershell
cargo build --release
```

Output executable akan berada di:
`d:\project\ongoing\commander\target\release\commander.exe`
