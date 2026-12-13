# 06 — Fitur SFTP (FileZilla-Style)

Commander dilengkapi klien **SFTP (SSH File Transfer Protocol)** murni Rust berbasis **`russh` + `russh-sftp`** (tanpa dependency C seperti OpenSSL atau libssh2), terintegrasi langsung ke dual-pane seperti FileZilla / WinSCP.

---

## Cara Membuka SFTP Site Manager

Ada 4 cara cepat untuk terhubung ke server SFTP:
1. Tekan **`Ctrl+K`** dari mana saja di layar utama.
2. Klik **ikon Server SFTP** di pojok kanan atas Top Bar.
3. Buka menu **`Commands → SFTP Site Manager`**, atau tekan **`F2` → `[8] SFTP Site Manager`**.
4. Di dalam **Drive Picker** (`Alt+F1` / `Alt+F2`), klik tombol **`Connect via SFTP... (Ctrl+K)`**.

---

## Fitur Site Manager & Autentikasi

- **Saved Sites**: Simpan profil server favorit (`Site Name`, `Host`, `Port`, `Username`, `Auth Mode`, `Key Path`, `Initial Remote Path`) ke `config.toml`.
  - *Keamanan*: Password **tidak pernah** disimpan plain-text di disk; masukkan password saat hendak connect.
- **Autentikasi**:
  - **Password**: Username + Password (input masked).
  - **SSH Private Key**: Mendukung kunci OpenSSH (`id_ed25519`, `id_rsa`, ECDSA — otomatis mendeteksi `%USERPROFILE%\.ssh\id_ed25519` atau `id_rsa`) dengan passphrase opsional.
- **Target Panel**: Pilih mau membuka koneksi SFTP di **Left Panel** atau **Right Panel** (sehingga satu sisi lokal Windows, sisi lain langsung server remote).
- **Non-blocking Connect**: Proses handshake SSH/SFTP berjalan di background thread (timeout 15 detik) dengan tombol **Cancel (`Esc`)**.

---

## Operasi yang Didukung pada Panel SFTP

Saat sebuah panel terhubung SFTP, header menampilkan badge hijau **`SFTP: user@host`**, tombol **`×`** untuk disconnect, dan **breadcrumb path POSIX** (`/var/www/html`) yang bisa diklik.

| Shortcut / Aksi | Perilaku di Panel SFTP |
|---|---|
| `Enter` pada folder / `Backspace` / `Ctrl+\` | Masuk folder remote / naik parent / ke root `/` |
| `Enter` atau `F3` pada file | Membuka file remote langsung di built-in **Text/Hex Viewer** (streaming aman hingga 2 MB) |
| `F5` (Lokal → SFTP) | **Upload** file & folder rekursif ke server dengan progress bar, Cancel, & resolusi konflik (`Overwrite`/`Skip`) |
| `F5` (SFTP → Lokal) | **Download** file & folder rekursif dari server ke lokal dengan progress bar, Cancel, & resolusi konflik |
| `F6` (Lokal ↔ SFTP / Remote) | **Move** (upload/download lalu hapus source jika sukses; atau remote `rename` instan pada server yang sama) |
| `Shift+F6` | **Quick Rename** file/folder di server remote |
| `F7` | **New Remote Folder** (mendukung nested path `a/b/c`) |
| `Shift+F4` | Buat file kosong baru di server remote |
| `F8` | **Delete Remote** (rekursif, selalu menampilkan dialog peringatan merah karena SFTP tidak memiliki Recycle Bin) |
| `F2 → Calculate Folder Size` | Menghitung ukuran total folder remote secara rekursif |
| `cd /path` di Command Bar bawah | Pindah direktori remote langsung dari command bar |
| Klik tombol **`×`** di header panel | Putus koneksi SFTP dan kembali ke folder lokal terakhir panel tersebut |
