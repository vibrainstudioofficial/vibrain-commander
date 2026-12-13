# 01 — Panduan Setup Environment Windows (Fresh Install)

Dokumen ini memandu instalasi toolchain Rust dari nol di Windows 10/11 yang baru diinstall (fresh install), menggunakan **`winget`** yang sudah tersedia secara bawaan di Windows.

---

## Prasyarat Sistem

- Windows 10 (1809+) atau Windows 11 (64-bit)
- Koneksi internet untuk mengunduh Visual Studio Build Tools, Rustup, dan crates dari `crates.io`
- Ruang disk kosong minimal **~6–8 GB** (sebagian besar dipakai oleh MSVC Build Tools & Windows SDK)
- PowerShell / Windows Terminal

---

## Langkah 1: Install Visual Studio C++ Build Tools (Wajib untuk Rust di Windows)

Rust di Windows secara default menggunakan toolchain **`x86_64-pc-windows-msvc`**, yang memerlukan linker `link.exe` dan Windows SDK dari Microsoft Visual Studio Build Tools.

Jalankan perintah berikut di PowerShell (**Run as Administrator** disarankan):

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

> **Catatan:**
> - Proses ini mengunduh dan menginstall komponen **Desktop development with C++** (MSVC compiler/linker + Windows SDK) secara otomatis tanpa perlu klik manual di GUI installer.
> - Waktu instalasi sekitar 5–15 menit tergantung kecepatan internet.
> - Jika ingin memilih komponen secara interaktif lewat GUI, jalankan tanpa flag `--quiet`:
>   ```powershell
>   winget install --id Microsoft.VisualStudio.2022.BuildTools -e
>   ```
>   Lalu centang workload **"Desktop development with C++"** (pastikan MSVC v143 dan Windows 10/11 SDK ikut tercentang).

---

## Langkah 2: Install Rust via `rustup`

Setelah Build Tools selesai, install `rustup` (installer dan pengelola versi resmi Rust):

```powershell
winget install --id Rustlang.Rustup -e
```

Setelah `winget` selesai, jalankan `rustup` (jika belum otomatis berjalan) untuk memastikan toolchain default `stable-x86_64-pc-windows-msvc` terpasang:

```powershell
rustup default stable
```

---

## Langkah 3: Install Git (Sangat Disarankan)

Untuk version control selama pengembangan proyek:

```powershell
winget install --id Git.Git -e
```

---

## Langkah 4: Tutup & Buka Ulang Terminal, Lalu Verifikasi

Setelah instalasi selesai, **tutup dan buka kembali terminal** agar perubahan environment variable `PATH` (`%USERPROFILE%\.cargo\bin`) terbaca.

Verifikasi semua tool:

```powershell
rustc --version
cargo --version
rustup show
git --version
```

Contoh output yang diharapkan:

```text
rustc 1.xx.x (...)
cargo 1.xx.x (...)
...
active toolchain: stable-x86_64-pc-windows-msvc (default)
```

---

## Langkah 5: Verifikasi Kompilasi & Linker

Untuk memastikan linker MSVC (`link.exe`) benar-benar bekerja sebelum menambahkan `eframe`:

```powershell
cd d:\project\ongoing\commander
cargo init --name commander
cargo run
```

Jika muncul `Hello, world!`, artinya toolchain Rust + MSVC Build Tools sudah 100% siap digunakan.

---

## Rekomendasi Editor / IDE

Jika menggunakan **VS Code**:
- Install VS Code: `winget install --id Microsoft.VisualStudioCode -e`
- Extension wajib untuk Rust:
  1. **`rust-analyzer`** (autocomplete, go-to-definition, inline type hints, diagnostic real-time)
  2. **`Even Better TOML`** (dukungan editing `Cargo.toml`)
  3. **`CodeLLDB`** (debugging opsional)

---

## Troubleshooting Umum di Windows

### 1. `rustc` atau `cargo` tidak dikenali setelah install
- Tutup semua jendela terminal dan buka kembali.
- Pastikan `%USERPROFILE%\.cargo\bin` ada di System/User `PATH`.
- Cek manual dengan:
  ```powershell
  Test-Path "$env:USERPROFILE\.cargo\bin\cargo.exe"
  ```

### 2. Error `linker 'link.exe' not found` saat `cargo run`
- Artinya komponen C++ di Visual Studio Build Tools belum terpasang lengkap.
- Buka **Visual Studio Installer** dari Start Menu → klik **Modify** pada *Visual Studio Build Tools 2022* → centang **Desktop development with C++** → **Modify**.

### 3. Build pertama `eframe` terasa lambat
- Kompilasi pertama akan mengunduh dan mengkompilasi dependencies (`egui`, `eframe`, `wgpu`/`glow`, `winit`, dll.) sekitar 1–3 menit.
- Build berikutnya bersifat *incremental* dan biasanya hanya butuh **1–3 detik**.
- *Tips performa*: Tambahkan folder `d:\project\ongoing\commander\target` dan `%USERPROFILE%\.cargo` ke daftar **Exclusions** di Windows Security (Windows Defender) agar scan antivirus real-time tidak memperlambat kompilasi Rust.

### 4. Backend grafis `eframe` di Windows
- Secara default `eframe` menggunakan backend **`glow` (OpenGL)** yang ringan dan kompatibel luas di Windows 10/11 (termasuk GPU terintegrasi / VM).
- Jika suatu saat terjadi masalah driver OpenGL di mesin tertentu, `eframe` juga mendukung fitur `wgpu` (DirectX 12 / Vulkan) sebagai alternatif melalui `Cargo.toml`.
