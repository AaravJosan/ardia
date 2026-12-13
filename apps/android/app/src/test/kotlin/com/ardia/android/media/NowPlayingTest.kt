package com.ardia.android.media

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class NowPlayingTest {
    private fun payload(pageId: String, vararg fields: Pair<String, Any?>): Map<String, Any?> = mapOf(
        "name" to NowPlaying.EVENT,
        "pageId" to pageId,
        "state" to "playing",
        "isPrivate" to false,
        "hasVideo" to true,
        "title" to "Big Buck Bunny",
        "artist" to "Blender",
        "artworkUrl" to "https://i.ytimg.com/vi/x/hq.jpg",
        "duration" to 600.0,
        "position" to 30.0,
        "rate" to 1.0,
        "at" to 1_000.0,
        "startedAt" to 500.0,
        "canPrevious" to false,
        "canNext" to false,
    ) + fields

    private fun media(pageId: String, vararg fields: Pair<String, Any?>) = checkNotNull(NowPlaying.mediaOf(payload(pageId, *fields)))

    private fun scene(
        selectedId: String? = "other",
        covered: Boolean = false,
        incognito: Boolean = false,
        tabExists: Boolean = true,
        enabled: Boolean = true,
        dismissed: Sessions = emptyMap(),
    ) = MiniPlayerScene(enabled, selectedId, covered, incognito, tabExists, dismissed)

    @Test
    fun aPageThatStopsReportingLeavesTheShelfAndOneThatNeverReportedIsLeftAlone() {
        val shelf = NowPlaying.shelve(emptyMap(), "a", media("a"))
        assertEquals("Big Buck Bunny", shelf["a"]?.title)
        assertEquals(emptyMap<String, PlayingMedia>(), NowPlaying.shelve(shelf, "a", NowPlaying.mediaOf(payload("a", "state" to "none"))))
        assertSame(shelf, NowPlaying.shelve(shelf, "b", null))
    }

    @Test
    fun onlyPlainHttpsArtworkAndFiniteNumbersAreKept() {
        val kept = media("a", "artworkUrl" to "javascript:alert(1)", "duration" to Double.POSITIVE_INFINITY, "position" to Double.NaN, "rate" to -2.0, "title" to "x".repeat(900))
        assertNull(kept.artworkUrl)
        assertNull(kept.duration)
        assertEquals(0.0, kept.position, 0.0)
        assertEquals(0.0, kept.rate, 0.0)
        assertEquals(200, kept.title.length)
        assertNull(NowPlaying.mediaOf(payload("a") + ("name" to "pages.webVideo")))
    }

    @Test
    fun theMostRecentlyStartedMediaIsInFrontPlayingOrPaused() {
        val shelf = mapOf("a" to media("a", "startedAt" to 100.0), "b" to media("b", "startedAt" to 300.0, "state" to "paused"), "c" to media("c", "startedAt" to 200.0))
        assertEquals("b", NowPlaying.front(shelf)?.pageId)
        assertEquals("c", NowPlaying.front(shelf) { it.pageId != "b" }?.pageId)
        assertNull(NowPlaying.front(emptyMap()))
    }

    @Test
    fun eachSidePicksItsOwnMedia() {
        val shelf = mapOf("normal" to media("normal", "startedAt" to 100.0), "secret" to media("secret", "startedAt" to 900.0, "isPrivate" to true))
        assertEquals("normal", NowPlaying.frontOnSide(shelf, false)?.pageId)
        assertEquals("secret", NowPlaying.frontOnSide(shelf, true)?.pageId)
        assertNull(NowPlaying.frontOnSide(mapOf("secret" to shelf.getValue("secret")), false))
    }

    @Test
    fun itShowsForMediaInAnotherTabAndOnTheStartPageOnceANewTabTookTheSelection() {
        val playing = media("a")
        assertTrue(NowPlaying.shows(playing, scene()))
        assertTrue(NowPlaying.shows(playing, scene(selectedId = "new")))
        assertTrue(NowPlaying.shows(playing, scene(selectedId = null)))
    }

    @Test
    fun itNeverShowsForMediaInTheSelectedTab() {
        assertFalse(NowPlaying.shows(media("a"), scene(selectedId = "a")))
        assertFalse(NowPlaying.shows(media("a", "state" to "paused"), scene(selectedId = "a")))
        assertFalse(NowPlaying.shows(media("p", "isPrivate" to true), scene(selectedId = "p", incognito = true)))
    }

    @Test
    fun itStaysAwayWhileCoveredWithTheSettingOffOrOnceTheTabIsGone() {
        val playing = media("a")
        assertFalse(NowPlaying.shows(playing, scene(covered = true)))
        assertFalse(NowPlaying.shows(playing, scene(enabled = false)))
        assertFalse(NowPlaying.shows(playing, scene(tabExists = false)))
        assertFalse(NowPlaying.shows(null, scene()))
    }

    @Test
    fun incognitoMediaShowsOnlyOnTheIncognitoSide() {
        assertFalse(NowPlaying.shows(media("a", "isPrivate" to true), scene()))
        assertTrue(NowPlaying.shows(media("a", "isPrivate" to true), scene(incognito = true)))
        assertFalse(NowPlaying.shows(media("a"), scene(incognito = true)))
    }

    @Test
    fun closingItHidesItForThatSessionOnly() {
        val dismissed = mapOf("a" to 500.0)
        assertFalse(NowPlaying.shows(media("a", "startedAt" to 500.0), scene(dismissed = dismissed)))
        assertTrue(NowPlaying.shows(media("a", "startedAt" to 900.0), scene(dismissed = dismissed)))
        assertTrue(NowPlaying.shows(media("b", "startedAt" to 500.0), scene(dismissed = dismissed)))
    }

    @Test
    fun skipButtonsUseTracksWhenOfferedElseSecondsAndNoneForLiveStreams() {
        assertEquals(SkipControls(SkipControl.Seconds(-15), SkipControl.Seconds(15)), NowPlaying.skipControls(media("a"), 15))
        assertEquals(SkipControls(SkipControl.Track(next = false), SkipControl.Track(next = true)), NowPlaying.skipControls(media("a", "canPrevious" to true, "canNext" to true), 30))
        assertEquals(SkipControls(null, SkipControl.Track(next = true)), NowPlaying.skipControls(media("a", "canNext" to true, "duration" to null), 10))
    }

    @Test
    fun thePositionMovesAtThePlaybackRateAndStopsAtTheEnd() {
        val playing = media("a", "position" to 10.0, "at" to 0.0, "rate" to 2.0, "duration" to 30.0)
        assertEquals(20.0, NowPlaying.positionAt(playing, 5_000.0), 0.0)
        assertEquals(30.0, NowPlaying.positionAt(playing, 60_000.0), 0.0)
        assertEquals(10.0, NowPlaying.positionAt(playing.copy(playing = false), 60_000.0), 0.0)
    }

    @Test
    fun aPressFlipsTheButtonBeforeThePageReportsBack() {
        val playing = media("a", "position" to 10.0, "at" to 0.0)
        val paused = NowPlaying.withOptimisticState(playing, false, 4_000.0)
        assertFalse(paused.playing)
        assertEquals(14.0, paused.position, 0.0)
        assertSame(paused, NowPlaying.withOptimisticState(paused, false, 9_000.0))
    }

    @Test
    fun theLinesFallBackToTheTabTitleAndTheSite() {
        fun lines(title: String, artist: String, tab: String, host: String) = NowPlaying.lines(media("a", "title" to title, "artist" to artist), tab, host)
        assertEquals(MiniPlayerLines("Song", "Band"), lines("Song", "Band", "Tab", "music.example.com"))
        assertEquals(MiniPlayerLines("Tab title", "m.youtube.com"), lines("", "", "Tab title", "m.youtube.com"))
        assertEquals(MiniPlayerLines("m.youtube.com", ""), lines("", "", "  ", "m.youtube.com"))
        assertEquals(MiniPlayerLines("Same", "site.com"), lines("Same", "Same", "Tab", "site.com"))
        assertEquals(MiniPlayerLines("same", ""), lines("same", "Same", "Tab", "SAME"))
    }

    @Test
    fun aTitleThatStartsOrEndsWithTheChannelKeepsTheRestOnTop() {
        fun lines(title: String, artist: String) = NowPlaying.lines(media("a", "title" to title, "artist" to artist), "Tab", "site.com")
        assertEquals(MiniPlayerLines("Livestream - AMA", "Varun Mayya"), lines("Varun Mayya Livestream - AMA", "Varun Mayya"))
        assertEquals(MiniPlayerLines("Song", "Band"), lines("Band – Song", "Band"))
        assertEquals(MiniPlayerLines("Song", "band"), lines("Song | Band", "band"))
        assertEquals(MiniPlayerLines("Bandwagon live", "Band"), lines("Bandwagon live", "Band"))
        assertEquals(MiniPlayerLines("Band -", "Band"), lines("Band -", "Band"))
        assertEquals("Band: ", NowPlaying.titleWithoutArtist("Band: ", "Band"))
        assertEquals("Song", NowPlaying.titleWithoutArtist("Song", ""))
    }

    @Test
    fun everyControlKeepsItsTargetAndSkipButtonsGiveWayOnNarrowPlatesAndLargeText() {
        assertEquals(FittingControls(back = true, forward = true), NowPlaying.controlsThatFit(480f, 1f, back = true, forward = true))
        assertEquals(FittingControls(back = false, forward = true), NowPlaying.controlsThatFit(340f, 1f, back = true, forward = true))
        assertEquals(FittingControls(back = false, forward = false), NowPlaying.controlsThatFit(300f, 1f, back = true, forward = true))
        assertEquals(FittingControls(back = false, forward = true), NowPlaying.controlsThatFit(360f, 3f, back = true, forward = true))
        assertEquals(FittingControls(back = false, forward = false), NowPlaying.controlsThatFit(320f, 3f, back = true, forward = true))
    }

    @Test
    fun aPressedStateShowsAtOnceGivesWayToTheNextReportAndLapses() {
        val shelf = mapOf("a" to media("a", "position" to 10.0, "at" to 0.0))
        assertFalse(NowPlaying.withPending(shelf, mapOf("a" to PendingState(false, 2_000)), 1_000).getValue("a").playing)
        assertSame(shelf, NowPlaying.withPending(shelf, mapOf("a" to PendingState(false, 2_000)), 2_500))
        assertSame(shelf, NowPlaying.withPending(shelf, mapOf("a" to PendingState(true, 2_000)), 1_000))
        assertSame(shelf, NowPlaying.withPending(shelf, mapOf("gone" to PendingState(false, 2_000)), 1_000))
    }

    @Test
    fun aPagesCloseAndShownCountLastForItsSessionAndEndWithIt() {
        val sessions = mapOf("a" to 500.0, "b" to 700.0)
        assertSame(sessions, NowPlaying.sessionsAfter(sessions, "a", media("a", "startedAt" to 500.0, "state" to "paused")))
        assertSame(sessions, NowPlaying.sessionsAfter(sessions, "c", media("c", "startedAt" to 900.0)))
        assertEquals(mapOf("b" to 700.0), NowPlaying.sessionsAfter(sessions, "a", media("a", "startedAt" to 900.0)))
        assertEquals(mapOf("a" to 500.0), NowPlaying.sessionsAfter(sessions, "b", null))
        val dismissed = NowPlaying.withSession(NowPlaying.withSession(emptyMap(), media("a")), media("b", "startedAt" to 700.0, "isPrivate" to true))
        assertSame(dismissed, NowPlaying.withSession(dismissed, media("a")))
    }
}
