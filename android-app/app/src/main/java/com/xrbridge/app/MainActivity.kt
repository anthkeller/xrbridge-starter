package com.xrbridge.app

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

class MainActivity : Activity() {
    private lateinit var output: TextView
    private val pickApk = registerForActivityResultCompat()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        output = TextView(this).apply { text = "XRBridge v0.1\nSelect an APK to analyze." }
        val button = Button(this).apply {
            text = "Select APK"
            setOnClickListener { openPicker() }
        }
        val installPerm = Button(this).apply {
            text = "Allow Install From This Source"
            setOnClickListener {
                startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName")))
            }
        }
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(button)
            addView(installPerm)
            addView(output)
        }
        setContentView(ScrollView(this).apply { addView(layout) })
    }

    private fun openPicker() {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "application/vnd.android.package-archive"
        }
        startActivityForResult(intent, 1001)
    }

    @Deprecated("Compatibility scaffold")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == 1001 && resultCode == RESULT_OK) {
            val uri = data?.data ?: return
            output.text = ApkAnalyzerStub.analyze(this, uri)
        }
    }

    private fun registerForActivityResultCompat() = Unit
}
