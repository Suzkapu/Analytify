package dev.dioxus.main

import android.content.Intent
import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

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
        if (used) startAgain()
        used = true
        super.onCreate(savedInstanceState)
        keepClearOfSystemBars()
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                page?.evaluateJavascript("window.dispatchEvent(new Event('analytify-back'))", null)
            }
        })
    }

    // From Android 15 on the window reaches below the system bars and the keyboard. The page does not
    // hear about all of them from every WebView, so the window itself leaves the space.
    private fun keepClearOfSystemBars() {
        val covered = WindowInsetsCompat.Type.systemBars() or
            WindowInsetsCompat.Type.displayCutout() or
            WindowInsetsCompat.Type.ime()
        ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { view, insets ->
            val space = insets.getInsets(covered)
            view.setPadding(space.left, space.top, space.right, space.bottom)
            WindowInsetsCompat.CONSUMED
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
    }

    // Android replaces the window for changes that no app can handle itself, such as new system
    // colours after a change of the wallpaper. It can also close only the window while another app is
    // open. Without a window the rest of the app is of no use and crashes, so it ends as well. The next
    // address then starts it again.
    override fun onDestroy() {
        if (isChangingConfigurations) startAgain()
        Runtime.getRuntime().exit(0)
        super.onDestroy()
    }

    private fun startAgain() {
        startActivity(Intent.makeRestartActivityTask(componentName))
        Runtime.getRuntime().exit(0)
    }

    private companion object {
        var used = false
    }
}
