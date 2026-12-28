#!/usr/bin/env python3
"""Pasang bagian Android native SaveSweep ke proyek hasil `tauri android init`.

Idempoten. Menyalin Kotlin popup/aksesibilitas dari android-native/, lalu
menambah ke manifest: izin tampil di atas aplikasi lain (popup kecil),
ControlActivity (tidak exported), dan AccessibilityService (exported dengan
izin BIND_ACCESSIBILITY_SERVICE, hanya sistem yang bisa mengikatnya).
Tidak ada izin internet dan tidak ada script yang disalin pengguna.
"""
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "android-native"
ANDROID = ROOT / "src-tauri/gen/android/app/src/main"
MANIFEST = ANDROID / "AndroidManifest.xml"
PACKAGE_DIR = ANDROID / "java/app/savesweep/unsaver"

if not MANIFEST.exists():
    sys.exit("Manifest tidak ditemukan. Jalankan dulu: npm run tauri android init")

PACKAGE_DIR.mkdir(parents=True, exist_ok=True)
for name in ("SaveSweepAccessibilityService.kt", "ControlActivity.kt", "MainActivity.kt"):
    shutil.copyfile(SRC / name, PACKAGE_DIR / name)

xml_dir = ANDROID / "res/xml"
xml_dir.mkdir(parents=True, exist_ok=True)
shutil.copyfile(SRC / "accessibility_service_config.xml",
                xml_dir / "accessibility_service_config.xml")

values_dir = ANDROID / "res/values"
values_dir.mkdir(parents=True, exist_ok=True)
(values_dir / "savesweep_strings.xml").write_text(
    '<?xml version="1.0" encoding="utf-8"?>\n'
    "<resources>\n"
    '    <string name="savesweep_accessibility_description">'
    "SaveSweep mengecek halaman Tersimpan Instagram dan melepas postingan "
    "satu persatu sesudah kamu menekan Mulai di popup. Di aplikasi lain ia "
    "hanya melihat nama aplikasinya supaya popup bersembunyi."
    "</string>\n"
    '    <string name="savesweep_accessibility_label">SaveSweep</string>\n'
    "</resources>\n"
)

m = MANIFEST.read_text()
if "android.permission.SYSTEM_ALERT_WINDOW" not in m:
    m = m.replace(
        "<application",
        '<uses-permission android:name="android.permission.SYSTEM_ALERT_WINDOW" />\n\n    <application',
        1,
    )

CONTROL = ('<activity android:name=".ControlActivity" android:exported="false" '
           'android:label="SaveSweep" />')
if ".ControlActivity" not in m:
    m = m.replace("</application>", f"        {CONTROL}\n    </application>", 1)

SERVICE = """<service
            android:name=".SaveSweepAccessibilityService"
            android:exported="true"
            android:label="@string/savesweep_accessibility_label"
            android:permission="android.permission.BIND_ACCESSIBILITY_SERVICE">
            <intent-filter>
                <action android:name="android.accessibilityservice.AccessibilityService" />
            </intent-filter>
            <meta-data
                android:name="android.accessibilityservice"
                android:resource="@xml/accessibility_service_config" />
        </service>"""
if ".SaveSweepAccessibilityService" not in m:
    m = m.replace("</application>", f"        {SERVICE}\n    </application>", 1)

MANIFEST.write_text(m)
print("Android native SaveSweep terpasang: popup, kontrol, aksesibilitas")
