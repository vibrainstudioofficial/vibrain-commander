# Vibrain Commander — Cloudflare Worker Landing Page

Landing page resmi untuk **Vibrain Commander** di **`https://commander.vibrain.id`**, berjalan di **Cloudflare Workers + Static Assets**.

## Fitur Worker
- **Static Assets di Edge (`public/`)**: HTML, CSS tajam (`0px` rounding), preview interaktif dual-pane, Light/Dark mode, & cheat sheet shortcut.
- **Auto-Sync GitHub Releases (`/api/latest-release`)**: Mengambil metadata rilis terbaru dari `vibrainstudioofficial/vibrain-commander` dan men-cache-nya di Cloudflare Edge selama 10 menit.
- **Direct Download Shortcuts**:
  - `https://commander.vibrain.id/download/setup` → redirect ke `.exe` installer terbaru
  - `https://commander.vibrain.id/download/portable` → redirect ke `.zip` portable terbaru
- **Custom Domain Otomatis (`commander.vibrain.id`)**: Dikonfigurasi via `custom_domain = true` di [wrangler.toml](./wrangler.toml) — Cloudflare otomatis membuat DNS record dan sertifikat SSL/TLS saat deploy ke akun yang memiliki zone `vibrain.id`.

---

## Cara Deploy ke `commander.vibrain.id`

### Opsi A — Auto-Deploy via Cloudflare Dashboard (Paling Praktis, Tanpa Node.js Lokal)
1. Buka **Cloudflare Dashboard → Workers & Pages → Create → Workers → Connect to Git**.
2. Pilih repository **`vibrainstudioofficial/vibrain-commander`**.
3. Isi pengaturan build:
   - **Root directory**: `landing`
   - **Deploy command**: `npx wrangler deploy`
4. Klik **Deploy** — Cloudflare otomatis mengaktifkan domain **`https://commander.vibrain.id`** dan auto-deploy setiap kali ada `git push` ke `main`!

### Opsi B — Deploy Langsung via CLI (`wrangler`)
Pastikan Node.js terinstall, lalu jalankan di folder `landing/`:

```powershell
cd landing
npm install
npx wrangler login
npx wrangler deploy
```

Untuk preview lokal sebelum deploy:
```powershell
npm run dev
```
