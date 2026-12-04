package com.github.gyrotube.GyroTube

import android.Manifest
import android.content.ContentValues
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.media.AudioManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.MediaStore
import android.provider.Settings
import android.util.Base64
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebSettings
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.atomic.AtomicBoolean
import org.json.JSONObject

class MainActivity : TauriActivity() {
  // Handle Back presses ourselves so exhausting the WebView history moves the app
  // to the background instead of destroying the Activity and killing playback.
  override val handleBackNavigation: Boolean = false

  private var activeWebView: WebView? = null
  private var webViewContainer: PlaybackKeepAliveContainer? = null
  @Volatile
  private var playbackActive: Boolean = false
  @Volatile
  private var pendingSpinCode: String? = null
  @Volatile
  private var pendingInstallApk: File? = null
  @Volatile
  private var safeTopDp: Float = 0f
  @Volatile
  private var safeBottomDp: Float = 0f
  private val apkDownloading = AtomicBoolean(false)

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // Route hardware volume keys to media volume even before audio starts playing.
    volumeControlStream = AudioManager.STREAM_MUSIC
    captureSpinDeepLink(intent)

    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        val wv = activeWebView
        if (wv != null && wv.canGoBack()) {
          wv.goBack()
          return
        }
        if (wv != null) {
          wv.evaluateJavascript(
            "Boolean(window.__GYROTUBE_DISMISS_OVERLAY__ && window.__GYROTUBE_DISMISS_OVERLAY__())"
          ) { dismissed ->
            if (dismissed != "true") {
              moveTaskToBack(true)
            }
          }
        } else {
          moveTaskToBack(true)
        }
      }
    })

    // Request runtime notification permission on Android 13+ so the persistent
    // media playback notification is visible in the shade and on the lock screen.
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      if (ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS)
        != PackageManager.PERMISSION_GRANTED
      ) {
        ActivityCompat.requestPermissions(
          this,
          arrayOf(Manifest.permission.POST_NOTIFICATIONS),
          1002
        )
      }
    }

    // True Edge-to-Edge: keep system bars fully transparent so artwork, artist banners,
    // and ambient player gradients flow behind the status bar and gesture nav bar.
    // Only apply IME (keyboard) bottom padding natively, and forward system bar insets
    // as CSS custom properties (--safe-top / --safe-bottom) for exact layout spacing.
    val content = findViewById<View>(android.R.id.content)
    val isNight = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES
    applySystemBars(isNight)
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val ime = insets.getInsets(WindowInsetsCompat.Type.ime())
      val density = resources.displayMetrics.density.coerceAtLeast(1f)
      safeTopDp = bars.top / density
      safeBottomDp = if (ime.bottom > 0) 0f else bars.bottom / density
      view.setPadding(0, 0, 0, ime.bottom)
      dispatchSafeAreaInsets()
      WindowInsetsCompat.CONSUMED
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    activeWebView = webView
    wrapWebViewForBackgroundPlayback(webView)
    webView.post { wrapWebViewForBackgroundPlayback(webView) }
    // Allow async HTML5 <audio>.play() after Tauri IPC resolves the stream URL,
    // and allow loading http://127.0.0.1:<port>/stream/... from https://tauri.localhost.
    webView.settings.mediaPlaybackRequiresUserGesture = false
    webView.settings.mixedContentMode = WebSettings.MIXED_CONTENT_ALWAYS_ALLOW
    webView.settings.useWideViewPort = true
    webView.settings.loadWithOverviewMode = true
    webView.settings.textZoom = 100
    webView.settings.setSupportZoom(false)
    webView.settings.builtInZoomControls = false
    webView.settings.displayZoomControls = false
    webView.addJavascriptInterface(AndroidPlaybackBridge(), "__GYROTUBE_ANDROID__")

    PlaybackForegroundService.onMediaAction = { action ->
      runOnUiThread {
        activeWebView?.onResume()
        activeWebView?.resumeTimers()
        activeWebView?.evaluateJavascript(
          "window.__GYROTUBE_MEDIA_ACTION__ && window.__GYROTUBE_MEDIA_ACTION__('$action');",
          null
        )
      }
    }

    PlaybackForegroundService.onPlaybackDetached = {
      runOnUiThread {
        if (!playbackActive && !PlaybackForegroundService.isPlaybackActive) {
          webViewContainer?.syncBackgroundVisibility()
        }
      }
    }
  }

  private class PlaybackKeepAliveContainer(context: android.content.Context) :
    android.widget.FrameLayout(context) {
    private var realWindowVisibility: Int = View.VISIBLE

    override fun dispatchWindowVisibilityChanged(visibility: Int) {
      realWindowVisibility = visibility
      if (visibility != View.VISIBLE && PlaybackForegroundService.isPlaybackActive) {
        super.dispatchWindowVisibilityChanged(View.VISIBLE)
        return
      }
      super.dispatchWindowVisibilityChanged(visibility)
    }

    fun syncBackgroundVisibility() {
      if (realWindowVisibility != View.VISIBLE && !PlaybackForegroundService.isPlaybackActive) {
        super.dispatchWindowVisibilityChanged(realWindowVisibility)
      }
    }
  }

  private fun wrapWebViewForBackgroundPlayback(webView: WebView) {
    val existing = webView.parent as? PlaybackKeepAliveContainer
    if (existing != null) {
      webViewContainer = existing
      return
    }
    val parent = webView.parent as? android.view.ViewGroup ?: return
    val index = parent.indexOfChild(webView)
    if (index < 0) return
    val lp = webView.layoutParams
      ?: android.view.ViewGroup.LayoutParams(
        android.view.ViewGroup.LayoutParams.MATCH_PARENT,
        android.view.ViewGroup.LayoutParams.MATCH_PARENT
      )
    val container = PlaybackKeepAliveContainer(this)
    parent.removeViewAt(index)
    container.addView(
      webView,
      android.widget.FrameLayout.LayoutParams(
        android.view.ViewGroup.LayoutParams.MATCH_PARENT,
        android.view.ViewGroup.LayoutParams.MATCH_PARENT
      )
    )
    parent.addView(container, index, lp)
    webViewContainer = container
  }

  override fun onResume() {
    super.onResume()
    activeWebView?.resumeTimers()
    val pendingApk = pendingInstallApk
    if (pendingApk != null && pendingApk.exists()) {
      if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O || packageManager.canRequestPackageInstalls()) {
        pendingInstallApk = null
        launchApkInstaller(pendingApk)
      }
    }
  }

  override fun onPause() {
    super.onPause()
    // WryActivity.onPause() calls mWebView.onPause(), which suspends JS execution,
    // timers, and HTML5 <audio> `ended` events while backgrounded. Keep the WebView
    // active when music is playing so track-to-track transitions continue seamlessly.
    if (playbackActive || PlaybackForegroundService.isPlaybackActive) {
      activeWebView?.onResume()
      activeWebView?.resumeTimers()
    }
  }

  override fun onStop() {
    super.onStop()
    // Fully backgrounded: ensure WebView timers & JS stay alive while playing.
    if (playbackActive || PlaybackForegroundService.isPlaybackActive) {
      activeWebView?.onResume()
      activeWebView?.resumeTimers()
    }
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    setIntent(intent)
    captureSpinDeepLink(intent)
    dispatchPendingSpinLink()
  }

  private fun captureSpinDeepLink(intent: Intent?) {
    val uri = intent?.data ?: return
    if ((uri.scheme.equals("gyro", ignoreCase = true) || uri.scheme.equals("gyrotube", ignoreCase = true)) &&
      uri.host.equals("spin", ignoreCase = true)
    ) {
      val code = uri.pathSegments.firstOrNull()?.trim()
      if (!code.isNullOrEmpty()) {
        pendingSpinCode = code
      }
    }
  }

  private fun dispatchPendingSpinLink() {
    val code = pendingSpinCode ?: return
    val wv = activeWebView ?: return
    pendingSpinCode = null
    val jsArg = JSONObject.quote(code)
    runOnUiThread {
      wv.evaluateJavascript(
        "if (window.__GYROTUBE_SPIN_LINK__) { window.__GYROTUBE_SPIN_LINK__($jsArg); }",
        null
      )
    }
  }

  override fun onDestroy() {
    PlaybackForegroundService.onMediaAction = null
    stopService(Intent(this, PlaybackForegroundService::class.java))
    activeWebView = null
    super.onDestroy()
  }

  private fun dispatchSafeAreaInsets() {
    val wv = activeWebView ?: return
    val top = "%.2f".format(java.util.Locale.US, safeTopDp)
    val bottom = "%.2f".format(java.util.Locale.US, safeBottomDp)
    runOnUiThread {
      wv.evaluateJavascript(
        "document.documentElement.style.setProperty('--safe-top','${top}px');document.documentElement.style.setProperty('--safe-bottom','${bottom}px');",
        null
      )
    }
  }

  @Suppress("DEPRECATION")
  private fun applySystemBars(isDark: Boolean) {
    WindowCompat.setDecorFitsSystemWindows(window, false)
    window.decorView.setBackgroundColor(if (isDark) Color.parseColor("#131218") else Color.parseColor("#f5f6f8"))
    if (Build.VERSION.SDK_INT < 35) {
      window.statusBarColor = Color.TRANSPARENT
      window.navigationBarColor = Color.TRANSPARENT
    }
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      window.isStatusBarContrastEnforced = false
      window.isNavigationBarContrastEnforced = false
    }
    val controller = WindowCompat.getInsetsController(window, window.decorView)
    controller.isAppearanceLightStatusBars = !isDark
    controller.isAppearanceLightNavigationBars = !isDark
  }

  private fun notifyUpdateProgress(status: String, pct: Int, error: String = "") {
    val jsStatus = JSONObject.quote(status)
    val jsErr = JSONObject.quote(error)
    runOnUiThread {
      activeWebView?.evaluateJavascript(
        "if (window.__GYROTUBE_ANDROID_UPDATE__) { window.__GYROTUBE_ANDROID_UPDATE__($jsStatus, $pct, $jsErr); }",
        null
      )
    }
  }

  private fun isTrustedApkUrl(rawUrl: String): Boolean {
    return try {
      val parsed = URL(rawUrl)
      if (!parsed.protocol.equals("https", ignoreCase = true)) return false
      val host = parsed.host.lowercase(java.util.Locale.US)
      if (host == "github.com") {
        return parsed.path.startsWith("/PinedaMB/gyro/releases/") ||
          parsed.path.startsWith("/PinedaMB/gyrotube/releases/")
      }
      host == "objects.githubusercontent.com" ||
        host == "release-assets.githubusercontent.com" ||
        host == "github-releases.githubusercontent.com"
    } catch (_: Throwable) {
      false
    }
  }

  private fun launchApkInstaller(apkFile: File) {
    try {
      val uri = FileProvider.getUriForFile(this, "${packageName}.fileprovider", apkFile)
      val intent = Intent(Intent.ACTION_VIEW).apply {
        setDataAndType(uri, "application/vnd.android.package-archive")
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
      }
      startActivity(intent)
      notifyUpdateProgress("ready", 100)
    } catch (t: Throwable) {
      notifyUpdateProgress("error", 0, t.message ?: "Failed to launch installer")
    }
  }

  private inner class AndroidPlaybackBridge {
    @JavascriptInterface
    fun getSafeAreaInsets(): String {
      return "%.2f,%.2f".format(java.util.Locale.US, safeTopDp, safeBottomDp)
    }

    @JavascriptInterface
    fun setSystemBarsTheme(_bgHex: String, isDark: Boolean) {
      runOnUiThread {
        applySystemBars(isDark)
      }
    }

    @JavascriptInterface
    fun openExternalUrl(url: String) {
      val trimmed = url.trim()
      if (!trimmed.startsWith("https://") && !trimmed.startsWith("http://")) return
      runOnUiThread {
        try {
          val intent = Intent(Intent.ACTION_VIEW, Uri.parse(trimmed)).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
          }
          startActivity(intent)
        } catch (_: Throwable) {
          // Ignore if no browser is available
        }
      }
    }

    @JavascriptInterface
    fun downloadAndInstallApk(url: String) {
      val trimmed = url.trim()
      if (!isTrustedApkUrl(trimmed)) {
        notifyUpdateProgress("error", 0, "Untrusted update URL")
        return
      }
      if (!apkDownloading.compareAndSet(false, true)) return

      Thread {
        try {
          notifyUpdateProgress("progress", 0)
          var currentUrl = trimmed
          var conn: HttpURLConnection? = null
          for (redirect in 0 until 6) {
            if (!isTrustedApkUrl(currentUrl)) {
              throw IllegalStateException("Untrusted redirect URL")
            }
            val c = (URL(currentUrl).openConnection() as HttpURLConnection).apply {
              instanceFollowRedirects = false
              connectTimeout = 15000
              readTimeout = 30000
              setRequestProperty("User-Agent", "Gyro-Android")
            }
            val code = c.responseCode
            if (code in 300..399) {
              val location = c.getHeaderField("Location")
              c.disconnect()
              if (location.isNullOrBlank()) throw IllegalStateException("Empty redirect")
              currentUrl = URL(URL(currentUrl), location).toString()
              continue
            }
            conn = c
            break
          }

          val activeConn = conn ?: throw IllegalStateException("Too many redirects")
          try {
            if (activeConn.responseCode !in 200..299) {
              throw IllegalStateException("HTTP ${activeConn.responseCode}")
            }
            val maxApkBytes = 150L * 1024L * 1024L
            val total = activeConn.contentLengthLong
            if (total > maxApkBytes) {
              throw IllegalStateException("Update APK exceeds size limit")
            }
            val updatesDir = File(cacheDir, "updates").apply { mkdirs() }
            val tmpFile = File(updatesDir, "gyro-update.apk.part")
            val outFile = File(updatesDir, "gyro-update.apk")
            if (tmpFile.exists()) tmpFile.delete()

            activeConn.inputStream.use { input ->
              FileOutputStream(tmpFile).use { output ->
                val buf = ByteArray(16 * 1024)
                var downloaded = 0L
                var lastPct = -2
                var lastNotifyMs = 0L
                while (true) {
                  val read = input.read(buf)
                  if (read <= 0) break
                  downloaded += read
                  if (downloaded > maxApkBytes) {
                    throw IllegalStateException("Update APK exceeds size limit")
                  }
                  output.write(buf, 0, read)
                  val now = System.currentTimeMillis()
                  val pct = if (total > 0L) ((downloaded * 100L) / total).toInt().coerceIn(0, 100) else -1
                  if (pct != lastPct && (now - lastNotifyMs >= 180L || pct == 100)) {
                    lastPct = pct
                    lastNotifyMs = now
                    notifyUpdateProgress("progress", pct)
                  }
                }
              }
            }

            if (outFile.exists()) outFile.delete()
            if (!tmpFile.renameTo(outFile)) {
              tmpFile.copyTo(outFile, overwrite = true)
              tmpFile.delete()
            }

            runOnUiThread {
              if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !packageManager.canRequestPackageInstalls()) {
                pendingInstallApk = outFile
                notifyUpdateProgress("ready", 100)
                try {
                  val settingsIntent = Intent(
                    Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                    Uri.parse("package:$packageName")
                  ).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                  }
                  startActivity(settingsIntent)
                } catch (_: Throwable) {
                  launchApkInstaller(outFile)
                }
              } else {
                launchApkInstaller(outFile)
              }
            }
          } finally {
            activeConn.disconnect()
          }
        } catch (t: Throwable) {
          notifyUpdateProgress("error", 0, t.message ?: "Download failed")
        } finally {
          apkDownloading.set(false)
        }
      }.start()
    }

    @JavascriptInterface
    fun saveImageToGallery(filename: String, base64Png: String): String {
      return try {
        val bytes = Base64.decode(base64Png, Base64.DEFAULT)
        if (bytes.isEmpty()) return "error:Empty image"
        val cleanName = filename
          .replace(Regex("[^A-Za-z0-9._-]"), "-")
          .ifBlank { "gyrotube-lyrics.png" }
          .let { if (it.endsWith(".png", ignoreCase = true)) it else "$it.png" }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
          val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, cleanName)
            put(MediaStore.Images.Media.MIME_TYPE, "image/png")
            put(MediaStore.Images.Media.RELATIVE_PATH, "${Environment.DIRECTORY_PICTURES}/Gyro")
            put(MediaStore.Images.Media.IS_PENDING, 1)
          }
          val resolver = contentResolver
          val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
            ?: return "error:MediaStore insert failed"
          try {
            resolver.openOutputStream(uri)?.use { out ->
              out.write(bytes)
              out.flush()
            } ?: return "error:Failed to open output stream"
            values.clear()
            values.put(MediaStore.Images.Media.IS_PENDING, 0)
            resolver.update(uri, values, null, null)
          } catch (t: Throwable) {
            resolver.delete(uri, null, null)
            throw t
          }
          "ok"
        } else {
          val dir = File(getExternalFilesDir(Environment.DIRECTORY_PICTURES), "Gyro")
          dir.mkdirs()
          val outFile = File(dir, cleanName)
          FileOutputStream(outFile).use { it.write(bytes) }
          "ok"
        }
      } catch (t: Throwable) {
        "error:${t.message ?: "Save failed"}"
      }
    }

    @JavascriptInterface
    fun shareImage(filename: String, base64Png: String, title: String): String {
      return try {
        val bytes = Base64.decode(base64Png, Base64.DEFAULT)
        if (bytes.isEmpty()) return "error:Empty image"
        val cleanName = filename
          .replace(Regex("[^A-Za-z0-9._-]"), "-")
          .ifBlank { "gyro-lyrics.png" }
          .let { if (it.endsWith(".png", ignoreCase = true)) it else "$it.png" }
        val sharedDir = File(cacheDir, "shared").apply { mkdirs() }
        // Keep shared cache clean by removing previous temporary cards
        sharedDir.listFiles()?.forEach { old ->
          if (old.isFile && old.name != cleanName) old.delete()
        }
        val shareFile = File(sharedDir, cleanName)
        FileOutputStream(shareFile).use { it.write(bytes) }
        val uri = FileProvider.getUriForFile(
          this@MainActivity,
          "${packageName}.fileprovider",
          shareFile
        )
        runOnUiThread {
          try {
            val sendIntent = Intent(Intent.ACTION_SEND).apply {
              type = "image/png"
              putExtra(Intent.EXTRA_STREAM, uri)
              if (title.isNotBlank()) {
                putExtra(Intent.EXTRA_SUBJECT, title)
              }
              addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            val chooser = Intent.createChooser(sendIntent, title.ifBlank { "Gyro" }).apply {
              addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            startActivity(chooser)
          } catch (_: Throwable) {
            // Ignore if no share target is available
          }
        }
        "ok"
      } catch (t: Throwable) {
        "error:${t.message ?: "Share failed"}"
      }
    }

    @JavascriptInterface
    fun saveBackupJson(filename: String, jsonContent: String): String {
      return try {
        val bytes = jsonContent.toByteArray(Charsets.UTF_8)
        if (bytes.isEmpty()) return "error:Empty backup"
        val cleanName = filename
          .replace(Regex("[^A-Za-z0-9._-]"), "-")
          .ifBlank { "gyrotube-library.json" }
          .let { if (it.endsWith(".json", ignoreCase = true)) it else "$it.json" }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
          val values = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, cleanName)
            put(MediaStore.Downloads.MIME_TYPE, "application/json")
            put(MediaStore.Downloads.RELATIVE_PATH, "${Environment.DIRECTORY_DOWNLOADS}/Gyro")
            put(MediaStore.Downloads.IS_PENDING, 1)
          }
          val resolver = contentResolver
          val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
            ?: return "error:MediaStore insert failed"
          try {
            resolver.openOutputStream(uri)?.use { out ->
              out.write(bytes)
              out.flush()
            } ?: return "error:Failed to open output stream"
            values.clear()
            values.put(MediaStore.Downloads.IS_PENDING, 0)
            resolver.update(uri, values, null, null)
          } catch (t: Throwable) {
            resolver.delete(uri, null, null)
            throw t
          }
          "ok"
        } else {
          val dir = File(getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS), "Gyro")
          dir.mkdirs()
          val outFile = File(dir, cleanName)
          FileOutputStream(outFile).use { it.write(bytes) }
          "ok"
        }
      } catch (t: Throwable) {
        "error:${t.message ?: "Backup save failed"}"
      }
    }

    @JavascriptInterface
    fun consumePendingSpinLink(): String {
      val code = pendingSpinCode ?: return ""
      pendingSpinCode = null
      return code
    }

    @JavascriptInterface
    fun setPlaybackActive(
      playing: Boolean,
      title: String,
      artist: String,
      coverUrl: String,
      hasTrack: Boolean,
      positionMs: Long,
      durationMs: Long
    ) {
      playbackActive = playing
      if (playing) {
        PlaybackForegroundService.isPlaybackActive = true
      }
      runOnUiThread {
        if (!hasTrack) {
          PlaybackForegroundService.isPlaybackActive = false
          stopService(Intent(this@MainActivity, PlaybackForegroundService::class.java))
          webViewContainer?.syncBackgroundVisibility()
          return@runOnUiThread
        }
        // Do not spin up PlaybackForegroundService when the app is idle/restored paused;
        // wait until playback actually starts so Android never enforces an idle FGS timeout.
        if (!playing && !PlaybackForegroundService.isRunning) {
          PlaybackForegroundService.isPlaybackActive = false
          webViewContainer?.syncBackgroundVisibility()
          return@runOnUiThread
        }
        val intent = Intent(this@MainActivity, PlaybackForegroundService::class.java).apply {
          putExtra(PlaybackForegroundService.EXTRA_TITLE, title.ifBlank { "Gyro" })
          putExtra(PlaybackForegroundService.EXTRA_ARTIST, artist)
          putExtra(PlaybackForegroundService.EXTRA_COVER_URL, coverUrl)
          putExtra(PlaybackForegroundService.EXTRA_PLAYING, playing)
          putExtra(PlaybackForegroundService.EXTRA_POSITION_MS, positionMs.coerceAtLeast(0L))
          putExtra(PlaybackForegroundService.EXTRA_DURATION_MS, durationMs.coerceAtLeast(0L))
        }
        try {
          if (playing && !PlaybackForegroundService.isRunning) {
            ContextCompat.startForegroundService(this@MainActivity, intent)
          } else {
            startService(intent)
          }
        } catch (_: Throwable) {
          // Fallback if startService is rejected while backgrounded
          try {
            if (playing) {
              ContextCompat.startForegroundService(this@MainActivity, intent)
            }
          } catch (_: Throwable) {
            // Ignore OS background start restrictions if already backgrounded
          }
        }
        if (playing) {
          activeWebView?.onResume()
          activeWebView?.resumeTimers()
        }
      }
    }
  }
}
