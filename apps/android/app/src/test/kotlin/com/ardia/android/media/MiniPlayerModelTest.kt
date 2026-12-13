package com.ardia.android.media

import com.ardia.browser.PageMediaSettings
import com.ardia.browser.PageMediaSettingsStore
import com.ardia.mobile.Core
import com.ardia.mobile.CoreConfig
import com.ardia.mobile.SettingKey
import com.ardia.mobile.SettingValue
import com.ardia.mobile.Tab
import com.ardia.mobile.TabOrigin
import com.ardia.mobile.TabSpaces
import com.ardia.mobile.TabsSnapshot
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File

class MiniPlayerModelTest {
    @get:Rule
    val folder = TemporaryFolder()

    private fun tab(id: String, isPrivate: Boolean = false, spaceId: String? = null) = Tab(
        id = id,
        url = "https://$id.example.com/",
        title = id,
        createdMs = 0,
        lastActiveMs = 0,
        archivedAtMs = null,
        position = 0.0,
        spaceId = spaceId,
        faviconUrl = null,
        themeColor = null,
        snapshotFile = null,
        origin = TabOrigin.TYPED,
        receivedKey = null,
        receivedFromDevice = null,
        pinnedKey = null,
        isPrivate = isPrivate,
    )

    private fun snapshot(tabs: List<Tab>, selectedId: String? = "selected", spaces: TabSpaces = TabSpaces(null, null, emptyList())) =
        TabsSnapshot(1u, tabs.filter { !it.isPrivate }, tabs.filter { it.isPrivate }, selectedId, 0u, false, spaces)

    private fun report(pageId: String, startedAt: Double, isPrivate: Boolean = false, state: String = "playing") = mapOf(
        "name" to NowPlaying.EVENT,
        "pageId" to pageId,
        "state" to state,
        "isPrivate" to isPrivate,
        "title" to "Song",
        "startedAt" to startedAt,
        "duration" to 100.0,
    )

    private fun view(state: MediaShelfState, snapshot: TabsSnapshot, incognito: Boolean = false, preferences: MediaPreferences = MediaPreferences(), cover: MiniPlayerCover = MiniPlayerCover()) =
        MiniPlayerModel.view(state, snapshot, incognito, preferences, cover, 0)

    @Test
    fun mediaInAnotherTabShowsAndGoesAwayWhenItsTabCloses() {
        val state = MediaShelfState().took(report("music", 100.0))
        val open = snapshot(listOf(tab("selected"), tab("music")))
        assertTrue(view(state, open).shows)
        assertEquals("music", view(state, open).tab?.id)
        val closed = snapshot(listOf(tab("selected")))
        assertFalse(view(state, closed).shows)
        assertEquals(MediaShelfState(), state.keeping(setOf("selected")))
        assertSame(state, state.keeping(setOf("selected", "music")))
    }

    @Test
    fun theSettingTurnsItOffAndAnyCoverHidesIt() {
        val state = MediaShelfState().took(report("music", 100.0))
        val open = snapshot(listOf(tab("selected"), tab("music")))
        assertFalse(view(state, open, preferences = MediaPreferences(miniPlayer = false)).shows)
        assertNull(view(state, open, preferences = MediaPreferences(miniPlayer = false)).media)
        listOf(
            MiniPlayerCover(searching = true),
            MiniPlayerCover(pageMenu = true),
            MiniPlayerCover(linkMenu = true),
            MiniPlayerCover(library = true),
            MiniPlayerCover(archive = true),
            MiniPlayerCover(settings = true),
            MiniPlayerCover(onboarding = true),
            MiniPlayerCover(reading = true),
            MiniPlayerCover(pageRequest = true),
            MiniPlayerCover(fullscreen = true),
        ).forEach { assertFalse(it.toString(), view(state, open, cover = it).shows) }
    }

    @Test
    fun privateMediaStaysOnTheIncognitoSideAndAMislabelledReportNeverCrosses() {
        val state = MediaShelfState().took(report("secret", 100.0, isPrivate = true)).took(report("mislabelled", 200.0, isPrivate = false))
        val tabs = snapshot(listOf(tab("selected"), tab("secret", isPrivate = true), tab("mislabelled", isPrivate = true)))
        assertNull(view(state, tabs, incognito = false).media)
        assertEquals("secret", view(state, tabs, incognito = true).media?.pageId)
        assertTrue(view(state, tabs, incognito = true).shows)
    }

