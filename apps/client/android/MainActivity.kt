package dev.dioxus.main

import android.content.Intent
import android.os.Bundle
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback

typealias BuildConfig = net.dynv6.analytify.BuildConfig

// Android can only start a class like this one. It hands two things over to the Rust code: the
// address the app was opened with and the back button.
class MainActivity : WryActivity() {
    private var page: WebView? = null

    override val handleBackNavigation = false

    override fun onWebViewCreate(webView: WebView) {
        page = webView
    }

    override fun onCreate(savedInstanceState: Bundle?) {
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
}
