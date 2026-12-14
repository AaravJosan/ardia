package com.ardia.browser

import android.annotation.SuppressLint
import android.os.Bundle
import android.os.Handler
import android.os.SystemClock
import android.webkit.WebView
import androidx.webkit.JavaScriptReplyProxy
import androidx.webkit.ScriptHandler
import androidx.webkit.WebViewCompat

internal class PageMedia(
    override val pageId: String,
    override val isPrivate: Boolean,
    private val handler: Handler,
    heardBy: (pageId: String, heard: PageMediaIntake.Heard<*>) -> Unit,
    emit: (Map<String, Any?>) -> Unit,
    keepsPlaying: () -> Boolean,
    private val isCurrentFrame: (JavaScriptReplyProxy) -> Boolean,
    documentStarting: () -> Unit,
) : PageMediaAwayTarget {
    private val runs: Map<PageMediaPublisher.Timer, Runnable> = PageMediaPublisher.Timer.values().associateWith { timer -> Runnable { publisher.fire(timer) } }
    private val restore = PageMediaRestoreSlot()
    private var restoreHandler: ScriptHandler? = null

    private val publisher: PageMediaPublisher<JavaScriptReplyProxy> = PageMediaPublisher(
        pageId = pageId,
        isPrivate = isPrivate,
        clock = SystemClock::uptimeMillis,
        wallClock = { System.currentTimeMillis().toDouble() },
        timers = { timer, at ->
            val run = runs.getValue(timer)
            handler.removeCallbacks(run)
            if (at != null) handler.postAtTime(run, at)
        },
        post = { reply, message -> isCurrentFrame(reply) && runCatching { reply.postMessage(message) }.isSuccess },
        heardBy = heardBy,
        emit = emit,
        keepsPlaying = keepsPlaying,
        documentStarting = documentStarting,
        elapsed = SystemClock::elapsedRealtime,
    )

    val generation: Int get() = publisher.currentGeneration

    fun heard(
        data: String?,
        reply: JavaScriptReplyProxy,
        from: Int,
        fromTop: Boolean,
        origin: String? = null,
        pageUrl: String? = null,
    ): Boolean {
        if (data == PageMediaRestore.HELLO) {
            val message = restore.answer(origin, fromTop, pageUrl) ?: return true
            if (isCurrentFrame(reply)) runCatching { reply.postMessage(message) }
            return true
        }
        if (data == PageMediaRestore.DONE) {
            if (isCurrentFrame(reply) && restore.applied(origin, fromTop, pageUrl)) clearRestoreScript()
            return true
        }
        return publisher.heard(data, reply, from, fromTop, origin)
    }

    fun saveInto(bundle: Bundle, url: String?) {
        restore.latest(publisher.bestSnapshot(url), publisher.playedSinceLoad, url)?.writeTo(bundle)
    }

    fun captureForDiscard(url: String?) = restore.capture(publisher.bestSnapshot(url), publisher.playedSinceLoad, url)

    fun restoreFrom(bundle: Bundle?, pendingUrl: String?, fallbackUrl: String?) = restore.restoreFrom(bundle, pendingUrl, fallbackUrl)

    fun navigatingTo(url: String?) {
        if (restore.navigatingTo(url)) clearRestoreScript()
    }

    @SuppressLint("RequiresFeature")
    fun prepareRestore(web: WebView, supportsScripts: Boolean) {
        clearRestoreScript()
        if (!restore.wantsScript || !supportsScripts) return
        restoreHandler = WebViewCompat.addDocumentStartJavaScript(web, PageMediaRestore.script, setOf("*"))
    }

    fun clearRestoreScript() {
        runCatching { restoreHandler?.remove() }
        restoreHandler = null
    }

    fun forgetRestore() {
        restore.forget()
        clearRestoreScript()
    }

    fun forget(reply: JavaScriptReplyProxy) = publisher.forget(reply)

    fun transferring() = publisher.transferring()

    fun command(name: String, seconds: Double?, playback: Int? = null, frame: String? = null): Boolean = publisher.command(name, seconds, playback, frame)

    fun invalidateControls() = publisher.invalidateControls()

    fun fullscreenCommand(name: String, seconds: Double?): Boolean = publisher.fullscreenCommand(name, seconds)

    fun videoClock(): VideoClock? = publisher.videoClock()

    fun floatingCommand(frame: String, element: Int, scope: Int, action: String, seconds: Double?): Boolean = publisher.floatingCommand(frame, element, scope, action, seconds)

    fun systemCommand(name: String, playback: Int, frame: String, completed: (Boolean) -> Unit): Boolean = publisher.systemCommand(name, playback, frame, completed)

    fun refresh(): Boolean = publisher.refresh()

    fun ended() = publisher.ended()

    fun documentChanged() = publisher.documentChanged()

    override fun leave(departure: Int, keepsPlaying: Boolean, sparesFullscreen: Boolean): Boolean =
        publisher.leave(departure, keepsPlaying, spares = { if (sparesFullscreen) SPARES_FULLSCREEN else 0 })

    override fun returned() = publisher.returned()

    override fun settingChanged(keepsPlaying: Boolean) = publisher.settingChanged(keepsPlaying)

    companion object {
        const val SPARES_FULLSCREEN = 4
    }
}
