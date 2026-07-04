package com.xrbridge.app

import android.content.Context
import android.net.Uri
import java.util.zip.ZipInputStream

object ApkAnalyzerStub {
    fun analyze(context: Context, uri: Uri): String {
        val libs = mutableListOf<String>()
        var hasManifest = false
        var unity = false
        var unreal = false
        var openxr = false
        var meta = false
        context.contentResolver.openInputStream(uri).use { input ->
            ZipInputStream(input).use { zip ->
                while (true) {
                    val entry = zip.nextEntry ?: break
                    val name = entry.name.lowercase()
                    if (name == "androidmanifest.xml") hasManifest = true
                    if (name.startsWith("lib/") && name.endsWith(".so")) libs.add(entry.name)
                    if (name.contains("libunity.so") || name.contains("unity")) unity = true
                    if (name.contains("libue4.so") || name.contains("unreal")) unreal = true
                    if (name.contains("openxr")) openxr = true
                    if (name.contains("oculus") || name.contains("ovr") || name.contains("meta")) meta = true
                }
            }
        }
        val score = (50 + if (openxr) 25 else 0 + if (unity) 10 else 0 - if (meta) 20 else 0).coerceIn(0, 100)
        return buildString {
            appendLine("APK analysis")
            appendLine("Manifest: $hasManifest")
            appendLine("Unity: $unity")
            appendLine("Unreal: $unreal")
            appendLine("OpenXR indicator: $openxr")
            appendLine("Meta/Oculus indicator: $meta")
            appendLine("Compatibility score: $score")
            appendLine()
            appendLine("Native libraries:")
            libs.take(80).forEach { appendLine("- $it") }
            if (meta) appendLine("\nWarning: Meta runtime indicators detected. XRBridge will not bypass entitlement, DRM, account, IAP, or platform services.")
        }
    }
}
