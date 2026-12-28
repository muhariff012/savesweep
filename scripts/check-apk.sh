#!/usr/bin/env bash
# Gerbang APK rilis SaveSweep: satu-satunya izin yang boleh adalah popup
# SYSTEM_ALERT_WINDOW (tanpa internet/notifikasi), komponen exported maksimal 2
# (launcher + AccessibilityService), tidak debuggable, batas ukuran.
# Memeriksa manifest HASIL MERGE di dalam APK, jadi izin dari pustaka pun tertangkap.
set -euo pipefail
APK="${1:?pemakaian: check-apk.sh app.apk [batas_KB]}"; LIMIT="${2:-30720}"
AAPT2="$(ls -d "${ANDROID_HOME:?set ANDROID_HOME}"/build-tools/*/aapt2 | sort -V | tail -1)"
PERMS="$("$AAPT2" dump permissions "$APK" | grep -E '^uses-permission' | sed -E "s/.*name='([^']+)'.*/\1/" | grep -v 'DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION' || true)"
ALLOWED="android.permission.SYSTEM_ALERT_WINDOW"
BAD=""
for perm in $PERMS; do case " $ALLOWED " in *" $perm "*) ;; *) BAD="$BAD $perm";; esac; done
[ -z "$BAD" ] || { echo "izin terlarang:$BAD"; echo "GAGAL: APK meminta izin di luar popup SYSTEM_ALERT_WINDOW"; exit 1; }
echo "OK: izin hanya popup (${PERMS:-tidak ada})"
XMLTREE="$("$AAPT2" dump xmltree --file AndroidManifest.xml "$APK")"
echo "$XMLTREE" | grep -B5 'exported.*=true' | grep -E 'E: (activity|receiver|service|provider)|android:name' || true
EXP="$(echo "$XMLTREE" | grep -c 'exported.*=true' || true)"
[ "$EXP" -le 2 ] || { echo "GAGAL: $EXP komponen exported"; exit 1; }; echo "OK: komponen exported = $EXP (maksimal 2: launcher + AccessibilityService)"
"$AAPT2" dump badging "$APK" | grep -q application-debuggable && { echo "GAGAL: debuggable"; exit 1; }; echo "OK: tidak debuggable"
echo "$XMLTREE" | grep -q 'allowBackup.*=true' && { echo "GAGAL: allowBackup aktif"; exit 1; }; echo "OK: allowBackup mati"
echo "$XMLTREE" | grep -q 'usesCleartextTraffic.*=true' && { echo "GAGAL: cleartext diizinkan"; exit 1; }; echo "OK: cleartext ditolak"
KB=$(( $(stat -c %s "$APK") / 1024 )); echo "ukuran: ${KB} KB (batas ${LIMIT} KB)"
[ "$KB" -le "$LIMIT" ] || { echo "GAGAL: melebihi batas ukuran"; exit 1; }; echo "SEMUA LULUS"
