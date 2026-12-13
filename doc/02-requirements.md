# 02 — Spesifikasi Kebutuhan (Requirements)

Dokumen ini mendefinisikan visi produk, daftar fitur untuk **MVP (v0.1)**, rencana pengembangan lanjutan (**v0.2+**), serta standar kualitas non-fungsional untuk **Commander**.

---

## 1. Visi & Filosofi Produk

**Commander** menghadirkan kembali efisiensi legendaris **Norton Commander 5.0** dalam bentuk aplikasi **Desktop GUI modern berbasis Rust**:
- **Keyboard-first**: Seluruh alur kerja — berpindah panel, memilih puluhan file, menyalin, memindah, mengganti drive, melihat isi file, hingga membuat folder — dapat dilakukan tanpa menyentuh mouse.
- **Dual-pane autentik**: Dua panel sejajar (kiri & kanan) yang saling menjadi pasangan *source* dan *destination* secara alami untuk operasi Copy (`F5`) dan Move (`F6`).
- **Tampilan retro yang tajam & fungsional**: Palet biru navy, cyan, dan kuning klasik dengan font monospace yang tajam, kontras tinggi, bebas distraksi visual, dan padat informasi.
- **Aman untuk pemakaian harian di Windows**: Hapus file default masuk ke **Recycle Bin**, konfirmasi eksplisit untuk overwrite/delete, dan operasi file berat berjalan di background tanpa membekukan UI.

---

## 2. Ruang Lingkup Fitur MVP (v0.1)

