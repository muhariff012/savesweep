# SaveSweep

![SaveSweep logo](docs/logo.svg)

**SaveSweep** — sweep your saved Instagram posts clean, one by one, calmly.

A Rust app (Tauri) for Android, Windows, and Linux that helps you unsave
saved Instagram posts one at a time, with safety controls: preview first, a
per-session limit, human-like delays, a Stop button, and a local log. The
interface is bilingual: choose **Bahasa Indonesia** or **English** in
Settings (Pengaturan); the choice is saved on your device, and the generated
script's bar and log follow the same language.

## ▶ Usage video

[![Watch the SaveSweep usage demo](docs/screenshot/video-thumbnail.png)](docs/demo-savesweep.mp4)

Click the thumbnail to watch the demo (mp4, under 10 MB): bilingual
settings, preview mode, and unsaving on a local mock page — never a real
account. On GitHub you can also show it as an inline player by dragging
`docs/demo-savesweep.mp4` into the README edit box.

## Download

Get the latest release: https://github.com/muhariff012/savesweep/releases/latest

- **Android:** `savesweep-0.1.0-arm64.apk` — requests **no permissions at all**
- **Windows:** `savesweep-0.1.0-windows-x64-setup.exe` — unsigned installer;
  SmartScreen: **More info → Run anyway**
- **Linux:** `savesweep-0.1.0-linux-x86_64.AppImage`, `.deb`, or `.rpm`

Verify downloads against the `SHA256SUMS` files in the release.

![SaveSweep home in English](docs/screenshot/beranda.png)

![Settings with language choice](docs/screenshot/pengaturan-bahasa.png)

## Account safety — read this first

Instagram offers no official API for bulk unsaving, and browser automation
risks account restrictions. SaveSweep reduces the risk, it does not remove
it. There is no 100% safety promise.

- You **log in yourself** in your own browser. The app never asks for or
  stores your password, cookies, or token.
- **Preview mode (dry-run)** is on by default: the script only counts and
  logs, it does not click unsave.
- **Per-session limit** defaults to 20, maximum 100. Delays between actions
  are 2.5–4.5 seconds and adjustable.
- The green popup always shows a **Stop button** (halts the session
  immediately) and an **× button** (stops and removes the popup at once).
- The script **stops automatically** if a captcha, warning, or action limit
  appears. It never bypasses captchas, limits, or Instagram checks.
- After a session, download the **local log** of unsaved links so you can
  save them again manually.
- No stealth, account rotation, or proxy features.
- The script recognizes Instagram's save/remove labels in both Indonesian
  and English, whichever UI language you choose.

## How to use

1. Open SaveSweep. In **Settings**, pick your language and theme.
2. Set the limit and delays; leave preview mode on for the first try.
3. Paste links to preview the plan, tick the confirmation, click
   **Create session script**, then **Copy script**.
4. Open Instagram in your computer browser and log in yourself. Do not
   open a post yet — the script works from the Saved grid.
5. Press F12 → **Console** tab, paste the script, press Enter. The script
   checks first whether you really are on the **Saved** page; if not, it
   opens your Saved page automatically — once there, paste the script once
   more and press Enter.
6. On the Saved page the script opens posts one by one, unsaves each,
   closes it, and moves to the next until the session limit. While
   **Preview mode** is on it only counts and unsaves nothing; turn preview
   off in step 2 and create a new script to really unsave.
7. Watch the session. Press **Stop** to halt immediately, or **×** to stop
   and remove the popup. Download the log when done.

Safe practice without an account: run the local server mode
(`cargo run -p savesweep-server`) and open `http://127.0.0.1:47821/mock`,
a local example page.

## Honest limits

- The script runs manually through the browser Console; the app does not
  control your browser directly. This is deliberate, so your login session
  stays yours.
- Instagram's layout can change; if the save icon is not found, the script
  skips and logs it instead of forcing anything.
- Unsaving cannot be undone automatically; the log helps you save posts
  again manually.

## Build from source

```bash
npm ci --ignore-scripts
npm run tauri build            # desktop bundle for your OS
npm run tauri android build -- --apk --target aarch64   # Android APK
cargo test --workspace
```

Core logic lives in `crates/core` (queue, session limit, delays, log,
script builder, language) with real tests. `src-tauri` is the app shell,
`ui/` is the bilingual interface, and `crates/app` is an optional local
server mode bound to `127.0.0.1` only. Release builds for Android, Windows,
and Linux run in GitHub Actions; see [docs/PUBLISH.md](docs/PUBLISH.md).

## License

MIT.

---

## Bahasa Indonesia

**SaveSweep** — sapu bersih postingan Instagram yang tersimpan, satu
persatu, dengan tenang.

Aplikasi Rust (Tauri) untuk Android, Windows, dan Linux yang membantu
melepas (unsave) postingan Instagram yang tersimpan, satu persatu, dengan
kontrol keamanan: pratinjau dulu, batas per sesi, jeda manusiawi, tombol
Berhenti, dan log lokal. Tampilannya dwibahasa: pilih **Bahasa Indonesia**
atau **English** di Pengaturan; pilihan tersimpan di perangkatmu, dan bilah
serta log script mengikuti bahasa yang sama.

