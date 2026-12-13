# 07 — Auto-Update & Silent Install (`v1.0.0+`)

**Vibrain Commander** memiliki sistem **Auto-Update bawaan** ([src/updater.rs](../src/updater.rs)) yang dapat mengecek versi baru secara otomatis di background dan memasangnya secara **silent (tanpa wizard popup)** lalu otomatis menjalankan ulang aplikasi.

---

## Cara Kerja

1. **Pengecekan Versi (`SemVer`)**:
   - Saat aplikasi dibuka (jika `Options → Auto-Check Updates on Startup` aktif), thread background mengecek `https://commander.vibrain.id/api/latest-release` (edge-cached di Cloudflare Workers, bebas rate-limit GitHub) dengan fallback otomatis ke GitHub Releases API.
   - Kamu juga bisa cek manual kapan saja lewat **`Options → Check for Updates...`** atau tombol **`Check Updates`** di modal **About Vibrain Commander**.
   - Jika ada versi lebih baru (`latest > current`), muncul tombol hijau **`Update vX.Y.Z`** di pojok kanan atas Top Bar.

2. **Download & Silent Install**:
   - **Mode Installed (Windows Setup / Inno Setup)**:
     - Mengunduh `VibrainCommander-<ver>-win64-setup.exe` ke `%TEMP%` dengan progress bar byte-akurat & tombol Cancel.
     - Menjalankan installer secara senyap penuh dengan argumen:
       ```text
       /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /RESTARTAPPLICATIONS /SP-
       ```
     - Vibrain Commander menyimpan `config.toml` dan keluar rapi; Inno Setup langsung mengganti binary dalam ~2 detik dan otomatis membuka kembali versi terbaru.
   - **Mode Portable (`portable.flag`)**:
     - Mengunduh `VibrainCommander-<ver>-win64-portable.zip` ke `%TEMP%`.
     - Menjalankan helper PowerShell tersembunyi (`-WindowStyle Hidden`, `CREATE_NO_WINDOW`) yang menunggu proses lama keluar, mengekstrak `VibrainCommander.exe` terbaru ke folder portable (tanpa menyentuh `config.toml` dan `portable.flag`), membersihkan file sementara, lalu otomatis menjalankan ulang `VibrainCommander.exe`.
