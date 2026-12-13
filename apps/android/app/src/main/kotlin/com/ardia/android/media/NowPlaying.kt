package com.ardia.android.media

import com.ardia.mobile.TabSpaces
import java.text.Collator
import java.util.Locale

data class PlayingMedia(
    val pageId: String,
    val playing: Boolean,
    val isPrivate: Boolean,
    val hasVideo: Boolean,
    val title: String,
    val artist: String,
    val artworkUrl: String?,
    val duration: Double?,
    val position: Double,
    val rate: Double,
    val at: Double,
    val startedAt: Double,
    val canPrevious: Boolean,
    val canNext: Boolean,
)

typealias MediaShelf = Map<String, PlayingMedia>

typealias Sessions = Map<String, Double>

data class PendingState(val playing: Boolean, val until: Long)

data class MiniPlayerScene(
    val enabled: Boolean,
    val selectedId: String?,
    val covered: Boolean,
    val incognito: Boolean,
    val tabExists: Boolean,
    val dismissed: Sessions,
)

sealed interface SkipControl {
    data class Track(val next: Boolean) : SkipControl
    data class Seconds(val seconds: Int) : SkipControl
}

data class SkipControls(val back: SkipControl?, val forward: SkipControl?)

data class MiniPlayerLines(val title: String, val detail: String)

data class FittingControls(val back: Boolean, val forward: Boolean)

object NowPlaying {
    const val EVENT = "pages.media"
    const val TEXT_LIMIT = 200
    const val CONTROL_TARGET_DP = 48f

    private const val PLAYING = "playing"
    private const val PAUSED = "paused"

    fun pageOf(payload: Map<String, Any?>): String? = if (payload["name"] == EVENT) payload["pageId"] as? String else null

    fun mediaOf(payload: Map<String, Any?>): PlayingMedia? {
        val pageId = pageOf(payload) ?: return null
        val state = payload["state"]
        if (state != PLAYING && state != PAUSED) return null
        val duration = finite(payload["duration"])?.takeIf { it > 0 }
        return PlayingMedia(
            pageId = pageId,
            playing = state == PLAYING,
            isPrivate = payload["isPrivate"] == true,
            hasVideo = payload["hasVideo"] == true,
            title = text(payload["title"]),
            artist = text(payload["artist"]),
            artworkUrl = (payload["artworkUrl"] as? String)?.takeIf { it.startsWith("https://") },
            duration = duration,
            position = maxOf(0.0, finite(payload["position"]) ?: 0.0),
            rate = maxOf(0.0, finite(payload["rate"]) ?: 1.0),
            at = finite(payload["at"]) ?: 0.0,
            startedAt = finite(payload["startedAt"]) ?: 0.0,
            canPrevious = payload["canPrevious"] == true,
            canNext = payload["canNext"] == true,
        )
    }

    private fun finite(value: Any?): Double? = (value as? Number)?.toDouble()?.takeIf { it.isFinite() }

    private fun text(value: Any?): String = (value as? String)?.take(TEXT_LIMIT) ?: ""

    fun shelve(shelf: MediaShelf, pageId: String, media: PlayingMedia?): MediaShelf = when {
        media != null -> shelf + (pageId to media)
        pageId in shelf -> shelf - pageId
        else -> shelf
    }

    fun sessionsAfter(sessions: Sessions, pageId: String, media: PlayingMedia?): Sessions {
        val kept = sessions[pageId] ?: return sessions
        return if (media?.startedAt == kept) sessions else sessions - pageId
    }

    fun withSession(sessions: Sessions, media: PlayingMedia): Sessions =
        if (sessions[media.pageId] == media.startedAt) sessions else sessions + (media.pageId to media.startedAt)

    fun front(shelf: MediaShelf, belongs: (PlayingMedia) -> Boolean = { true }): PlayingMedia? {
        var front: PlayingMedia? = null
        for (media in shelf.values) {
            if (!belongs(media)) continue
            val current = front
            if (current == null || media.startedAt > current.startedAt || (media.startedAt == current.startedAt && media.playing && !current.playing)) front = media
        }
        return front
    }

    fun frontOnSide(shelf: MediaShelf, incognito: Boolean, belongs: (PlayingMedia) -> Boolean = { true }): PlayingMedia? =
        front(shelf) { it.isPrivate == incognito && belongs(it) }

