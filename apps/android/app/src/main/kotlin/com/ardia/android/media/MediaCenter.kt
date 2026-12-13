package com.ardia.android.media

import android.content.Context
import com.ardia.android.core.CoreStore
import com.ardia.android.telemetry.Counted
import com.ardia.android.telemetry.NativeTelemetry
import com.ardia.browser.DevelopmentWebViewEngine
import com.ardia.browser.PageMediaSettings
import com.ardia.browser.PageMediaSettingsStore
import com.ardia.mobile.SettingKey
import com.ardia.mobile.SettingValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

class MediaCenter(
    private val context: Context,
    private val store: CoreStore,
    private val engine: DevelopmentWebViewEngine,
    private val scope: CoroutineScope,
) {
    private val shelfState = MutableStateFlow(MediaShelfState())
    val state: StateFlow<MediaShelfState> = shelfState.asStateFlow()

    val preferences: StateFlow<MediaPreferences> = store.settingValues
        .map(MediaPreferences::of)
        .distinctUntilChanged()
        .stateIn(scope, SharingStarted.Eagerly, MediaPreferences.of(store.settingValues.value))

    private var sent: PageMediaSettings? = null

    fun start() {
        carryOverEngineFile()
        engine.onPageMedia = { payload -> shelfState.update { it.took(payload) } }
        scope.launch {
            preferences.collect { push(it.engineSettings) }
        }
        scope.launch {
            store.snapshot.collect { snapshot ->
                val live = (snapshot.open + snapshot.privates).mapTo(HashSet()) { it.id }
                shelfState.update { it.keeping(live) }
            }
        }
    }

    private fun carryOverEngineFile() {
        val engineFile = context.getSharedPreferences(PageMediaSettingsStore.FILE, Context.MODE_PRIVATE)
        val stored = engineFile.all
        if (!MediaPreferenceCarryOver.pending(stored)) return
        if (MediaPreferenceCarryOver.run(stored, { key -> store.settingValues.value[key] }, ::write)) {
            engineFile.edit().putBoolean(MediaPreferenceCarryOver.CARRIED, true).apply()
        }
    }

    private fun write(key: SettingKey, value: SettingValue): Boolean {
        store.set(key, value)
        return store.settingValues.value[key] == value
    }

    private fun push(settings: PageMediaSettings) {
        if (settings == sent) return
        sent = settings
        engine.setMediaSettings(settings)
    }

    fun setKeepsPlaying(on: Boolean) = store.setFlag(SettingKey.KEEPS_PLAYING, on)

    fun setMiniPlayer(on: Boolean) = store.setFlag(SettingKey.MINI_PLAYER, on)

    fun setMiniPlayerEverySpace(on: Boolean) = store.setFlag(SettingKey.MINI_PLAYER_EVERY_SPACE, on)

    fun setSkipSeconds(seconds: Int) = store.set(SettingKey.MEDIA_SKIP_SECONDS, MediaPreferences.skipValue(seconds))

    fun togglePlayback(media: PlayingMedia) {
        val playing = !media.playing
        val until = System.currentTimeMillis() + PENDING_CONFIRM_MS
        shelfState.update { it.copy(pending = it.pending + (media.pageId to PendingState(playing, until))) }
        scope.launch {
            delay(PENDING_CONFIRM_MS)
            dropPending(media.pageId, until)
        }
        val accepted = engine.mediaCommand(media.pageId, if (playing) "play" else "pause", null)
        if (!accepted) dropPending(media.pageId, until)
        count(media, Counted.MiniPlayerControlsUsed)
    }

    private fun dropPending(pageId: String, until: Long) {
        shelfState.update { state -> if (state.pending[pageId]?.until == until) state.copy(pending = state.pending - pageId) else state }
    }

    fun skip(media: PlayingMedia, control: SkipControl) {
        when (control) {
            is SkipControl.Track -> engine.mediaCommand(media.pageId, if (control.next) "next" else "previous", null)
            is SkipControl.Seconds -> engine.mediaCommand(media.pageId, "skip", control.seconds.toDouble())
        }
        count(media, Counted.MiniPlayerControlsUsed)
    }

    fun close(media: PlayingMedia) {
        shelfState.update { it.copy(dismissed = NowPlaying.withSession(it.dismissed, media)) }
        count(media, Counted.MiniPlayerClosed)
    }

    fun opened(media: PlayingMedia) = count(media, Counted.MiniPlayerReturned)

    fun shown(media: PlayingMedia) {
        if (shelfState.value.counted[media.pageId] == media.startedAt) return
        shelfState.update { it.copy(counted = NowPlaying.withSession(it.counted, media)) }
        count(media, Counted.MiniPlayerShown)
    }

    private fun count(media: PlayingMedia, field: Counted) = NativeTelemetry.countPublic(field, media.isPrivate)

    companion object {
        const val PENDING_CONFIRM_MS = 2_000L
    }
}