### 2.1 Dual-Pane File Browser
- Menampilkan dua panel independen (Left Pane & Right Pane), masing-masing memiliki:
  - Header path aktif (penanda visual jelas antara panel aktif vs non-aktif).
  - Daftar kolom: **Name**, **Size** (rata kanan, `<DIR>` atau `UP--DIR` untuk folder), **Modified** (`YYYY-MM-DD HH:MM`).
  - Baris `..` (`UP--DIR`) di paling atas untuk naik ke parent directory (kecuali di root drive seperti `C:\`).
  - Footer panel: detail item di bawah kursor, atau ringkasan jumlah & total ukuran file yang sedang dipilih (`X files, Y MB selected`), serta info kapasitas drive (*free space*).
- `Tab` memindahkan fokus antar panel secara instan.
- `Ctrl+U` menukar posisi path panel kiri dan kanan (*Swap Panels*).
- `Ctrl+R` menyegarkan (*refresh*) isi panel aktif.
- `Alt+S` (atau `Ctrl+=`) menyamakan direktori panel tujuan dengan panel aktif.

### 2.2 Navigasi & Drive Switcher (Windows)
- Navigasi kursor penuh via keyboard: `Up`, `Down`, `Home`, `End`, `PageUp`, `PageDown`.
- `Enter` pada folder → masuk ke folder tersebut; saat keluar dari subfolder (`..` atau `Backspace`), kursor otomatis menyorot kembali folder yang baru saja ditinggalkan.
- `Enter` pada file → membuka file dengan aplikasi default Windows (misalnya PDF, gambar, dokumen, executable).
- **Drive Selector (`Alt+F1` untuk panel kiri, `Alt+F2` untuk panel kanan)**:
  - Menampilkan daftar seluruh drive aktif di Windows (`C:`, `D:`, `E:`, dll.) beserta label volume dan kapasitas bebas (jika tersedia).
  - Pilih drive dengan panah + `Enter` atau tekan langsung huruf drive (`c`, `d`, dst.).
- **Quick Filter / Quick Search (`Ctrl+S` atau ketik langsung saat mode quick-search aktif)**:
  - Melompat ke atau menyaring item berdasarkan potongan nama file secara real-time, `Esc` untuk membatalkan.

### 2.3 Seleksi Multi-File
- `Insert` atau `Space`: toggle seleksi item di bawah kursor lalu turun satu baris (perilaku klasik NC).
- `Numpad +` (atau `Ctrl+Shift+A` / dialog pattern): seleksi massal berdasarkan pola wildcard (contoh: `*.rs`, `*.jpg`, `*`).
- `Numpad -`: batalkan seleksi berdasarkan pola wildcard.
- `Numpad *`: balikkan seleksi (*invert selection*) untuk semua file di panel aktif.
- `Ctrl+A`: pilih semua file (tidak termasuk `..`).
- Item terpilih ditandai dengan warna **kuning terang (`#FFFF55`)** khas Norton Commander.

### 2.4 Sorting & Tampilan
- Urutkan daftar file berdasarkan:
  - **Name** (`Ctrl+F3`)
  - **Extension** (`Ctrl+F4`)
  - **Modified Time** (`Ctrl+F5`)
  - **Size** (`Ctrl+F6`)
  - **Unsorted** (`Ctrl+F7`)
- Direktori selalu dikelompokkan di atas file (dapat diatur di konfigurasi).
- Klik header kolom (atau tekan shortcut yang sama lagi) membalik arah urutan (Ascending ↔ Descending).
- Toggle tampilkan file tersembunyi/sistem (`Ctrl+H` atau `Ctrl+.`).

### 2.5 Operasi File Klasik (`F1–F10`)
- **`F1` Help**: Modal ringkasan seluruh shortcut keyboard.
- **`F2` User Menu / Quick Actions**: Menu cepat (Open Terminal here, Copy full path to clipboard, Create empty file, Calculate folder size, Swap panels, Toggle hidden files).
- **`F3` View (Built-in Viewer)**:
  - Menampilkan isi file teks (UTF-8 / fallback lossy) dengan scroll cepat, line numbers opsional, word-wrap toggle (`W`), dan pencarian teks sederhana (`F7` / `Ctrl+F`).
  - Untuk file biner atau sangat besar, menampilkan peringatan/potongan awal atau tampilan hex ringkas agar tidak menghabiskan RAM.
- **`F4` Edit**:
  - Membuka file terpilih di editor eksternal yang bisa dikonfigurasi (default: `notepad.exe`, bisa diganti ke `code`, `nvim`, dll.).
  - `Shift+F4`: buat file teks baru lalu langsung buka di editor.
- **`F5` Copy**:
  - Menyalin file/folder terpilih (atau item di bawah kursor jika tidak ada seleksi) dari panel aktif ke direktori panel seberang.
  - Menampilkan modal konfirmasi dengan input path tujuan yang dapat diedit (sehingga bisa sekaligus *copy & rename*).
  - Penanganan konflik file sudah ada: **Overwrite**, **Overwrite All**, **Skip**, **Skip All**, **Cancel**.
  - Operasi berjalan di **background thread** dengan modal progress bar (nama file aktif, progres byte/file, tombol **Cancel**).
- **`F6` Move / Rename**:
  - Memindah item ke panel seberang, atau rename langsung di tempat jika user mengganti nama saja di dialog.
  - `Shift+F6`: Rename cepat langsung di folder saat ini (inline/modal dengan nama lama sudah terisi).
  - Mendukung move lintas drive (copy + verify + delete source otomatis saat `fs::rename` gagal lintas volume).
- **`F7` MkDir**:
  - Membuat folder baru (mendukung nested path seperti `a/b/c`). Setelah dibuat, panel refresh dan kursor langsung menyorot folder baru tersebut.
- **`F8` Delete**:
  - Default: memindahkan item ke **Windows Recycle Bin** (via crate `trash`) setelah dialog konfirmasi merah khas NC.
  - `Shift+F8`: **Permanent Delete** (hapus permanen dari disk) dengan peringatan ekstra jelas.
- **`F9` Pull-down Menu**:
  - Membuka fokus ke menu bar atas (`Left`, `Files`, `Commands`, `Options`, `Right`) yang bisa dinavigasi dengan panah.
- **`F10` Quit**:
  - Keluar dari aplikasi (dengan konfirmasi singkat jika ada operasi file berjalan, atau opsi konfirmasi keluar khas NC).

### 2.6 Command Line Bar Bawah
- Di atas function key bar (`F1–F10`) terdapat prompt mini ala Norton Commander (`D:\project\ongoing\commander>`).
- Mengetik perintah lalu `Enter` akan mengeksekusinya di direktori panel aktif (misalnya `cmd /C ...` atau membuka PowerShell interaktif di folder aktif).
- `Ctrl+Enter` menyisipkan nama file yang sedang disorot ke command line.

### 2.7 Dukungan Mouse (Pelengkap)
- Klik satu kali: memilih fokus panel & memindahkan kursor ke baris tersebut.
- Klik ganda (*double-click*): masuk folder atau membuka file (sama seperti `Enter`).
- Klik kanan: toggle seleksi (opsional) atau context menu ringan.
- Klik tombol `1Help` .. `10Quit` di bar bawah: menjalankan aksi F-key terkait.

---

## 3. Fitur Tahap Lanjutan (v0.2+ — Di Luar MVP Awal)

Fitur berikut dirancang agar arsitektur sudah siap menerimanya, namun diimplementasikan setelah MVP stabil:
1. **Virtual Archive Browsing**: Masuk ke dalam file `.zip` / `.tar.gz` layaknya folder biasa dan menyalin isinya ke panel seberang.
2. **Hex Viewer lengkap di `F3`**: Toggle Text ↔ Hex (`F4` di dalam viewer).
3. **Directory Hotlist / Bookmarks (`Ctrl+D`)**: Simpan dan lompat cepat ke folder favorit.
4. **Compare Directories (`Shift+F2`)**: Menandai file yang berbeda/lebih baru antar panel kiri dan kanan.
5. **Recursive File Search (`Alt+F7`)**: Cari file berdasarkan nama/glob atau isi teks di seluruh subfolder, lalu lompat ke lokasi hasil (*Feed to listbox*).
6. **Multi-Tab per Panel (`Ctrl+T`, `Ctrl+W`)**: Beberapa tab direktori di masing-masing sisi.
7. **Bulk Rename Tool**: Ganti nama banyak file sekaligus dengan pola/regex/counter.
8. **File System Watcher (`notify`)**: Auto-refresh panel secara otomatis saat ada perubahan file dari luar aplikasi.
9. **Preset Tema Tambahan**: Tetap default Retro NC Biru, dengan opsi ganti tema di `config.toml` (misal NC Classic, Midnight Blue, Monochrome Green/Amber).

---

## 4. Kebutuhan Non-Fungsional

| Kategori | Target |
|---|---|
| **Startup Time** | < 150 ms pada cold/warm start standar Windows |
| **Responsivitas UI** | Tetap 60 FPS saat scrolling folder dengan **10.000+ file** (menggunakan virtualized table/list rendering) |
| **Non-blocking I/O** | Copy, Move, Delete, dan hitung ukuran folder besar berjalan di worker thread agar UI tidak freeze dan dapat dibatalkan kapan saja |
| **Keamanan Data** | `F8` selalu ke Recycle Bin secara default; tidak pernah menimpa file diam-diam tanpa persetujuan user |
| **Ketahanan Error Windows** | Menangani `Access Denied`, file sedang dikunci proses lain (*file in use*), symlink rusak, dan drive tidak siap (misal DVD/USB kosong) secara anggun melalui dialog error tanpa crash |
| **Ukuran Binary** | Target < 10–15 MB (release build dengan LTO & strip) |
| **Konfigurasi Persisten** | Menyimpan path terakhir kedua panel, ukuran/posisi window, preferensi sort, editor default, dan opsi hidden files dalam file `config.toml` |
