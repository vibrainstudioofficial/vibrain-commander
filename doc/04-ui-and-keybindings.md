# 04 — Desain UI Google Material You & Peta Keybindings

Dokumen ini menjadi acuan visual dan interaksi **Commander**: memadukan efisiensi legendaris **Norton Commander** (dual-pane, keyboard-first `F1–F10`, drive switcher, seleksi massal) dengan tampilan modern & fun bergaya **Google Material Design 3 (Material You)** dalam **Light Mode** & **Dark Mode**.

---

## 1. Struktur Layar Utama (Google Material You)

```text
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ ●●●● Commander   Left  Files  Commands  Options  Right   [Swap][Refresh][Hidden][Dark][?]│ <- 1. Top App Bar
├──────────────────────────────────────────┬─────────────────────────────────────────────┤
│ ╭──────────────────────────────────────╮ │ ╭─────────────────────────────────────────╮ │ <- 2. Dual-Pane Cards
│ │ ● [D:\] D: › project › commander [Fl]│ │ │ ○ [C:\] C:                      [Filter]│ │    (Active: Blue Ring)
│ │ Name ▲             Size    Modified  │ │ │ Name ▲                Size    Modified  │ │
│ │ ──────────────────────────────────── │ │ │ ─────────────────────────────────────── │ │
│ │ ⬆ ..                Up    --         │ │ │ 📁 Program Files    Folder  2026-12-10  │ │
│ │╭────────────────────────────────────╮│ │ │ 📁 Users            Folder  2026-12-01  │ │
│ ││📁 doc          Folder  2026-12-13 ││ │ │ 📁 Windows          Folder  2026-12-12  │ │ <- Active Cursor Pill
│ │╰────────────────────────────────────╯│ │ │ 📄 pagefile.sys     4.0 GB  2026-12-13  │ │    (#D3E3FD rounded)
│ │ ┃📁 src ✓       Folder  2026-12-13   │ │ │                                         │ │ <- Selected Row
│ │ 📄 Cargo.toml     642 B  2026-12-13  │ │ │                                         │ │    (Warm Yellow tint)
│ │ ──────────────────────────────────── │ │ │ ─────────────────────────────────────── │ │
│ │ [1 selected · 0 B]                   │ │ │ Program Files · Folder · 2026-12-10     │ │ <- Footer & Storage Bar
│ │ ████░░░░ 12 items · 142.8 GB free    │ │ │ ██████░░ 18 items · 89.4 GB free [C:]   │ │
│ ╰──────────────────────────────────────╯ │ ╰─────────────────────────────────────────╯ │
├──────────────────────────────────────────┴─────────────────────────────────────────────┤
│ ╭─────────────────────────────────────────────────────────────╮ ╭────────────────────╮ │ <- 3. Command Pill + Toast
│ │ >_ D:\project\ongoing\commander  Run shell command or cd... │ │ Switched to Light  │ │
│ ╰─────────────────────────────────────────────────────────────╯ ╰────────────────────╯ │
│ [F1 Help][F2 Menu][F3 View][F4 Edit][F5 Copy][F6 Move][F7 New Dir][F8 Delete][F9][F10] │ <- 4. Bottom Action Dock
└────────────────────────────────────────────────────────────────────────────────────────┘
```

### Karakteristik Visual Utama
1. **Card-Based Dual Pane (`Rounding::same(14.0)`)**:
   - Panel kiri & kanan tampil sebagai kartu elevasi bersih di atas kanvas Material (`#F0F4F9` pada Light Mode / `#131314` pada Dark Mode).
   - Panel aktif ditandai ring **Google Blue (`#1A73E8`)** dan titik indikator biru; panel non-aktif menggunakan border netral halus.
