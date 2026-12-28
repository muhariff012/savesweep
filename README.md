# SaveSweep

![SaveSweep logo](docs/logo.svg)

**SaveSweep** helps you unsave saved Instagram posts one by one, calmly,
from a small popup over Instagram on Android. You set the speed and the
session limit, press Start, and watch it work. There is no script to copy
and no password to hand over.

The interface is bilingual: choose **Bahasa Indonesia** or **English**.
The popup follows the same language.

## Download

Get the latest release: https://github.com/muhariff012/savesweep/releases/latest

- **Android:** `savesweep-0.1.0-arm64.apk` — the popup version described here
- **Windows:** `savesweep-0.1.0-windows-x64-setup.exe` — unsigned installer;
  SmartScreen: **More info → Run anyway**
- **Linux:** `savesweep-0.1.0-linux-x86_64.AppImage`, `.deb`, or `.rpm`

Check downloads against the `SHA256SUMS` files in the release. The popup
over Instagram is Android-only; the desktop builds carry the guide and
language/theme settings.

![SaveSweep home](docs/screenshot/beranda.png)

## How to use it on Android

1. Open SaveSweep and press the **⚙ Popup** button at the top right.
2. Set the **unsave speed**, the **limit per session**, and **preview
   mode**. Leave preview on for the first try: it counts what is on the
   Saved page and unsaves nothing.
3. Grant the two permissions the app asks for. It explains each one first,
   in a popup, before opening Android settings:
   - **Display over other apps**, so the small popup can appear over
     Instagram.
   - **Accessibility**, so SaveSweep can check the Saved page and tap the
     save icon one post at a time after you press Start.
4. Press **Show the popup and open Instagram**. In Instagram, open
   **Profile → Saved**.
5. The small popup appears. Press **Start**. SaveSweep first checks that
   you really are on the Saved page. If you are not, it says so and does
   nothing. On the Saved page it opens posts one by one, unsaves each,
   goes back, waits a human-like delay, and moves to the next one until
   the session limit.
6. While it runs you stay in control:
   - **Stop** halts the session immediately. No more clicks.
   - **⚙** stops and takes you back to the SaveSweep app, where you can
     change the speed, limit, or preview mode.
   - **×** stops and removes the popup at once.

The popup only shows while Instagram is in front. Leave Instagram and it
hides itself; come back and it returns. You can drag it out of the way.
When a session ends, the log of what was unsaved or skipped stays in the
app, ready to share from the ⚙ Popup screen.

## Account safety — read this first

Instagram offers no official way to unsave in bulk, and any automation
risks account restrictions. SaveSweep lowers the risk; it cannot remove
it. Nobody can honestly promise 100% safety here.

- You **log in yourself** in the Instagram app. SaveSweep never asks for
  or stores your password, cookies, or token, and it has no internet
  permission at all.
- **Preview mode** is on by default. It only counts visible saved posts.
- The **session limit** defaults to 20 and cannot go above 100.
- **Speed** is yours to set, from a 1.5–3.5 second delay up to 8–10
  seconds. The real delay is random inside that range, and never under
  1.5 seconds.
- The session **stops on its own** if a captcha, warning, or action limit
  appears, if you leave Instagram, or if the Saved page is no longer
  detected. It never tries to get around captchas or Instagram checks.
- Accessibility is used narrowly: SaveSweep reads the screen only while
  Instagram is in front, and only clicks after you press Start on the
  Saved page. In other apps it only sees the app's name, so the popup can
  hide. You can turn the service off any time in Android settings.
- Unsaving cannot be undone automatically. The local log helps you find
  posts again if you want to save them back by hand.
- No stealth, account rotation, or proxy features.

Start with preview and a small limit on an account you can afford to test
with. If Instagram warns you, stop and wait.

## Honest limits

- Instagram's layout can change. If the save icon is not found, that post
  is skipped and logged instead of forced.
- The Saved page check looks for the Saved title and the post grid. If
  Instagram renames things, Start will refuse rather than click blindly.
- The popup needs Android. There is no equivalent overlay on Windows or
  Linux.
- This version has been tested on a local mock of the Saved page, not on
  a real Instagram account. The first real run is yours to watch closely.

Safe practice without an account: run the local server mode
(`cargo run -p savesweep-server`) and open `http://127.0.0.1:47821/mock`,
a local example page with the same popup buttons.

## Build from source

```bash
npm ci --ignore-scripts
npm run tauri build            # desktop bundle for your OS
npm run tauri android init -- --ci
python3 scripts/install-android-native.py   # popup + accessibility engine
python3 scripts/harden-android.py
python3 scripts/check-android-source.py
npm run tauri android build -- --apk --target aarch64
cargo test -p savesweep-core
```

Core settings logic lives in `crates/core` with tests. The Android popup
engine is native Kotlin in `android-native/`, copied into the generated
Android project by `scripts/install-android-native.py`. `ui/` is the
bilingual guide interface, and `crates/app` is an optional local server
mode bound to `127.0.0.1` only. Release builds for Android, Windows, and
Linux run in GitHub Actions; see [docs/PUBLISH.md](docs/PUBLISH.md).

## License

MIT.

---

## Bahasa Indonesia

**SaveSweep** membantu melepas (unsave) postingan Instagram yang tersimpan
satu persatu, dengan tenang, dari popup kecil di atas Instagram di Android.
Kamu atur kecepatan dan batas sesinya, tekan Mulai, lalu awasi. Tidak ada
script yang perlu disalin dan tidak ada password yang diserahkan.

Tampilannya dwibahasa: pilih **Bahasa Indonesia** atau **English**. Popup
mengikuti bahasa yang sama.

