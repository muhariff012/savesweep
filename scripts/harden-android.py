#!/usr/bin/env python3
"""Mengeraskan proyek Android hasil `tauri android init`. Idempoten. Dijalankan otomatis oleh workflow rilis.
 - hapus izin INTERNET (SaveSweep tidak butuh jaringan); varian debug mendapat overlay sendiri
 - hapus dukungan Android TV; allowBackup="false"; rilis: cleartext ditolak + hanya CA sistem
 - persempit FileProvider (template membuka SELURUH penyimpanan eksternal dan cache)
 - tutup ProfileInstallReceiver bawaan Gradle (exported=false + tools:replace) agar hanya MainActivity yang terbuka"""
import re, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
A = ROOT / "src-tauri/gen/android/app/src"
MAIN = A / "main/AndroidManifest.xml"
if not MAIN.exists(): sys.exit("Manifest tidak ditemukan. Jalankan dulu: npm run tauri android init")
def write(p, t): p.parent.mkdir(parents=True, exist_ok=True); p.write_text(t)
m = MAIN.read_text()
m = re.sub(r'[ \t]*<uses-permission android:name="android\.permission\.INTERNET" />\n\n?', "", m)
m = re.sub(r'[ \t]*<!-- AndroidTV support -->\n[ \t]*<uses-feature android:name="android\.software\.leanback"[^>]*/>\n\n?', "", m)
m = re.sub(r'[ \t]*<!-- AndroidTV support -->\n[ \t]*<category android:name="android\.intent\.category\.LEANBACK_LAUNCHER" />\n', "", m)
if "android:allowBackup" not in m:
    m = m.replace("<application\n", '<application\n        android:allowBackup="false"\n', 1)
else:
    m = re.sub(r'android:allowBackup="[^"]*"', 'android:allowBackup="false"', m, count=1)
if "xmlns:tools" not in m: m = m.replace('xmlns:android="http://schemas.android.com/apk/res/android"', 'xmlns:android="http://schemas.android.com/apk/res/android"\n    xmlns:tools="http://schemas.android.com/tools"', 1)
RECEIVER_NAME = "androidx.profileinstaller.ProfileInstallReceiver"
RECEIVER = (
    f'<receiver android:name="{RECEIVER_NAME}" android:exported="false" '
    'tools:replace="android:exported" tools:node="merge" />'
)
receiver_pattern = re.compile(
    r'<receiver\b(?=[^>]*android:name="'
    + re.escape(RECEIVER_NAME)
    + r'"[^>]*)[^>]*/>',
    re.ASCII,
)
if receiver_pattern.search(m):
    # Manifest hasil pengerasan versi lama: ganti deklarasi receiver yang ada
    # agar di seluruh case selalu menutup konflik exported dengan dependency.
    m = receiver_pattern.sub(RECEIVER, m, count=1)
else:
    if "</application>" not in m:
        sys.exit("Application manifest tidak memiliki elemen </application>")
    m = m.replace("</application>", f'        {RECEIVER}\n    </application>', 1)
write(MAIN, m)
write(A / "debug/AndroidManifest.xml", '<?xml version="1.0" encoding="utf-8"?>\n<manifest xmlns:android="http://schemas.android.com/apk/res/android">\n    <uses-permission android:name="android.permission.INTERNET" />\n</manifest>\n')
write(A / "release/AndroidManifest.xml", (
    '<?xml version="1.0" encoding="utf-8"?>\n'
    '<manifest xmlns:android="http://schemas.android.com/apk/res/android"\n'
    '    xmlns:tools="http://schemas.android.com/tools">\n'
    '    <application android:networkSecurityConfig="@xml/network_security_config">\n'
    f'        {RECEIVER}\n'
    '    </application>\n'
    '</manifest>\n'
))
write(A / "release/res/xml/network_security_config.xml", '<?xml version="1.0" encoding="utf-8"?>\n<network-security-config>\n    <base-config cleartextTrafficPermitted="false"><trust-anchors><certificates src="system" /></trust-anchors></base-config>\n</network-security-config>\n')
write(A / "main/res/xml/file_paths.xml", '<?xml version="1.0" encoding="utf-8"?>\n<paths xmlns:android="http://schemas.android.com/apk/res/android">\n    <cache-path name="shared_cache" path="shared/" />\n</paths>\n')
print("pengerasan Android selesai")