### ▶ Video penggunaan

[![Tonton demo penggunaan SaveSweep](docs/screenshot/video-thumbnail.png)](docs/demo-savesweep.mp4)

Klik thumbnail untuk menonton demo (mp4, di bawah 10 MB): pengaturan
dwibahasa, mode pratinjau, dan unsave di halaman mock lokal — bukan akun
nyata. Di GitHub, video bisa tampil sebagai pemutar langsung dengan
menyeret `docs/demo-savesweep.mp4` ke kotak edit README.

### Unduh

Rilis terbaru: https://github.com/muhariff012/savesweep/releases/latest

- **Android:** `savesweep-0.1.0-arm64.apk` — **tanpa izin apa pun**
- **Windows:** `savesweep-0.1.0-windows-x64-setup.exe` — installer belum
  bertanda tangan; SmartScreen: **More info → Run anyway**
- **Linux:** `savesweep-0.1.0-linux-x86_64.AppImage`, `.deb`, atau `.rpm`

Periksa unduhan dengan file `SHA256SUMS` di Release.

### Keamanan akun — baca dulu

Instagram tidak menyediakan API resmi untuk unsave massal, dan otomasi
browser berisiko pembatasan akun. SaveSweep mengurangi risiko, bukan
menghilangkannya. Tidak ada janji 100% aman.

- Kamu **login sendiri** di browser kamu. Aplikasi tidak pernah meminta
  atau menyimpan password, cookie, atau token.
- **Mode pratinjau (dry-run)** menyala secara bawaan: script hanya
  menghitung dan mencatat, tidak mengklik unsave.
- **Batas per sesi** bawaan 20, maksimal 100. Jeda antar aksi 2,5–4,5
  detik dan bisa diatur.
- Popup hijau selalu punya **tombol Berhenti** (menghentikan sesi saat itu
  juga) dan **tombol ×** (menghentikan sekaligus menghilangkan popup).
- Script **berhenti otomatis** bila muncul captcha, peringatan, atau batas
  tindakan. Ia tidak mengakali captcha, batas, atau pemeriksaan Instagram.
- Selesai sesi, unduh **log lokal** berisi tautan yang dilepas supaya bisa
  disimpan lagi manual.
- Tidak ada fitur stealth, rotasi akun, atau proxy.
- Script mengenali label simpan/hapus Instagram dalam bahasa Indonesia dan
  Inggris, apa pun bahasa tampilan yang kamu pilih.

### Cara pakai

1. Buka SaveSweep. Di **Pengaturan**, pilih bahasa dan tema.
2. Atur batas dan jeda; biarkan mode pratinjau menyala untuk percobaan pertama.
3. Tempel tautan untuk pratinjau rencana, centang konfirmasi, klik
   **Buat script sesi**, lalu **Salin script**.
4. Buka Instagram di browser komputer, login sendiri. Jangan buka
   postingan dulu — script bekerja dari grid halaman Tersimpan.
5. Tekan F12 → tab **Console**, tempel script, Enter. Script mengecek dulu
   apakah kamu benar di halaman **Tersimpan**; bila belum, ia membuka
   halaman Tersimpan kamu otomatis — setelah sampai di sana, tempel script
   sekali lagi lalu Enter.
6. Di halaman Tersimpan, script membuka postingan satu persatu, melepas
   simpanannya, menutupnya, lalu lanjut ke berikutnya sampai batas sesi.
   Selama **Mode pratinjau** menyala script hanya menghitung dan tidak
   melepas apa pun; matikan pratinjau di langkah 2 dan buat script baru
   untuk melepas sungguhan.
7. Awasi sesi. Tekan **Berhenti** untuk berhenti saat itu juga, atau **×**
   untuk berhenti sekaligus menghilangkan popup. Unduh log saat selesai.

Latihan aman tanpa akun: jalankan mode server lokal
(`cargo run -p savesweep-server`) lalu buka `http://127.0.0.1:47821/mock`,
halaman contoh lokal.

### Batas jujur

- Script dijalankan manual lewat Console browser; aplikasi tidak
  mengendalikan browser kamu secara langsung. Ini disengaja agar sesi
  login tetap milikmu.
- Tampilan Instagram bisa berubah; bila ikon simpan tidak ditemukan, script
  melewati dan mencatatnya, bukan memaksa.
- Unsave yang sudah terjadi tidak bisa dibatalkan otomatis; log membantu
  menyimpan lagi manual.

### Build dari sumber

```bash
npm ci --ignore-scripts
npm run tauri build
cargo test --workspace
```

Panduan rilis Android/Windows/Linux lewat GitHub Actions ada di
[docs/PUBLISH.md](docs/PUBLISH.md).

### Lisensi

MIT.
