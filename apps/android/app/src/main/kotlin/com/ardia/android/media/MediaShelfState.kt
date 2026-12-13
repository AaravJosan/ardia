package com.ardia.android.media

import com.ardia.mobile.Tab
import com.ardia.mobile.TabsSnapshot

data class MediaShelfState(
    val shelf: MediaShelf = emptyMap(),
    val pending: Map<String, PendingState> = emptyMap(),
    val dismissed: Sessions = emptyMap(),
    val counted: Sessions = emptyMap(),
) {
    fun took(payload: Map<String, Any?>): MediaShelfState {
        val pageId = NowPlaying.pageOf(payload) ?: return this
        val media = NowPlaying.mediaOf(payload)
        return copy(
            shelf = NowPlaying.shelve(shelf, pageId, media),
            pending = pending - pageId,
            dismissed = NowPlaying.sessionsAfter(dismissed, pageId, media),
            counted = NowPlaying.sessionsAfter(counted, pageId, media),
        )
    }

    fun keeping(live: Set<String>): MediaShelfState {
        if (shelf.keys.all { it in live } && pending.keys.all { it in live } && dismissed.keys.all { it in live } && counted.keys.all { it in live }) return this
        return MediaShelfState(shelf.filterKeys { it in live }, pending.filterKeys { it in live }, dismissed.filterKeys { it in live }, counted.filterKeys { it in live })
    }
}

data class MiniPlayerCover(
    val searching: Boolean = false,
    val pageMenu: Boolean = false,
    val linkMenu: Boolean = false,
    val library: Boolean = false,
    val archive: Boolean = false,
    val settings: Boolean = false,
    val onboarding: Boolean = false,
    val reading: Boolean = false,
    val pageRequest: Boolean = false,
    val fullscreen: Boolean = false,
) {
    val covers: Boolean get() = searching || pageMenu || linkMenu || library || archive || settings || onboarding || reading || pageRequest || fullscreen
}

data class MiniPlayerView(val media: PlayingMedia?, val tab: Tab?, val shows: Boolean, val skipSeconds: Int)

object MiniPlayerModel {
    fun view(state: MediaShelfState, snapshot: TabsSnapshot, incognito: Boolean, preferences: MediaPreferences, cover: MiniPlayerCover, now: Long): MiniPlayerView {
        val tabs = (snapshot.open + snapshot.privates).associateBy { it.id }
        val shelf = NowPlaying.withPending(state.shelf, state.pending, now)
        val media = if (!preferences.miniPlayer) null else NowPlaying.frontOnSide(shelf, incognito) { one ->
            val tab = tabs[one.pageId]
            tab != null && tab.isPrivate == one.isPrivate && (preferences.miniPlayerEverySpace || tab.isPrivate || NowPlaying.belongsToSpace(snapshot.spaces, tab.spaceId))
        }
        val tab = media?.let { tabs[it.pageId] }
        val shows = NowPlaying.shows(
            media,
            MiniPlayerScene(
                enabled = preferences.miniPlayer,
                selectedId = snapshot.selectedId,
                covered = cover.covers,
                incognito = incognito,
                tabExists = tab != null,
                dismissed = state.dismissed,
            ),
        )
        return MiniPlayerView(media, tab, shows, preferences.skipSeconds)
    }
}
