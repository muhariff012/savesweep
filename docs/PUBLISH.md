# Panduan Publish SaveSweep ke GitHub

Urutan ini dibuat supaya satu workflow membangun Android, Windows, dan Linux,
lalu semua asetnya otomatis masuk ke **satu draft Release yang sama**
(v0.1.0). Draft tidak diterbitkan otomatis; kamu memeriksanya dulu.

## 1. Buat repo

1. GitHub → **New repository**, nama persis `savesweep`.
2. Pilih **Private** dulu. Jangan centang README/.gitignore/license
   (sudah ada di zip).
3. Klik **Create repository**.

## 2. Upload zip

1. Unduh dan ekstrak `savesweep-v0.1.0-release-otomatis-siap-unduh.zip`.
2. Di File Explorer aktifkan **View → Show → Hidden items** supaya folder
   `.github` terlihat. Folder ini wajib ikut, isinya workflow build.
3. Repo → tab **Code** → **Add file → Upload files**.
4. Seret **isi** folder hasil ekstrak (bukan folder pembungkusnya),
   termasuk `.github`.
5. **Commit changes**. Berhasil bila tab Code menampilkan `.github`,
   `src-tauri`, `crates`, `ui`, `scripts`, `docs`, `README.md`, dan tab
   **Actions** menampilkan workflow Release (Android + Windows + Linux)
   dan CI. Workflow per platform dipanggil otomatis oleh workflow Release.

## 3. Isi About dan topics

Tab **Code** → ikon roda gigi di bagian **About**: tempel description,
website, dan topics dari `arsip/siap-salin/about-dan-topics-siap-salin.txt`
(di zip tidak ada arsip; teksnya juga ada di bawah panduan ini pada repo
lokal pemilik). Topics diketik satu-satu, Enter tiap kata.

## 4. Buat kunci tanda tangan Android KHUSUS SaveSweep

Jangan pakai kunci SakuArtha. Setiap aplikasi punya kuncinya sendiri;
kalau kunci hilang, update APK tidak bisa dipasang menimpa versi lama.
Simpan file dan password-nya di tempat aman, jangan kirim ke siapa pun,
jangan upload ke repo.

Di PowerShell (Windows):

```powershell
cd $HOME\Documents
keytool -genkeypair -v -keystore savesweep-release.jks -alias savesweep -keyalg RSA -keysize 4096 -validity 10000
```

- Password ketikan tidak terlihat; catat baik-baik.
- Pertanyaan identitas boleh diisi santai, negara `ID`, lalu jawab `yes`.
- Berhasil bila `savesweep-release.jks` ada di Documents.

## 5. Environment `release` dan 4 secret

1. Repo → **Settings → Environments → New environment**, nama persis
   `release`, klik **Configure environment**. Kalau sudah ada, klik namanya.
2. **Add environment secret**, buat empat secret satu-satu:

   | Name | Value |
   |---|---|
   | `ANDROID_KEYSTORE_BASE64` | hasil perintah PowerShell di bawah, paste Ctrl+V |
   | `ANDROID_KEYSTORE_PASSWORD` | password kunci yang baru dibuat |
   | `ANDROID_KEY_ALIAS` | `savesweep` |
   | `ANDROID_KEY_PASSWORD` | password yang sama |

   Perintah menyalin isi kunci (jalankan sekali saja, jangan ditempel dua kali):

   ```powershell
   [Convert]::ToBase64String([IO.File]::ReadAllBytes("$HOME\Documents\savesweep-release.jks")) | Set-Clipboard
   ```

3. Berhasil bila 4 nama secret muncul di daftar. Isinya tidak pernah
   ditampilkan lagi, itu normal.

## 6. Build semua platform sekali jalan, versi 0.1.0

Selalu **Run workflow baru**, jangan Re-run run lama yang gagal.

1. **Actions → Release (Android + Windows + Linux) → Run workflow**.
2. Version biarkan `0.1.0`, klik tombol hijau **Run workflow**.
3. Setujui environment `release` bila GitHub memintanya (untuk tanda tangan APK).
4. Tunggu job Android, Windows, Linux, lalu job draft Release semuanya hijau.

Hasilnya otomatis masuk draft Release **v0.1.0**:

- `savesweep-0.1.0-arm64.apk`
- `savesweep-0.1.0-windows-x64-setup.exe`
- `savesweep-0.1.0-linux-x86_64.AppImage`
- `savesweep-0.1.0-linux-x86_64.deb`
- `savesweep-0.1.0-linux-x86_64.rpm`
- `SHA256SUMS` gabungan

APK hanya boleh meminta izin popup SYSTEM_ALERT_WINDOW (gerbang keamanan
memeriksanya); Aksesibilitas diaktifkan pengguna sendiri di pengaturan
Android. Installer Windows tidak bertanda tangan; SmartScreen:
**More info → Run anyway**.

Workflow menolak mengupload ke Release yang sudah terbit. Bila satu platform
gagal, aset tidak dimasukkan setengah-setengah: perbaiki penyebabnya, upload
perbaikannya, lalu Run workflow baru.

## 7. Publish Release

1. Repo → **Releases** → buka draft **v0.1.0**.
2. Pastikan asetnya lengkap: APK, installer .exe, AppImage, .deb, .rpm,
   dan file SHA256SUMS gabungan.
3. Judul: `SaveSweep v0.1.0`. Deskripsi: salin dari teks siap salin
   Release (hanya bagian di bawah garis `------`).
4. Klik **Publish release**.

## 8. Pengaman setelah publik

1. Settings → General → Danger Zone → **Change visibility → Public**
   (kalau memang mau dipublikkan).
2. Settings → Environments → release → centang **Required reviewers**,
   tambahkan akunmu, Save.
3. Settings → Branches → **Add branch ruleset**: nama `main`, **Active**,
   Add target → **Include default branch**, centang hanya
   **Restrict deletions** dan **Block force pushes**.
   Jangan centang Require a pull request, nanti upload langsung terblokir.
4. Settings → **Advanced Security**: aktifkan Dependabot alerts,
   Secret scanning, Private vulnerability reporting.
5. Settings → General → Features → centang **Discussions** bila mau.
