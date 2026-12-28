package app.savesweep.unsaver

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.graphics.Color
import android.graphics.Path
import android.graphics.PixelFormat
import android.graphics.Rect
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.view.Gravity
import android.view.MotionEvent
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.max
import kotlin.random.Random

/**
 * SaveSweep Android engine.
 *
 * Privacy boundary: this service only reads the window when Instagram is in
 * the foreground. For every other app it only looks at the package name so
 * the popup can hide itself. It never reads passwords, cookies, or tokens,
 * and it only clicks on Instagram's Saved page after the user presses Start.
 */
class SaveSweepAccessibilityService : AccessibilityService() {
    private val handler = Handler(Looper.getMainLooper())
    private var windowManager: WindowManager? = null
    private var popup: LinearLayout? = null
    private var popupParams: WindowManager.LayoutParams? = null
    private var statusView: TextView? = null
    private var startButton: Button? = null
    private var stopButton: Button? = null

    private var popupEnabled = false
    private var foregroundPackage: String? = null
    private var running = false
    private var count = 0
    private var phase = Phase.IDLE
    private val failedSignatures = mutableSetOf<String>()
    private var currentSignature: String? = null

    private enum class Phase { IDLE, WAIT_POST, WAIT_VERIFY, WAIT_BACK }

    private val receiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            when (intent?.action) {
                ACTION_SHOW -> {
                    popupEnabled = true
                    refreshTexts()
                    updatePopupVisibility()
                }
                ACTION_HIDE -> {
                    stopSession(statusText("Popup disembunyikan.", "Popup hidden."))
                    popupEnabled = false
                    updatePopupVisibility()
                }
            }
        }
    }

    override fun onServiceConnected() {
        super.onServiceConnected()
        windowManager = getSystemService(WINDOW_SERVICE) as WindowManager
        val filter = IntentFilter().apply {
            addAction(ACTION_SHOW)
            addAction(ACTION_HIDE)
        }
        if (Build.VERSION.SDK_INT >= 33) {
            registerReceiver(receiver, filter, RECEIVER_NOT_EXPORTED)
        } else {
            @Suppress("UnspecifiedRegisterReceiverFlag")
            registerReceiver(receiver, filter)
        }
    }

    override fun onDestroy() {
        stopSession(null)
        removePopup()
        try { unregisterReceiver(receiver) } catch (_: Exception) { }
        super.onDestroy()
    }

    override fun onInterrupt() {
        stopSession(statusText("Dihentikan oleh sistem.", "Stopped by the system."))
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        val pkg = event?.packageName?.toString() ?: return
        if (event.eventType == AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED) {
            foregroundPackage = pkg
            if (pkg != INSTAGRAM_PACKAGE && running) {
                stopSession(statusText(
                    "Berhenti: kamu keluar dari Instagram.",
                    "Stopped: you left Instagram."
                ))
            }
            updatePopupVisibility()
        }
    }

    // ---------- popup ----------

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    private fun buildPopup(): LinearLayout {
        val green = Color.rgb(1, 121, 111)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(12), dp(10), dp(12), dp(10))
            background = GradientDrawable().apply {
                setColor(green)
                cornerRadius = dp(16).toFloat()
            }
            elevation = dp(8).toFloat()
        }
        statusView = TextView(this).apply {
            setTextColor(Color.WHITE)
            textSize = 14f
            setPadding(0, 0, 0, dp(8))
        }
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        fun makeButton(label: String, weight: Float): Button = Button(this).apply {
            text = label
            isAllCaps = false
            textSize = 14f
            minHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(0, dp(48), weight).apply {
                marginEnd = dp(6)
            }
            background = GradientDrawable().apply {
                setColor(Color.WHITE)
                cornerRadius = dp(10).toFloat()
            }
            setTextColor(green)
        }
        startButton = makeButton(startLabel(), 1.2f).apply {
            setOnClickListener { startSession() }
        }
        stopButton = makeButton(stopLabel(), 1.2f).apply {
            isEnabled = false
            alpha = 0.55f
            setOnClickListener {
                stopSession(statusText(
                    "Berhenti. Tidak ada klik lagi.",
                    "Stopped. No more clicks."
                ))
            }
        }
        val settingsButton = makeButton("⚙", 0.7f).apply {
            contentDescription = statusText(
                "Pengaturan, kembali ke aplikasi SaveSweep",
                "Settings, back to the SaveSweep app"
            )
            setOnClickListener {
                stopSession(statusText(
                    "Berhenti. Membuka SaveSweep…",
                    "Stopped. Opening SaveSweep…"
                ))
                val intent = Intent(this@SaveSweepAccessibilityService, MainActivity::class.java).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                }
                startActivity(intent)
            }
        }
        val closeButton = makeButton("×", 0.7f).apply {
            textSize = 20f
            (layoutParams as LinearLayout.LayoutParams).marginEnd = 0
            contentDescription = statusText("Tutup popup SaveSweep", "Close SaveSweep popup")
            setOnClickListener {
                stopSession(null)
                popupEnabled = false
                updatePopupVisibility()
            }
        }
        row.addView(startButton)
        row.addView(stopButton)
        row.addView(settingsButton)
        row.addView(closeButton)
        root.addView(statusView)
        root.addView(row)
        statusView?.text = readyText()

        // Drag the small popup by its body; buttons keep their own clicks.
        var downX = 0f
        var downY = 0f
        var startX = 0
        var startY = 0
        root.setOnTouchListener { _, motion ->
            val params = popupParams ?: return@setOnTouchListener false
            when (motion.action) {
                MotionEvent.ACTION_DOWN -> {
                    downX = motion.rawX; downY = motion.rawY
                    startX = params.x; startY = params.y
                    true
                }
                MotionEvent.ACTION_MOVE -> {
                    params.x = startX + (motion.rawX - downX).toInt()
                    params.y = max(0, startY + (motion.rawY - downY).toInt())
                    try { windowManager?.updateViewLayout(root, params) } catch (_: Exception) { }
                    true
                }
                else -> false
            }
        }
        return root
    }

    private fun updatePopupVisibility() {
        val shouldShow = popupEnabled &&
            foregroundPackage == INSTAGRAM_PACKAGE &&
            Settings.canDrawOverlays(this)
        if (shouldShow && popup == null) {
            val view = buildPopup()
            val params = WindowManager.LayoutParams(
                dp(312),
                WindowManager.LayoutParams.WRAP_CONTENT,
                WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
                WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
                PixelFormat.TRANSLUCENT
            ).apply {
                gravity = Gravity.TOP or Gravity.START
                x = dp(16)
                y = dp(96)
            }
            popup = view
            popupParams = params
            try {
                windowManager?.addView(view, params)
            } catch (_: Exception) {
                popup = null
                popupParams = null
            }
        } else if (!shouldShow) {
            removePopup()
        }
    }

    private fun removePopup() {
        popup?.let { view ->
            try { windowManager?.removeView(view) } catch (_: Exception) { }
        }
        popup = null
        popupParams = null
        statusView = null
        startButton = null
        stopButton = null
    }

    private fun refreshTexts() {
        startButton?.text = startLabel()
        stopButton?.text = stopLabel()
        if (!running) statusView?.text = readyText()
    }

    private fun setStatus(text: String) {
        statusView?.text = text
    }

    private fun setRunningUi(isRunning: Boolean) {
        startButton?.isEnabled = !isRunning
        startButton?.alpha = if (isRunning) 0.55f else 1f
        stopButton?.isEnabled = isRunning
        stopButton?.alpha = if (isRunning) 1f else 0.55f
    }

    // ---------- settings / language ----------

    private fun prefs() = getSharedPreferences(PREFS, MODE_PRIVATE)
    private fun english(): Boolean = prefs().getString("lang", "id") == "en"
    private fun statusText(id: String, en: String): String = if (english()) en else id
    private fun startLabel(): String = statusText("Mulai", "Start")
    private fun stopLabel(): String = statusText("Berhenti", "Stop")
    private fun readyText(): String {
        val preview = prefs().getBoolean("preview", true)
        return if (preview) {
            statusText(
                "Pratinjau menyala: tidak ada yang di-unsave. Buka Profil → Tersimpan, lalu tekan Mulai.",
                "Preview is on: nothing will be unsaved. Open Profile → Saved, then press Start."
            )
        } else {
            statusText(
                "Mode sungguhan. Buka Profil → Tersimpan, lalu tekan Mulai.",
                "Real mode. Open Profile → Saved, then press Start."
            )
        }
    }

    private fun appendLog(line: String) {
        val old = prefs().getString("log", "") ?: ""
        val next = (old + line + "\n").takeLast(12000)
        prefs().edit().putString("log", next).apply()
    }

    // ---------- session ----------

    private fun startSession() {
        if (running) return
        val root = rootInActiveWindow
        if (root == null || root.packageName?.toString() != INSTAGRAM_PACKAGE) {
            setStatus(statusText(
                "Buka Instagram dulu, lalu Profil → Tersimpan.",
                "Open Instagram first, then Profile → Saved."
            ))
            return
        }
        if (hasWarning(root)) {
            setStatus(statusText(
                "Ada peringatan Instagram. SaveSweep tidak mulai.",
                "Instagram is showing a warning. SaveSweep will not start."
            ))
            return
        }
        if (!isSavedPage(root)) {
            setStatus(statusText(
                "Ini belum halaman Tersimpan. Buka Profil → Tersimpan, lalu tekan Mulai lagi.",
                "This is not the Saved page yet. Open Profile → Saved, then press Start again."
            ))
            return
        }
        count = 0
        failedSignatures.clear()
        currentSignature = null
        running = true
        phase = Phase.IDLE
        setRunningUi(true)
        if (prefs().getBoolean("preview", true)) {
            val visible = thumbnails(root).size
            val limit = prefs().getInt("limit", 20)
            count = minOf(visible, limit)
            appendLog(statusText(
                "pratinjau\t$count postingan terlihat, tidak di-unsave",
                "preview\t$count posts visible, none unsaved"
            ))
            finishSession(statusText(
                "Pratinjau selesai: $count postingan terlihat. Tidak ada yang di-unsave. Matikan pratinjau di ⚙ bila sudah yakin.",
                "Preview done: $count posts visible. Nothing was unsaved. Turn preview off in ⚙ when you are sure."
            ))
            return
        }
        setStatus(statusText("Mulai. Membuka postingan pertama…", "Starting. Opening the first post…"))
        handler.postDelayed({ step() }, 600)
    }

    private fun stopSession(message: String?) {
        running = false
        phase = Phase.IDLE
        handler.removeCallbacksAndMessages(null)
        setRunningUi(false)
        if (message != null) setStatus(message)
    }

    private fun finishSession(message: String) {
        running = false
        phase = Phase.IDLE
        handler.removeCallbacksAndMessages(null)
        setRunningUi(false)
        setStatus(message)
    }

    private fun step() {
        if (!running) return
        val limit = prefs().getInt("limit", 20).coerceIn(1, 100)
        if (count >= limit) {
            finishSession(statusText(
                "Selesai: batas sesi $count dari $limit tercapai. Tekan × untuk menutup popup.",
                "Done: session limit $count of $limit reached. Press × to close the popup."
            ))
            return
        }
        val root = rootInActiveWindow
        if (root == null || root.packageName?.toString() != INSTAGRAM_PACKAGE) {
            stopSession(statusText("Berhenti: Instagram tidak di depan.", "Stopped: Instagram is not in front."))
            return
        }
        if (hasWarning(root)) {
            finishSession(statusText(
                "Berhenti otomatis: ada peringatan/captcha Instagram. Sudah terlepas $count.",
                "Stopped automatically: Instagram warning/captcha. Unsaved so far: $count."
            ))
            return
        }
        if (!isSavedPage(root)) {
            // We may still be returning from a post; give Instagram a moment.
            handler.postDelayed({
                if (!running) return@postDelayed
                val again = rootInActiveWindow
                if (again == null || !isSavedPage(again)) {
                    stopSession(statusText(
                        "Berhenti: halaman Tersimpan tidak terdeteksi lagi.",
                        "Stopped: the Saved page is no longer detected."
                    ))
                } else {
                    step()
                }
            }, 1200)
            return
        }
        val thumbs = thumbnails(root).filter { signature(it) !in failedSignatures }
        if (thumbs.isEmpty()) {
            finishSession(statusText(
                "Selesai: tidak ada postingan tersimpan lain yang terlihat. Terlepas $count. Gulir halaman lalu Mulai lagi bila masih ada.",
                "Done: no more saved posts are visible. Unsaved: $count. Scroll, then press Start again if there are more."
            ))
            return
        }
        val target = thumbs.first()
        currentSignature = signature(target)
        setStatus(statusText(
            "Membuka postingan ${count + 1} dari $limit…",
            "Opening post ${count + 1} of $limit…"
        ))
        if (!clickNode(target)) {
            currentSignature?.let { failedSignatures.add(it) }
            handler.postDelayed({ step() }, 800)
            return
        }
        phase = Phase.WAIT_POST
        handler.postDelayed({ waitForPost(0) }, 1300)
    }

    private fun waitForPost(attempt: Int) {
        if (!running || phase != Phase.WAIT_POST) return
        val root = rootInActiveWindow
        if (root != null && root.packageName?.toString() == INSTAGRAM_PACKAGE) {
            if (hasWarning(root)) {
                finishSession(statusText(
                    "Berhenti otomatis: ada peringatan/captcha Instagram.",
                    "Stopped automatically: Instagram warning/captcha."
                ))
                return
            }
            val remove = findByLabels(root, REMOVE_LABELS)
            if (remove != null) {
                if (clickNode(remove)) {
                    phase = Phase.WAIT_VERIFY
                    handler.postDelayed({ verifyUnsaved(0) }, 1100)
                } else {
                    skipCurrent(statusText(
                        "Ikon hapus tidak bisa diklik, postingan dilewati.",
                        "The remove icon could not be clicked; post skipped."
                    ))
                }
                return
            }
            if (findByLabels(root, SAVE_LABELS) != null) {
                skipCurrent(statusText(
                    "Postingan ini sudah tidak tersimpan, dilewati.",
                    "This post is already unsaved; skipped."
                ))
                return
            }
        }
        if (attempt >= 6) {
            skipCurrent(statusText(
                "Ikon simpan tidak ditemukan, postingan dilewati.",
                "Save icon not found; post skipped."
            ))
        } else {
            handler.postDelayed({ waitForPost(attempt + 1) }, 700)
        }
    }

    private fun verifyUnsaved(attempt: Int) {
        if (!running || phase != Phase.WAIT_VERIFY) return
        val root = rootInActiveWindow
        val flipped = root != null &&
            findByLabels(root, SAVE_LABELS) != null &&
            findByLabels(root, REMOVE_LABELS) == null
        if (flipped || attempt >= 4) {
            count++
            if (flipped) {
                appendLog(statusText("di-unsave\tpostingan ke-$count", "unsaved\tpost #$count"))
                setStatus(statusText("Terlepas $count.", "Unsaved $count."))
            } else {
                appendLog(statusText(
                    "belum terverifikasi\tpostingan ke-$count, cek manual",
                    "not verified\tpost #$count, check manually"
                ))
                setStatus(statusText(
                    "Sudah diklik, belum terverifikasi. Cek manual postingan ini.",
                    "Clicked, but not verified. Check this post manually."
                ))
            }
            goBackThenDelay()
        } else {
            handler.postDelayed({ verifyUnsaved(attempt + 1) }, 700)
        }
    }

    private fun skipCurrent(message: String) {
        currentSignature?.let { failedSignatures.add(it) }
        appendLog(statusText("dilewati\t$message", "skipped\t$message"))
        setStatus(message)
        goBackThenDelay()
    }

    private fun goBackThenDelay() {
        phase = Phase.WAIT_BACK
        performGlobalAction(GLOBAL_ACTION_BACK)
        val minMs = prefs().getLong("delayMinMs", 2500L).coerceIn(1500L, 30000L)
        val maxMs = prefs().getLong("delayMaxMs", 4500L).coerceIn(minMs, 30000L)
        val delay = if (maxMs > minMs) Random.nextLong(minMs, maxMs + 1) else minMs
        handler.postDelayed({
            if (!running) return@postDelayed
            phase = Phase.IDLE
            step()
        }, delay)
    }

    // ---------- Instagram page detection ----------

    private fun allNodes(root: AccessibilityNodeInfo): List<AccessibilityNodeInfo> {
        val out = mutableListOf<AccessibilityNodeInfo>()
        val stack = ArrayDeque<AccessibilityNodeInfo>()
        stack.add(root)
        while (stack.isNotEmpty() && out.size < 2500) {
            val node = stack.removeLast()
            out.add(node)
            for (i in 0 until node.childCount) {
                node.getChild(i)?.let { stack.add(it) }
            }
        }
        return out
    }

    private fun nodeText(node: AccessibilityNodeInfo): String =
        listOfNotNull(node.text?.toString(), node.contentDescription?.toString())
            .joinToString(" ").trim()

    private fun hasWarning(root: AccessibilityNodeInfo): Boolean {
        val text = allNodes(root).joinToString("\n") { nodeText(it) }.lowercase()
        return listOf(
            "captcha", "verify you are human", "try again later", "coba lagi nanti",
            "action blocked", "tindakan diblokir", "we restrict", "kami membatasi"
        ).any { text.contains(it) }
    }

    private fun isSavedPage(root: AccessibilityNodeInfo): Boolean {
        if (root.packageName?.toString() != INSTAGRAM_PACKAGE) return false
        val screenH = resources.displayMetrics.heightPixels
        val titleFound = allNodes(root).any { node ->
            val label = nodeText(node).lowercase()
            val bounds = Rect().also { node.getBoundsInScreen(it) }
            (label == "saved" || label == "tersimpan" ||
                label == "saved posts" || label == "postingan tersimpan") &&
                bounds.top < screenH * 0.22
        }
        return titleFound && thumbnails(root).isNotEmpty()
    }

    private fun thumbnails(root: AccessibilityNodeInfo): List<AccessibilityNodeInfo> {
        val screenW = resources.displayMetrics.widthPixels
        val screenH = resources.displayMetrics.heightPixels
        return allNodes(root).filter { node ->
            val bounds = Rect().also { node.getBoundsInScreen(it) }
            val className = node.className?.toString() ?: ""
            bounds.width() >= screenW * 0.28 &&
                bounds.height() >= screenH * 0.12 &&
                bounds.top > screenH * 0.08 &&
                bounds.bottom < screenH * 0.93 &&
                (node.isClickable || className.contains("ImageView"))
        }.sortedWith(compareBy(
            { Rect().also { r -> it.getBoundsInScreen(r) }.top },
            { Rect().also { r -> it.getBoundsInScreen(r) }.left }
        ))
    }

    private fun signature(node: AccessibilityNodeInfo): String {
        val bounds = Rect().also { node.getBoundsInScreen(it) }
        return "${nodeText(node)}|${bounds.left},${bounds.top},${bounds.width()}x${bounds.height()}"
    }

    private fun findByLabels(
        root: AccessibilityNodeInfo,
        labels: Set<String>
    ): AccessibilityNodeInfo? = allNodes(root).firstOrNull { node ->
        nodeText(node).lowercase() in labels
    }

    private fun clickNode(node: AccessibilityNodeInfo): Boolean {
        var current: AccessibilityNodeInfo? = node
        repeat(5) {
            val candidate = current ?: return@repeat
            if (candidate.isClickable &&
                candidate.performAction(AccessibilityNodeInfo.ACTION_CLICK)
            ) {
                return true
            }
            current = candidate.parent
        }
        val bounds = Rect().also { node.getBoundsInScreen(it) }
        if (bounds.isEmpty) return false
        val path = Path().apply {
            moveTo(bounds.exactCenterX(), bounds.exactCenterY())
        }
        val gesture = GestureDescription.Builder()
            .addStroke(GestureDescription.StrokeDescription(path, 0, 90))
            .build()
        return dispatchGesture(gesture, null, null)
    }

    companion object {
        const val PREFS = "savesweep"
        const val INSTAGRAM_PACKAGE = "com.instagram.android"
        const val ACTION_SHOW = "app.savesweep.unsaver.SHOW_POPUP"
        const val ACTION_HIDE = "app.savesweep.unsaver.HIDE_POPUP"
        private val REMOVE_LABELS = setOf(
            "remove", "hapus", "remove from saved", "hapus dari tersimpan",
            "unsave", "batal simpan", "remove from collection",
            "hapus dari koleksi"
        )
        private val SAVE_LABELS = setOf("save", "simpan", "save post", "simpan postingan")
    }
}
