package app.savesweep.unsaver

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast

/**
 * Native Android control screen. The user sets speed, limit, and preview
 * here, grants the two permissions with an explanation first, then shows
 * the small popup over Instagram. No script to copy anywhere.
 */
class ControlActivity : Activity() {
    private lateinit var status: TextView
    private lateinit var speedLabel: TextView
    private lateinit var limitLabel: TextView

    private fun prefs() = getSharedPreferences(SaveSweepAccessibilityService.PREFS, MODE_PRIVATE)
    private fun english(): Boolean = prefs().getString("lang", "id") == "en"
    private fun t(id: String, en: String): String = if (english()) en else id
    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val green = Color.rgb(1, 121, 111)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(20), dp(20), dp(32))
        }
        fun title(text: String, size: Float): TextView = TextView(this).apply {
            this.text = text
            textSize = size
            setTextColor(Color.rgb(23, 33, 31))
            setPadding(0, dp(14), 0, dp(6))
        }
        fun body(text: String): TextView = TextView(this).apply {
            this.text = text
            textSize = 15f
            setTextColor(Color.rgb(70, 85, 80))
        }
        fun actionButton(label: String, onClick: () -> Unit): Button = Button(this).apply {
            text = label
            isAllCaps = false
            minHeight = dp(52)
            setTextColor(Color.WHITE)
            setBackgroundColor(green)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(52)
            ).apply { topMargin = dp(10) }
            setOnClickListener { onClick() }
        }

        root.addView(title("SaveSweep", 28f))
        root.addView(body(t(
            "Atur kecepatan dan batas di sini. Sesudah itu popup kecil muncul di Instagram: Mulai, Berhenti, ⚙ untuk kembali ke aplikasi ini, dan × untuk menutup popup. Tidak ada script yang perlu disalin.",
            "Set the speed and limit here. Then a small popup appears over Instagram: Start, Stop, ⚙ to come back to this app, and × to close the popup. There is no script to copy."
        )))

        // Language
        root.addView(title(t("Bahasa", "Language"), 18f))
        val langRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val idButton = Button(this).apply {
            text = "Bahasa Indonesia"; isAllCaps = false; minHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f).apply { marginEnd = dp(8) }
            setOnClickListener {
                prefs().edit().putString("lang", "id").apply()
                recreate()
            }
        }
        val enButton = Button(this).apply {
            text = "English"; isAllCaps = false; minHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f)
            setOnClickListener {
                prefs().edit().putString("lang", "en").apply()
                recreate()
            }
        }
        langRow.addView(idButton); langRow.addView(enButton)
        root.addView(langRow)

        // Speed: base delay 1.5-8.0s, actual delay random base..base+2s.
        root.addView(title(t("Kecepatan unsave", "Unsave speed"), 18f))
        speedLabel = body("")
        root.addView(speedLabel)
        val speedBar = SeekBar(this).apply {
            max = 13 // 1.5 + 13*0.5 = 8.0 seconds
            val savedMin = prefs().getLong("delayMinMs", 2500L)
            progress = (((savedMin - 1500L) / 500L).toInt()).coerceIn(0, 13)
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(bar: SeekBar?, value: Int, fromUser: Boolean) {
                    saveSpeed(value)
                }
                override fun onStartTrackingTouch(bar: SeekBar?) { }
                override fun onStopTrackingTouch(bar: SeekBar?) { }
            })
        }
        root.addView(speedBar)
        saveSpeed(speedBar.progress)
        root.addView(body(t(
            "Geser ke kiri lebih cepat, ke kanan lebih lambat. Jeda sebenarnya acak supaya tidak seperti robot, dan tidak pernah di bawah 1,5 detik.",
            "Left is faster, right is slower. The real delay is random so it does not look robotic, and never under 1.5 seconds."
        )))

        // Limit
        root.addView(title(t("Batas per sesi", "Limit per session"), 18f))
        limitLabel = body("")
        root.addView(limitLabel)
        val limitBar = SeekBar(this).apply {
            max = 99
            progress = (prefs().getInt("limit", 20) - 1).coerceIn(0, 99)
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(bar: SeekBar?, value: Int, fromUser: Boolean) {
                    val limit = value + 1
                    prefs().edit().putInt("limit", limit).apply()
                    limitLabel.text = t("$limit postingan", "$limit posts")
                }
                override fun onStartTrackingTouch(bar: SeekBar?) { }
                override fun onStopTrackingTouch(bar: SeekBar?) { }
            })
        }
        root.addView(limitBar)
        limitLabel.text = t(
            "${limitBar.progress + 1} postingan",
            "${limitBar.progress + 1} posts"
        )

        // Preview
        val previewSwitch = Switch(this).apply {
            text = t(
                "Mode pratinjau (tidak meng-unsave apa pun)",
                "Preview mode (unsaves nothing)"
            )
            textSize = 16f
            minHeight = dp(52)
            isChecked = prefs().getBoolean("preview", true)
            setOnCheckedChangeListener { _, checked ->
                prefs().edit().putBoolean("preview", checked).apply()
                refreshStatus()
            }
        }
        root.addView(previewSwitch)
        root.addView(body(t(
            "Biarkan menyala untuk percobaan pertama. Matikan hanya bila sudah yakin, karena unsave tidak bisa dibatalkan otomatis.",
            "Leave it on for the first try. Turn it off only when you are sure, because unsaving cannot be undone automatically."
        )))

        // Permissions + actions
        root.addView(title(t("Izin yang dibutuhkan", "Permissions needed"), 18f))
        status = body("")
        root.addView(status)
        root.addView(actionButton(t(
            "1. Izinkan popup di atas Instagram",
            "1. Allow the popup over Instagram"
        )) { explainOverlayPermission() })
        root.addView(actionButton(t(
            "2. Aktifkan Aksesibilitas SaveSweep",
            "2. Turn on SaveSweep Accessibility"
        )) { explainAccessibilityPermission() })
        root.addView(actionButton(t(
            "Tampilkan popup lalu buka Instagram",
            "Show the popup and open Instagram"
        )) { showPopupAndOpenInstagram() })
        root.addView(actionButton(t("Sembunyikan popup", "Hide the popup")) {
            sendBroadcast(Intent(SaveSweepAccessibilityService.ACTION_HIDE).setPackage(packageName))
            Toast.makeText(this, t("Popup disembunyikan.", "Popup hidden."), Toast.LENGTH_SHORT).show()
        })
        root.addView(actionButton(t("Bagikan log terakhir", "Share the last log")) {
            val log = prefs().getString("log", "") ?: ""
            if (log.isBlank()) {
                Toast.makeText(this, t("Log masih kosong.", "The log is still empty."), Toast.LENGTH_SHORT).show()
            } else {
                val share = Intent(Intent.ACTION_SEND).apply {
                    type = "text/plain"
                    putExtra(Intent.EXTRA_TEXT, log)
                }
                startActivity(Intent.createChooser(share, t("Bagikan log SaveSweep", "Share SaveSweep log")))
            }
        })

        root.addView(title(t("Cara pakai", "How to use"), 18f))
        root.addView(body(t(
            "1. Atur kecepatan, batas, dan pratinjau di atas.\n" +
                "2. Beri dua izin di atas. Popup hanya tampil saat Instagram di depan.\n" +
                "3. Tekan “Tampilkan popup lalu buka Instagram”.\n" +
                "4. Di Instagram buka Profil → Tersimpan. Popup kecil muncul di layar.\n" +
                "5. Tekan Mulai. SaveSweep mengecek dulu halaman Tersimpan, lalu membuka postingan satu persatu dan melepas simpanannya.\n" +
                "6. Berhenti menghentikan saat itu juga. ⚙ berhenti lalu kembali ke aplikasi ini. × berhenti dan menghilangkan popup.\n\n" +
                "SaveSweep tidak pernah meminta password, cookie, atau token. Otomasi tetap berisiko pembatasan akun, jadi mulai dari pratinjau dan batas kecil.",
            "1. Set speed, limit, and preview above.\n" +
                "2. Grant the two permissions above. The popup only shows while Instagram is in front.\n" +
                "3. Press “Show the popup and open Instagram”.\n" +
                "4. In Instagram open Profile → Saved. The small popup appears.\n" +
                "5. Press Start. SaveSweep checks the Saved page first, then opens posts one by one and unsaves them.\n" +
                "6. Stop halts immediately. ⚙ stops and returns to this app. × stops and removes the popup.\n\n" +
                "SaveSweep never asks for your password, cookies, or token. Automation still risks account restrictions, so start with preview and a small limit."
        )))

        setContentView(ScrollView(this).apply { addView(root) })
        refreshStatus()
    }

    override fun onResume() {
        super.onResume()
        if (::status.isInitialized) refreshStatus()
    }

    private fun saveSpeed(progress: Int) {
        val minMs = 1500L + progress * 500L
        val maxMs = minMs + 2000L
        prefs().edit().putLong("delayMinMs", minMs).putLong("delayMaxMs", maxMs).apply()
        if (::speedLabel.isInitialized) {
            speedLabel.text = t(
                "Jeda ${minMs / 1000.0}–${maxMs / 1000.0} detik antar postingan",
                "Delay ${minMs / 1000.0}–${maxMs / 1000.0} seconds between posts"
            )
        }
    }

    private fun overlayGranted(): Boolean = Settings.canDrawOverlays(this)

    private fun accessibilityGranted(): Boolean {
        val enabled = Settings.Secure.getString(
            contentResolver, Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES
        ) ?: return false
        return enabled.split(':').any {
            it.equals("$packageName/${SaveSweepAccessibilityService::class.java.name}", true) ||
                it.contains(packageName)
        }
    }

    private fun refreshStatus() {
        val popup = if (overlayGranted()) "✓" else "○"
        val access = if (accessibilityGranted()) "✓" else "○"
        val preview = prefs().getBoolean("preview", true)
        status.text = t(
            "$popup Izin popup  •  $access Aksesibilitas  •  Pratinjau ${if (preview) "menyala" else "mati"}",
            "$popup Popup permission  •  $access Accessibility  •  Preview ${if (preview) "on" else "off"}"
        )
    }

    private fun explainOverlayPermission() {
        AlertDialog.Builder(this)
            .setTitle(t("Izinkan popup SaveSweep?", "Allow the SaveSweep popup?"))
            .setMessage(t(
                "Android akan membuka pengaturan “Tampil di atas aplikasi lain”. Izinkan SaveSweep supaya popup kecil Mulai / Berhenti / ⚙ / × bisa tampil di atas Instagram. Popup hanya tampil saat Instagram di depan, dan × menghilangkannya.",
                "Android will open the “Display over other apps” setting. Allow SaveSweep so the small Start / Stop / ⚙ / × popup can appear over Instagram. The popup only shows while Instagram is in front, and × removes it."
            ))
            .setPositiveButton(t("Buka pengaturan", "Open settings")) { _, _ ->
                val intent = Intent(
                    Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
                    Uri.parse("package:$packageName")
                )
                startActivity(intent)
            }
            .setNegativeButton(t("Nanti saja", "Not now"), null)
            .show()
    }

    private fun explainAccessibilityPermission() {
        AlertDialog.Builder(this)
            .setTitle(t("Aktifkan Aksesibilitas SaveSweep?", "Turn on SaveSweep Accessibility?"))
            .setMessage(t(
                "Aksesibilitas dipakai hanya untuk mengecek halaman Tersimpan Instagram dan mengklik ikon simpan satu persatu sesudah kamu menekan Mulai. Di aplikasi lain SaveSweep hanya melihat nama aplikasinya supaya popup bersembunyi. Ia tidak membaca password dan berhenti sendiri bila ada peringatan Instagram.",
                "Accessibility is used only to check Instagram's Saved page and tap the save icon one by one after you press Start. In other apps SaveSweep only sees the app name so the popup can hide. It does not read passwords and stops itself if Instagram shows a warning."
            ))
            .setPositiveButton(t("Buka pengaturan", "Open settings")) { _, _ ->
                startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
            }
            .setNegativeButton(t("Nanti saja", "Not now"), null)
            .show()
    }

    private fun showPopupAndOpenInstagram() {
        if (!overlayGranted()) {
            explainOverlayPermission()
            return
        }
        if (!accessibilityGranted()) {
            explainAccessibilityPermission()
            return
        }
        sendBroadcast(Intent(SaveSweepAccessibilityService.ACTION_SHOW).setPackage(packageName))
        val launch = packageManager.getLaunchIntentForPackage(
            SaveSweepAccessibilityService.INSTAGRAM_PACKAGE
        )
        if (launch == null) {
            Toast.makeText(
                this,
                t("Instagram tidak ditemukan di HP ini.", "Instagram was not found on this phone."),
                Toast.LENGTH_LONG
            ).show()
            return
        }
        startActivity(launch)
        Toast.makeText(
            this,
            t("Buka Profil → Tersimpan, lalu tekan Mulai di popup.", "Open Profile → Saved, then press Start in the popup."),
            Toast.LENGTH_LONG
        ).show()
    }
}