    @Test
    fun withSpacesSplitItShowsOnlyInThePlayingSpaceUnlessEverySpaceIsOn() {
        val split = TabSpaces(current = "work", defaultId = "home", known = listOf("home", "work"))
        val tabs = snapshot(listOf(tab("selected", spaceId = "work"), tab("music", spaceId = "home"), tab("private", isPrivate = true)), spaces = split)
        val state = MediaShelfState().took(report("music", 100.0))
        assertFalse(view(state, tabs).shows)
        assertTrue(view(state, tabs, preferences = MediaPreferences(miniPlayerEverySpace = true)).shows)
        val unspaced = snapshot(listOf(tab("selected", spaceId = "work"), tab("music")), spaces = split.copy(current = "home"))
        assertTrue(view(state, unspaced).shows)
        val privateState = MediaShelfState().took(report("private", 100.0, isPrivate = true))
        assertTrue(view(privateState, tabs, incognito = true).shows)
        assertTrue(NowPlaying.spacesSplit(split))
        assertFalse(NowPlaying.spacesSplit(split.copy(current = "gone")))
    }

    @Test
    fun closingHidesThatSessionAndANewStartBringsItBack() {
        val playing = MediaShelfState().took(report("music", 100.0))
        val tabs = snapshot(listOf(tab("selected"), tab("music")))
        val closed = playing.copy(dismissed = NowPlaying.withSession(playing.dismissed, playing.shelf.getValue("music")))
        assertFalse(view(closed, tabs).shows)
        assertFalse(view(closed.took(report("music", 100.0, state = "paused")), tabs).shows)
        assertTrue(view(closed.took(report("music", 300.0)), tabs).shows)
        assertFalse(view(closed.took(report("music", 100.0, state = "none")), tabs).shows)
    }

    @Test
    fun preferencesReadTheCoreKeysWithExpoDefaults() {
        assertEquals(MediaPreferences(), MediaPreferences.of(emptyMap()))
        val values = mapOf(
            SettingKey.KEEPS_PLAYING to SettingValue.Bool(false),
            SettingKey.AUTO_PICTURE_IN_PICTURE to SettingValue.Bool(false),
            SettingKey.MINI_PLAYER to SettingValue.Bool(false),
            SettingKey.MINI_PLAYER_EVERY_SPACE to SettingValue.Bool(true),
            SettingKey.MEDIA_SKIP_SECONDS to SettingValue.Text("30"),
        )
        val read = MediaPreferences.of(values)
        assertEquals(MediaPreferences(false, false, false, true, 30), read)
        assertEquals(PageMediaSettings(keepsPlaying = false, skipSeconds = 30, automaticPictureInPicture = false), read.engineSettings)
        assertEquals(15, MediaPreferences.skipOf("45"))
    }

    @Test
    fun theEngineFileCarriesIntoTheCoreOnceAndOnlyItsValidValues() {
        val written = mutableMapOf<SettingKey, SettingValue>()
        val stored = mapOf(PageMediaSettingsStore.KEEPS_PLAYING to false, PageMediaSettingsStore.SKIP_SECONDS to 45, PageMediaSettingsStore.AUTOMATIC_PICTURE_IN_PICTURE to true)
        assertTrue(MediaPreferenceCarryOver.pending(stored))
        assertTrue(MediaPreferenceCarryOver.run(stored, { written[it] }) { key, value -> written[key] = value; true })
        assertEquals(mapOf(SettingKey.KEEPS_PLAYING to SettingValue.Bool(false), SettingKey.AUTO_PICTURE_IN_PICTURE to SettingValue.Bool(true)), written)
        assertFalse(MediaPreferenceCarryOver.pending(stored + (MediaPreferenceCarryOver.CARRIED to true)))
        assertFalse(MediaPreferenceCarryOver.run(stored, { null }) { _, _ -> false })
        assertTrue(MediaPreferenceCarryOver.run(emptyMap<String, Any>(), { null }) { _, _ -> false })
    }

    @Test
    fun theMediaKeysRoundTripThroughTheRustCore() = runBlocking {
        val core = Core.open(
            CoreConfig(
                dataDir = File(folder.root, "core").absolutePath,
                appGroupDir = File(folder.root, "group").apply { mkdirs() }.absolutePath,
                legacyExpoDb = null,
                workerThreads = 1u,
                checkIntegrity = true,
            ),
        )
        val settings = core.settings()
        assertEquals(MediaPreferences(), MediaPreferences.of(settings.all().associate { it.key to it.value }))
        val stored = mapOf(PageMediaSettingsStore.KEEPS_PLAYING to false, PageMediaSettingsStore.SKIP_SECONDS to 30)
        assertTrue(MediaPreferenceCarryOver.run(stored, { settings.get(it) }) { key, value -> runCatching { settings.set(key, value) }.isSuccess })
        settings.set(SettingKey.MINI_PLAYER_EVERY_SPACE, SettingValue.Bool(true))
        val read = MediaPreferences.of(settings.all().associate { it.key to it.value })
        assertEquals(MediaPreferences(keepsPlaying = false, miniPlayerEverySpace = true, skipSeconds = 30), read)
    }
}