### Unduh

Rilis terbaru: https://github.com/muhariff012/savesweep/releases/latest

- **Android:** `savesweep-0.1.0-arm64.apk` — versi popup yang dijelaskan di sini
- **Windows:** `savesweep-0.1.0-windows-x64-setup.exe` — installer belum
  bertanda tangan; SmartScreen: **More info → Run anyway**
- **Linux:** `savesweep-0.1.0-linux-x86_64.AppImage`, `.deb`, atau `.rpm`

Periksa unduhan dengan file `SHA256SUMS` di Release. Popup di atas
Instagram hanya ada di Android; versi desktop berisi panduan dan
pengaturan bahasa/tema.

### Cara pakai di Android

1. Buka SaveSweep, tekan tombol **⚙ Popup** di kanan atas.
2. Atur **kecepatan unsave**, **batas per sesi**, dan **mode pratinjau**.
   Biarkan pratinjau menyala untuk percobaan pertama: ia hanya menghitung
   postingan yang terlihat di halaman Tersimpan dan tidak melepas apa pun.
3. Beri dua izin yang diminta aplikasi. Keduanya dijelaskan dulu lewat
   popup sebelum pengaturan Android dibuka:
   - **Tampil di atas aplikasi lain**, supaya popup kecil bisa muncul di
     atas Instagram.
   - **Aksesibilitas**, supaya SaveSweep bisa mengecek halaman Tersimpan
     dan mengklik ikon simpan satu persatu sesudah kamu menekan Mulai.
4. Tekan **Tampilkan popup lalu buka Instagram**. Di Instagram buka
   **Profil → Tersimpan**.
5. Popup kecil muncul di layar. Tekan **Mulai**. SaveSweep mengecek dulu
   kamu benar di halaman Tersimpan. Bila belum, ia memberi tahu dan tidak
   mengklik apa pun. Di halaman Tersimpan ia membuka postingan satu
   persatu, melepas simpanannya, kembali, menunggu jeda manusiawi, lalu
   lanjut ke berikutnya sampai batas sesi.
6. Selama berjalan kamu tetap pegang kendali:
   - **Berhenti** menghentikan sesi saat itu juga. Tidak ada klik lagi.
   - **⚙** berhenti lalu kembali ke aplikasi SaveSweep, tempat kamu bisa
     mengubah kecepatan, batas, atau mode pratinjau.
   - **×** berhenti dan menghilangkan popup saat itu juga.

Popup hanya tampil saat Instagram di depan. Keluar dari Instagram, popup
bersembunyi sendiri; kembali lagi, popup muncul lagi. Popup bisa digeser
bila menghalangi. Selesai sesi, log postingan yang dilepas atau dilewati
tersimpan di aplikasi dan bisa dibagikan dari layar ⚙ Popup.

### Keamanan akun — baca dulu

Instagram tidak menyediakan cara resmi untuk unsave massal, dan otomasi
apa pun berisiko pembatasan akun. SaveSweep mengurangi risikonya; ia tidak
bisa menghilangkannya. Tidak ada yang bisa jujur menjanjikan 100% aman di
sini.

- Kamu **login sendiri** di aplikasi Instagram. SaveSweep tidak pernah
  meminta atau menyimpan password, cookie, atau token, dan ia tidak punya
  izin internet sama sekali.
- **Mode pratinjau** menyala secara bawaan. Ia hanya menghitung postingan
  tersimpan yang terlihat.
- **Batas per sesi** bawaan 20 dan tidak bisa lebih dari 100.
- **Kecepatan** kamu yang atur, dari jeda 1,5–3,5 detik sampai 8–10
  detik. Jeda sebenarnya acak di dalam rentang itu, dan tidak pernah di
  bawah 1,5 detik.
- Sesi **berhenti sendiri** bila muncul captcha, peringatan, atau batas
  tindakan, bila kamu keluar dari Instagram, atau bila halaman Tersimpan
  tidak terdeteksi lagi. Ia tidak pernah mengakali captcha atau
  pemeriksaan Instagram.
- Aksesibilitas dipakai sempit: SaveSweep membaca layar hanya saat
  Instagram di depan, dan hanya mengklik sesudah kamu menekan Mulai di
  halaman Tersimpan. Di aplikasi lain ia hanya melihat nama aplikasinya
  supaya popup bisa bersembunyi. Layanannya bisa dimatikan kapan saja di
  pengaturan Android.
- Unsave tidak bisa dibatalkan otomatis. Log lokal membantu menemukan
  postingan lagi bila mau disimpan ulang manual.
- Tidak ada fitur stealth, rotasi akun, atau proxy.

Mulai dari pratinjau dan batas kecil, di akun yang aman untuk dicoba. Bila
Instagram memberi peringatan, berhenti dan tunggu.

### Batas jujur

- Tampilan Instagram bisa berubah. Bila ikon simpan tidak ditemukan,
  postingan itu dilewati dan dicatat, bukan dipaksa.
- Pengecekan halaman Tersimpan mencari judul Tersimpan dan grid
  postingan. Bila Instagram mengganti namanya, Mulai akan menolak daripada
  mengklik buta.
- Popup membutuhkan Android. Tidak ada overlay serupa di Windows atau
  Linux.
- Versi ini diuji di halaman contoh lokal menyerupai Tersimpan, belum di
  akun Instagram asli. Percobaan pertama yang sungguhan perlu kamu awasi
  dari dekat.

Latihan aman tanpa akun: jalankan mode server lokal
(`cargo run -p savesweep-server`) lalu buka `http://127.0.0.1:47821/mock`,
halaman contoh lokal dengan tombol popup yang sama.
