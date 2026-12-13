# Vibrain Commander — Dokumentasi Proyek

**Vibrain Commander** adalah aplikasi desktop file manager dual-pane & klien SFTP open-source (terinspirasi **Norton Commander** dan **FileZilla**) yang dibangun dengan **100% Rust** menggunakan GUI framework **`egui` / `eframe`** dan **`russh` / `russh-sftp`**.

Proyek ini dirancang untuk Windows (dengan fondasi cross-platform), ringan, startup instan, tanpa runtime berat seperti Electron/Node.js, dan nyaman dipakai harian untuk manajemen file cepat via keyboard maupun mouse.

---

## Ringkasan Keputusan Teknis

| Aspek | Pilihan | Alasan Utama |
|---|---|---|
| Bahasa | **Rust** (Edition 2021/2024) | Performa tinggi, single binary `.exe`, memory-safe, threading aman untuk operasi file besar |
| GUI Framework | **`egui` + `eframe`** | 100% Rust tanpa Node.js, immediate-mode cepat untuk tabel ribuan file, mudah dikustomisasi ke gaya retro NC |
| Gaya Visual | **Klasik Retro Norton Commander** | Tema biru navy + cyan + kuning ikonik, font monospace tegas, border tegas, padat informasi |
| Gaya Kontrol | **Keyboard-First (`F1–F10`, `Tab`, `Insert`)** | Alur kerja super cepat tanpa harus angkat tangan dari keyboard, dengan dukungan mouse opsional |
| Target Utama | **Windows 10 / 11 (x64)** | Mendukung drive selector (`C:\`, `D:\`, dst.), Recycle Bin native, dan buka file dengan aplikasi default OS |

---

## Daftar Dokumen

| # | Dokumen | Isi Utama |
|---|---|---|
| 1 | [01-setup-windows.md](./01-setup-windows.md) | Panduan instalasi Rust, MSVC Build Tools, dan Git dari nol di Windows fresh install menggunakan `winget` |
| 2 | [02-requirements.md](./02-requirements.md) | Spesifikasi fitur MVP, fitur lanjutan, batasan, dan target performa |
| 3 | [03-architecture.md](./03-architecture.md) | Arsitektur aplikasi, daftar crate, struktur folder `src/`, state management, dan background worker |
| 4 | [04-ui-and-keybindings.md](./04-ui-and-keybindings.md) | Layout layar utama (wireframe), palet warna retro NC, desain dialog, dan peta shortcut keyboard lengkap |
| 5 | [05-development-plan.md](./05-development-plan.md) | Milestone implementasi bertahap, strategi pengujian, dan panduan build release |
| 6 | [06-sftp.md](./06-sftp.md) | Panduan fitur SFTP bergaya FileZilla (Site Manager, Password/SSH Key, Upload/Download) |
| 7 | [07-auto-update.md](./07-auto-update.md) | Sistem Auto-Update & Silent Install untuk edisi Installed dan Portable |

---

## Alur Kerja Pengembangan

1. **Baca & sepakati spesifikasi** di folder `doc/` ini.
2. **Siapkan environment Rust** di Windows mengikuti [01-setup-windows.md](./01-setup-windows.md).
3. **Eksekusi bertahap per milestone** sesuai [05-development-plan.md](./05-development-plan.md), dimulai dari kerangka jendela `eframe` bertema retro Norton Commander hingga operasi file async lengkap.
