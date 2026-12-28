package app.savesweep.unsaver

import android.content.Intent
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.Gravity
import android.widget.Button
import android.widget.FrameLayout
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        // Native entry to the popup controls. The web UI explains the flow;
        // speed, limit, preview, and permissions live in ControlActivity so
        // the user never has to copy a script.
        val density = resources.displayMetrics.density
        fun dp(value: Int): Int = (value * density).toInt()
        val button = Button(this).apply {
            text = "⚙ Popup"
            isAllCaps = false
            minHeight = dp(48)
            setTextColor(Color.WHITE)
            background = GradientDrawable().apply {
                setColor(Color.rgb(1, 121, 111))
                cornerRadius = dp(24).toFloat()
            }
            contentDescription = "Pengaturan popup SaveSweep"
            setOnClickListener {
                startActivity(Intent(this@MainActivity, ControlActivity::class.java))
            }
        }
        val params = FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.WRAP_CONTENT,
            dp(48),
            Gravity.TOP or Gravity.END
        ).apply {
            topMargin = dp(44)
            marginEnd = dp(16)
        }
        addContentView(button, params)
    }
}