2. **Breadcrumb Path Interaktif + Drive Pill**:
   - Tiap kartu memiliki tombol drive (`D:\`, `C:\`) dan breadcrumb segmen folder (`D:` › `project` › `ongoing` › `commander`) yang bisa langsung diklik untuk melompat ke parent folder mana pun.
3. **Ikon Vektor Berwarna Khas Google (Crisp Painter Vector)**:
   - **Folder**: Ikon folder kuning-amber hangat (`#F9AB00`)
   - **Up (`..`)**: Lingkaran biru muda dengan panah atas
   - **Code / Docs**: Garis aksen **Google Blue (`#4285F4`)**
   - **Executable (`.exe`, `.ps1`, `.bat`)**: Aksen **Google Green (`#34A853`)**
   - **Archive (`.zip`, `.7z`, `.tar`)**: Aksen **Google Purple (`#A142F4`)**
   - **Media / PDF**: Aksen **Google Red (`#EA4335`)** & **Teal (`#009688`)** untuk gambar
4. **Light & Dark Mode Instan**:
   - Tombol **`Dark` / `Light`** langsung di kanan atas App Bar (tersimpan otomatis di `config.toml`).
5. **Storage Usage Mini-Bar**:
   - Footer tiap panel menampilkan progress bar penggunaan disk (biru normal, amber >75%, merah >90%) beserta ruang kosong & jumlah item.

---

## 2. Palet Warna Google Material You (`src/theme.rs`)

| Elemen | Light Mode | Dark Mode |
|---|---|---|
| Canvas App | `#F0F4F9` | `#131314` |
| Surface Card / Panel | `#FFFFFF` | `#1E1F20` |
| Active Ring | `#1A73E8` (Google Blue) | `#8AB4F8` |
| Active Cursor Pill (BG / FG) | `#D3E3FD` / `#041E49` | `#004A77` / `#C2E7FF` |
| Selected Item Tint / Accent | `#FEF7E0` / `#FBBC04` | `#3A2E14` / `#FDD663` |
| Primary Button | `#1A73E8` (White text) | `#8AB4F8` (`#062E6F` text) |
| New Folder / Exec Accent | `#34A853` (Google Green) | `#34A853` |
| Danger / Delete Accent | `#EA4335` (Google Red) | `#F28B82` |

---

## 3. Peta Keybindings Lengkap

### Navigasi Dasar
| Shortcut | Aksi |
|---|---|
| `Tab` | Pindah fokus antara Panel Kiri dan Panel Kanan |
| `Up` / `Down` / `PageUp` / `PageDown` / `Home` / `End` | Navigasi kursor |
| `Enter` | Masuk folder / buka file dengan aplikasi default Windows |
| `Backspace` | Naik ke parent directory (`..`) |
| `Ctrl+\` | Lompat langsung ke root drive aktif |
| `Alt+F1` / `Alt+F2` | Buka Drive Picker (dengan storage bar) untuk Panel Kiri / Kanan |
| `Ctrl+U` / `Alt+S` | Tukar (*Swap*) panel / samakan direktori panel seberang |
| `Ctrl+R` | Refresh panel aktif |

### Seleksi Multi-File
| Shortcut | Aksi |
|---|---|
| `Insert` / `Space` / Klik Kanan | Toggle pilih item (badge hijau + bar kuning) |
| `+` / `-` | Pilih / batalkan seleksi berdasarkan pola wildcard (`*.rs`, `*.png`) |
| `*` | Balikkan seleksi (*Invert Selection*) |
| `Ctrl+A` | Pilih semua item di panel aktif |

### Function Keys (`F1–F10`) & Lainnya
| Shortcut | Aksi |
|---|---|
| `F1` | Help & daftar lengkap keybindings |
| `F2` | Quick Actions Menu (Terminal, Copy Path, New File, Calc Folder Size, dll.) |
| `F3` | Built-in File Viewer (mode **Text** & **Hex**, Search `F7`/`Ctrl+F`, Wrap `W`) |
| `F4` / `Shift+F4` | Edit file / Buat file baru lalu buka di editor eksternal |
| `F5` | Copy item terpilih ke panel seberang (background worker + progress bar) |
| `F6` / `Shift+F6` | Move ke panel seberang / Quick Rename di tempat |
| `F7` | New Folder (mendukung nested `a/b/c`) |
| `F8` / `Shift+F8` | Move to Recycle Bin / Permanent Delete |
| `F10` | Quit Commander |
| `Ctrl+F3`..`Ctrl+F7` | Urutkan: Name, Extension, Modified, Size, Unsorted |
| `Ctrl+H` / `Ctrl+.` | Toggle tampilkan file Hidden & System |
| `/` atau `Ctrl+S` | Quick Filter panel aktif (`Esc` untuk clear) |
| `Ctrl+Enter` / `Ctrl+Shift+C` | Sisip nama file ke command bar / salin full path ke clipboard |