    fun shows(media: PlayingMedia?, scene: MiniPlayerScene): Boolean {
        if (media == null || !scene.enabled || scene.covered || !scene.tabExists) return false
        if (media.isPrivate != scene.incognito) return false
        if (scene.selectedId == media.pageId) return false
        return scene.dismissed[media.pageId] != media.startedAt
    }

    fun skipControls(media: PlayingMedia, seconds: Int): SkipControls {
        val seeks = media.duration != null
        return SkipControls(
            back = if (media.canPrevious) SkipControl.Track(next = false) else if (seeks) SkipControl.Seconds(-seconds) else null,
            forward = if (media.canNext) SkipControl.Track(next = true) else if (seeks) SkipControl.Seconds(seconds) else null,
        )
    }

    fun positionAt(media: PlayingMedia, now: Double): Double {
        val moved = if (media.playing) maxOf(0.0, (now - media.at) / 1000) * media.rate else 0.0
        val position = media.position + moved
        return media.duration?.let { minOf(position, it) } ?: position
    }

    fun withOptimisticState(media: PlayingMedia, playing: Boolean, now: Double): PlayingMedia =
        if (media.playing == playing) media else media.copy(playing = playing, position = positionAt(media, now), at = now)

    fun withPending(shelf: MediaShelf, pending: Map<String, PendingState>, now: Long): MediaShelf {
        var next: MutableMap<String, PlayingMedia>? = null
        for ((pageId, hold) in pending) {
            val media = shelf[pageId] ?: continue
            if (hold.until <= now || media.playing == hold.playing) continue
            val changed = next ?: shelf.toMutableMap().also { next = it }
            changed[pageId] = withOptimisticState(media, hold.playing, now.toDouble())
        }
        return next ?: shelf
    }

    fun belongsToSpace(spaces: TabSpaces, spaceId: String?): Boolean {
        val current = spaces.current
        if (current == null || current !in spaces.known) return true
        val space = if (spaceId != null && spaceId in spaces.known) spaceId else spaces.defaultId
        return space == current
    }

    fun spacesSplit(spaces: TabSpaces): Boolean = spaces.current?.let { it in spaces.known } == true

    private const val SEPARATORS = " \t\n-–—:|·•"

    private val collator: Collator = Collator.getInstance(Locale.ROOT).apply { strength = Collator.SECONDARY }

    private fun same(a: String, b: String): Boolean = collator.compare(a, b) == 0

    private fun isSeparator(c: Char): Boolean = c in SEPARATORS || c.isWhitespace()

    fun titleWithoutArtist(title: String, artist: String): String {
        if (artist.isEmpty() || title.length <= artist.length) return title
        val head = title.take(artist.length)
        val afterHead = title.drop(artist.length)
        if (same(head, artist) && isSeparator(afterHead.first())) {
            val rest = afterHead.dropWhile(::isSeparator).trim()
            if (rest.isNotEmpty()) return rest
        }
        val tail = title.takeLast(artist.length)
        val beforeTail = title.dropLast(artist.length)
        if (same(tail, artist) && isSeparator(beforeTail.last())) {
            val rest = beforeTail.dropLastWhile(::isSeparator).trim()
            if (rest.isNotEmpty()) return rest
        }
        return title
    }

    fun lines(media: PlayingMedia, tabTitle: String, host: String): MiniPlayerLines {
        val artist = media.artist.trim()
        val full = media.title.trim().ifEmpty { tabTitle.trim() }.ifEmpty { host }
        val title = titleWithoutArtist(full, artist)
        val detail = if (artist.isNotEmpty() && !same(artist, title)) artist else host
        return MiniPlayerLines(title, if (same(detail, title)) "" else detail)
    }

    fun controlsThatFit(plateWidth: Float, fontScale: Float, back: Boolean, forward: Boolean): FittingControls {
        val titleRoom = 96f * fontScale.coerceIn(1f, 1.35f)
        val lead = 8f + 40f + 10f + titleRoom + 4f + 6f
        var shownBack = back
        var shownForward = forward
        val needs = { lead + CONTROL_TARGET_DP * (2 + (if (shownBack) 1 else 0) + (if (shownForward) 1 else 0)) }
        if (needs() > plateWidth && shownBack) shownBack = false
        if (needs() > plateWidth && shownForward) shownForward = false
        return FittingControls(shownBack, shownForward)
    }
}
