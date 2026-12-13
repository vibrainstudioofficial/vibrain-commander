# 03 — Arsitektur Teknis (Rust + `egui`/`eframe`)

Dokumen ini menjelaskan arsitektur perangkat lunak **Commander**, pemilihan crates, struktur direktori kode sumber, model state, alur kerja asynchronous untuk operasi file, serta detail integrasi Windows.

---

## 1. Tech Stack & Dependencies (`Cargo.toml`)

Semua dependency dipilih agar ringan, 100% Rust (atau binding OS minimal), dan mudah dicompile di Windows MSVC:

| Crate | Kegunaan | Catatan |
|---|---|---|
| `eframe` | Entry point aplikasi desktop native (`winit` + `glow` OpenGL) | Menyediakan window, event loop, dan `egui` context |
| `egui` | Immediate-mode GUI library | Sangat cocok untuk rendering kustom gaya retro NC dan kontrol fokus keyboard |
| `egui_extras` | `TableBuilder` dengan *virtual row rendering* | Kunci agar folder dengan 10.000+ file tetap 60 FPS |
| `trash` | Hapus file ke Windows Recycle Bin secara native | Lebih aman daripada `std::fs::remove_*` |
| `open` | Membuka file dengan aplikasi default OS (`ShellExecuteW`) | Digunakan saat menekan `Enter` pada file |
| `chrono` | Format tanggal & waktu modifikasi file (`YYYY-MM-DD HH:MM`) | Ringan & akurat mengikuti timezone lokal |
| `walkdir` | Traversal rekursif direktori | Untuk menghitung total file/byte sebelum Copy/Move/Delete & hitung ukuran folder |
| `glob-match` | Pencocokan pola wildcard (`*.rs`, `img_*.png`) | Untuk fitur seleksi massal `Numpad +` / `Numpad -` |
| `serde` + `toml` | Serialisasi/deserialisasi `config.toml` | Menyimpan pengaturan & session terakhir |
| `directories` | Menentukan path AppData/Config standar Windows (`%APPDATA%\commander\`) | Cross-platform ready |
| `arboard` | Akses clipboard OS | Untuk fitur *Copy full path* di menu `F2` / shortcut |
| `windows-sys` *(hanya target Windows)* | Akses Win32 API ringan (`GetLogicalDrives`, `GetDiskFreeSpaceExW`, `GetVolumeInformationW`, file attributes) | Cepat, tanpa overhead berat, hanya aktifkan feature minimal (`Win32_Storage_FileSystem`) |

> **Dev dependencies**: `tempfile` untuk unit & integration test operasi filesystem secara terisolasi.

---

## 2. Diagram Arsitektur & Aliran Data

`egui` bekerja dengan paradigma **Immediate Mode**: setiap frame, UI digambar ulang langsung dari `AppState`. Untuk menjaga kode bersih dan teruji, seluruh perubahan state dipusatkan melalui enum **`Action`**, sementara operasi I/O berat dijalankan di **background worker thread**.

```mermaid
flowchart TD
    Input["Keyboard & Mouse Events\n(F1-F10, Tab, Arrows, Clicks)"] --> Keymap["keymap.rs\nTerjemahkan input -> Action"]
    Keymap --> Dispatch["CommanderApp::handle_action()"]
    
    Dispatch --> StateUpdate["Update State Langsung\n(Navigasi, Sort, Seleksi, Dialog)"]
    Dispatch --> SpawnJob["Spawn Background Job\n(Copy, Move, Delete, DirSize)"]
    
    SpawnJob --> Worker["Worker Thread\n(fs/ops.rs)"]
    Worker -- "mpsc::Sender<JobEvent>\n(Progress, Conflict, Done, Error)" --> Receiver["Channel Polling\ndi update() + ctx.request_repaint()"]
    Worker <-- "mpsc::Receiver<ConflictDecision>\n(Overwrite/Skip/Cancel)" --> Dispatch
    
    Receiver --> AppState["AppState\n(LeftPane, RightPane, ActiveModal, ActiveJob)"]
    StateUpdate --> AppState
    
    AppState --> UI["UI Renderer (ui/*)\nMenuBar + DualPane + CmdLine + FKeyBar + Modals"]
    UI --> Egui["eframe / egui\nRetro NC Theme Renderer"]
```

---

## 3. Struktur Direktori Kode Sumber

Struktur modular ini memisahkan **logika filesystem**, **state aplikasi**, dan **rendering UI**, sehingga unit test bisa dijalankan tanpa perlu membuka window GUI.

```text
d:\project\ongoing\commander\
├── Cargo.toml
├── Cargo.lock
├── doc/                          # Dokumentasi proyek
│   ├── README.md
│   ├── 01-setup-windows.md
│   ├── 02-requirements.md
│   ├── 03-architecture.md
│   ├── 04-ui-and-keybindings.md
│   └── 05-development-plan.md
├── assets/                       # (Opsional) Ikon .ico & font monospace bundled
└── src/
    ├── main.rs                   # Entry point: inisialisasi eframe, window icon, config
    ├── app.rs                    # CommanderApp (impl eframe::App), dispatch Action & polling job
    ├── action.rs                 # Enum Action (MoveCursor, SwitchPane, OpenCopyDialog, dll.)
    ├── config.rs                 # Load/save config.toml (editor, theme, last dirs, hidden files)
    ├── theme.rs                  # Definisi palet warna Retro NC & konfigurasi egui::Visuals/Fonts
    ├── keymap.rs                 # Mapping keyboard global & konteks modal -> Action
    ├── state/
    │   ├── mod.rs
    │   ├── pane.rs               # PaneState: path, entries, cursor, selection, sort, filter
    │   ├── modal.rs              # ActiveModal: Copy, Move, MkDir, Delete, DriveSelect, Viewer, Help, Error
    │   └── job.rs                # JobProgress, JobEvent, ConflictPrompt, ConflictDecision
    ├── fs/
    │   ├── mod.rs
    │   ├── entry.rs              # FileEntry metadata (nama, ukuran, mtime, is_dir, is_hidden, ext)
    │   ├── listing.rs            # Baca isi folder, sorting, filtering
    │   ├── drives.rs             # Enumerasi drive Windows (C:\, D:\), label volume, free space
    │   ├── ops.rs                # Implementasi Copy, Move, Rename, MkDir, Delete (Recycle/Permanent)
    │   └── viewer.rs             # Pembaca file aman untuk F3 Viewer (teks/hex, batas memori)
    └── ui/
        ├── mod.rs
        ├── menubar.rs            # Menu bar atas (Left, Files, Commands, Options, Right)
        ├── pane_view.rs          # Rendering satu panel NC (border double-line, tabel virtual, footer)
        ├── cmdline.rs            # Prompt command line mini di atas F-key bar
        ├── fkey_bar.rs           # Bar tombol F1..F10 ikonik di paling bawah
        └── modals/
            ├── mod.rs
            ├── file_ops.rs       # Dialog Copy, Move/Rename, MkDir, Delete, Conflict
            ├── progress.rs       # Dialog progress operasi background + tombol Cancel
            ├── drive_picker.rs   # Popup pemilih drive (Alt+F1 / Alt+F2)
            ├── viewer_modal.rs   # Modal F3 File Viewer (search, wrap, scroll)
            ├── user_menu.rs      # Modal F2 Quick Actions & F1 Help
            └── select_pattern.rs # Modal Numpad +/- wildcard selection
```

---

## 4. Model State Inti

### 4.1 `PaneState` (`src/state/pane.rs`)
Setiap panel (kiri dan kanan) adalah instance independen dari `PaneState`:

```rust
pub struct PaneState {
    pub current_dir: PathBuf,
    pub entries: Vec<FileEntry>,       // Daftar lengkap dari disk
    pub visible_indices: Vec<usize>,   // Indeks setelah filter & sort (untuk virtual table)
    pub cursor: usize,                 // Indeks pada visible_indices
    pub selected: HashSet<PathBuf>,    // Path item yang ditandai (warna kuning)
    pub sort_by: SortKey,              // Name | Extension | Modified | Size | Unsorted
    pub sort_asc: bool,
    pub show_hidden: bool,
    pub quick_filter: Option<String>,  // Mode filter cepat
    pub free_space_bytes: Option<u64>, // Kapasitas kosong drive aktif
    pub total_space_bytes: Option<u64>,
    pub scroll_to_cursor: bool,        // Flag satu-frame untuk auto-scroll mengikuti kursor
    pub last_error: Option<String>,
}
```

**Kenapa pakai `visible_indices`?**
- Saat user mengetik filter cepat atau mengubah urutan sort, kita tidak perlu membaca ulang disk (`std::fs::read_dir`) — cukup filter & sort indeks di memori, hasilnya instan.

### 4.2 `ActiveModal` (`src/state/modal.rs`)
Hanya satu modal aktif pada satu waktu (atau overlay konfirmasi konflik di atas progress dialog). Selama `ActiveModal::None` tidak aktif, seluruh input keyboard diarahkan secara eksklusif ke modal tersebut sehingga shortcut panel utama tidak ikut terpicu secara tidak sengaja.

```rust
pub enum ActiveModal {
    None,
    Help,
    UserMenu { cursor: usize },
    DrivePicker { side: PaneSide, drives: Vec<DriveInfo>, cursor: usize },
    MkDir { input: String },
    Copy { sources: Vec<PathBuf>, dest_input: String },
    Move { sources: Vec<PathBuf>, dest_input: String },
    Rename { source: PathBuf, new_name: String },
    Delete { targets: Vec<PathBuf>, permanent: bool, confirm_button: usize },
    SelectPattern { add: bool, pattern: String },
    Viewer(ViewerState),
    Error { title: String, message: String },
    QuitConfirm,
}
```

---

## 5. Manajemen Operasi File Asynchronous (Background Worker)

Operasi seperti menyalin folder 5 GB atau menghapus ribuan file **tidak boleh** dijalankan di UI thread.

### Mekanisme Kerja
1. User mengonfirmasi dialog `Copy` / `Move` / `Delete`.
2. `CommanderApp` membuat pasangan channel:
   - `event_rx: mpsc::Receiver<JobEvent>` (worker → UI)
   - `control_tx: mpsc::Sender<JobControl>` (UI → worker, untuk *Cancel* atau jawaban *Conflict*)
   - `cancel_flag: Arc<AtomicBool>` untuk pembatalan cepat bahkan di tengah proses copy satu file besar (copy dilakukan dalam chunk 64 KB–256 KB, bukan `std::fs::copy` yang tidak bisa di-interrupt dan tidak melaporkan progres byte!).
3. Worker thread:
   - **Fase 1 (Scan)**: Menghitung `total_files` dan `total_bytes` via `walkdir`.
   - **Fase 2 (Execute)**: Memproses file satu per satu:
     - Jika file tujuan sudah ada dan belum ada kebijakan `OverwriteAll`/`SkipAll`, worker mengirim `JobEvent::Conflict { src, dst }` lalu menunggu jawaban dari `control_rx`.
     - Menyalin file per chunk (mis. 256 KB), mengupdate `copied_bytes`, dan mengirim `JobEvent::Progress(...)` (di-throttle tiap ~50 ms agar tidak membanjiri channel).
     - Memanggil `egui_ctx.request_repaint()` setiap mengirim event agar progress bar langsung tergambar meski mouse tidak bergerak!
   - **Fase 3 (Finish)**: Mengirim `JobEvent::Finished { summary }` → UI otomatis me-refresh kedua panel dan membersihkan seleksi jika berhasil.

### Cross-Drive Move di Windows
`std::fs::rename(src, dst)` di Windows gagal dengan error `ERROR_NOT_SAME_DEVICE` (OS error 17) bila memindah file dari `C:\` ke `D:\`.
Solusi di `src/fs/ops.rs`:
- Coba `std::fs::rename` terlebih dahulu (instan jika satu drive).
- Jika gagal karena lintas drive, otomatis fallback ke **Copy (dengan progress bar) → hapus source hanya setelah seluruh file berhasil disalin**.

---

## 6. Detail Khusus Integrasi Windows

1. **Enumerasi Drive (`src/fs/drives.rs`)**:
   - Menggunakan Win32 `GetLogicalDrives()` untuk mendapatkan bitmask huruf drive `A`–`Z` secara cepat tanpa blocking.
   - Menggunakan `GetVolumeInformationW` (label drive) dan `GetDiskFreeSpaceExW` (free/total space) untuk masing-masing drive yang siap.
2. **Atribut File Hidden & System**:
   - Di Windows, file tersembunyi tidak hanya yang diawali titik (`.git`), melainkan menggunakan atribut `FILE_ATTRIBUTE_HIDDEN (0x2)` dan `FILE_ATTRIBUTE_SYSTEM (0x4)` via `std::os::windows::fs::MetadataExt::file_attributes()`.
   - Kita akan mengecek keduanya (atribut Win32 **dan** prefix `.` opsional) agar konsisten dengan perilaku Windows maupun developer files.
3. **Membuka File & Terminal**:
   - `Enter` pada file: `open::that_detached(&path)` agar aplikasi yang dibuka tidak menahan proses Commander.
   - Buka terminal di folder aktif (`F2` → Open Terminal): mencoba `wt.exe -d <dir>` (Windows Terminal) dan fallback ke `powershell.exe`.
4. **Penanganan Path Panjang & Error**:
   - Selalu tampilkan path yang bersih (hapus prefix `\\?\` saat ditampilkan di UI jika muncul dari `fs::canonicalize`).
   - File yang tidak bisa dibaca metadatanya (mis. `System Volume Information` atau `pagefile.sys`) tetap ditangani tanpa panic — ditampilkan dengan ukuran `-` atau error yang jelas bila user mencoba membukanya.
