package dev.dioxus.main

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback

typealias BuildConfig = net.dynv6.analytify.BuildConfig

// Android can only start a class like this one. It hands two things over to the Rust code: the
// address the app was opened with and the back button. The window library can draw into one window
// per process and crashes in a second one, so a new window gets a new process.
class MainActivity : WryActivity() {
    private var page: WebView? = null

    override val handleBackNavigation = false

    override fun onWebViewCreate(webView: WebView) {
        page = webView
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Android can close only the window while the browser is open. The browser then opens a new
        // one, and the answer of the sign-in is in its address.
        if (used) startAgain(intent.data)
        used = true
        super.onCreate(savedInstanceState)
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                page?.evaluateJavascript("window.dispatchEvent(new Event('analytify-back'))", null)
            }
        })
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
    }

    // Android replaces the window for changes that no app can handle itself, such as new system
    // colours after a change of the wallpaper.
    override fun onDestroy() {
        if (isChangingConfigurations) startAgain()
        super.onDestroy()
    }

    private fun startAgain(address: Uri? = null) {
        startActivity(Intent.makeRestartActivityTask(componentName).setData(address))
        Runtime.getRuntime().exit(0)
    }

    private companion object {
        var used = false
    }
}
