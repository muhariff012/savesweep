#!/usr/bin/env python3
"""Kebijakan izin sebagai kode: gagal bila manifest sumber meminta izin, atau membuka komponen/berkas berlebih."""
import sys, xml.etree.ElementTree as ET
from pathlib import Path
SRC = Path(__file__).resolve().parent.parent / "src-tauri/gen/android/app/src"
NS = "{http://schemas.android.com/apk/res/android}"
TOOLS = "{http://schemas.android.com/tools}"
bad = []
def need(c, m): (None if c else bad.append(m)); print(("ok    " if c else "GAGAL ") + m)
main = ET.parse(SRC / "main/AndroidManifest.xml").getroot(); app = main.find("application")
need(main.findall("uses-permission") == [], "manifest utama tanpa <uses-permission>")
need(main.find("uses-feature") is None, "tanpa uses-feature (Android TV dihapus)")
need(app.get(NS + "allowBackup") == "false", 'allowBackup="false"')
exp = [c.get(NS + "name") for c in app if c.get(NS + "exported") == "true"]
need(exp == [".MainActivity"], f"hanya MainActivity exported (ditemukan {exp})")
recv = [c for c in app if c.tag == "receiver" and c.get(NS + "name") == "androidx.profileinstaller.ProfileInstallReceiver"]
need(len(recv) == 1 and recv[0].get(NS + "exported") == "false"
     and "android:exported" in (recv[0].get(TOOLS + "replace") or ""),
     'ProfileInstallReceiver exported="false" + tools:replace="android:exported"')
paths = ET.parse(SRC / "main/res/xml/file_paths.xml").getroot()
need(all(p.tag == "cache-path" for p in paths), "FileProvider tidak membuka penyimpanan eksternal/root")
dbg = ET.parse(SRC / "debug/AndroidManifest.xml").getroot()
need([p.get(NS + "name") for p in dbg.findall("uses-permission")] == ["android.permission.INTERNET"], "INTERNET hanya di overlay debug")
rel = ET.parse(SRC / "release/AndroidManifest.xml").getroot()
rel_app = rel.find("application")
rel_recv = [c for c in rel_app if c.tag == "receiver" and c.get(NS + "name") == "androidx.profileinstaller.ProfileInstallReceiver"]
need(len(rel_recv) == 1 and rel_recv[0].get(NS + "exported") == "false"
     and "android:exported" in (rel_recv[0].get(TOOLS + "replace") or ""),
     'overlay rilis menutup ProfileInstallReceiver dengan tools:replace')
sys.exit(1 if bad else 0)
