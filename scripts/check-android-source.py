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
perms = [x.get(NS + "name") for x in main.findall("uses-permission")]
need(perms == ["android.permission.SYSTEM_ALERT_WINDOW"],
     f"hanya izin popup SYSTEM_ALERT_WINDOW (ditemukan {perms})")
need(main.find("uses-feature") is None, "tanpa uses-feature (Android TV dihapus)")
need(app.get(NS + "allowBackup") == "false", 'allowBackup="false"')
exp = [c.get(NS + "name") for c in app if c.get(NS + "exported") == "true"]
need(sorted(exp) == [".MainActivity", ".SaveSweepAccessibilityService"],
     f"exported hanya MainActivity + AccessibilityService (ditemukan {exp})")
svc = [c for c in app if c.tag == "service" and c.get(NS + "name") == ".SaveSweepAccessibilityService"]
need(len(svc) == 1 and svc[0].get(NS + "permission") == "android.permission.BIND_ACCESSIBILITY_SERVICE",
     "AccessibilityService terikat izin BIND_ACCESSIBILITY_SERVICE")
ctrl = [c for c in app if c.tag == "activity" and c.get(NS + "name") == ".ControlActivity"]
need(len(ctrl) == 1 and ctrl[0].get(NS + "exported") == "false",
     "ControlActivity tidak exported")
recv = [c for c in app if c.tag == "receiver" and c.get(NS + "name") == "androidx.profileinstaller.ProfileInstallReceiver"]
need(len(recv) == 1 and recv[0].get(NS + "exported") == "false"
     and "android:exported" in (recv[0].get(TOOLS + "replace") or ""),
     'ProfileInstallReceiver exported="false" + tools:replace="android:exported"')
paths = ET.parse(SRC / "main/res/xml/file_paths.xml").getroot()
need(all(p.tag == "cache-path" for p in paths), "FileProvider tidak membuka penyimpanan eksternal/root")
dbg = ET.parse(SRC / "debug/AndroidManifest.xml").getroot()
need([p.get(NS + "name") for p in dbg.findall("uses-permission")] == ["android.permission.INTERNET"], "INTERNET hanya di overlay debug")
sys.exit(1 if bad else 0)
