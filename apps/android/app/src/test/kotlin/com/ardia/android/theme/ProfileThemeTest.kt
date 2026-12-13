package com.ardia.android.theme

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs

class ProfileThemeTest {
    private val macJson = """
        {"stops":[{"color":{"r":0.9,"g":0.2,"b":0.3,"a":1},"x":0.8,"y":0.4},{"color":{"r":0.1,"g":0.3,"b":0.9},"x":0.2,"y":0.6}],
        "intensity":0.7,"grain":0.4,"texture":"denim","translucency":0.5,"angle":-90,"mode":"dark",
        "dark":{"stops":[{"color":{"r":0.2,"g":0.1,"b":0.1,"a":1},"x":0.5,"y":0.5}],"intensity":2,"grain":0,"texture":"bogus","translucency":1}}
    """.trimIndent()

    @Test
    fun readsTheThemeJsonTheMacAndExpoStore() {
        val theme = ProfileTheme.parse(macJson)!!
        assertEquals(ThemeMode.Dark, theme.mode)
        assertEquals(2, theme.look.stops.size)
        assertEquals(ThemeTexture.Denim, theme.look.texture)
        assertEquals(270.0, theme.look.angle!!, 0.0)
        assertEquals(1.0, theme.dark!!.intensity, 0.0)
        assertEquals(ThemeTexture.Grain, theme.dark!!.texture)
    }

    @Test
    fun writesJsonThatReadsBackUnchanged() {
        val theme = ProfileTheme.parse(macJson)!!
        assertEquals(theme, ProfileTheme.parse(theme.toJson()))
    }

    @Test
    fun refusesThemesWithoutAUsableColor() {
        assertNull(ProfileTheme.parse("""{"stops":[{"color":{"r":"x"}}]}"""))
        assertNull(ProfileTheme.parse("""{"stops":[]}"""))
        assertNull(ProfileTheme.parse("not json"))
        assertNull(ProfileTheme.parse(" ".repeat(ProfileTheme.LONGEST_STORED + 1)))
    }

    @Test
    fun keepsAtMostThreeStops() {
        val stop = """{"color":{"r":0.5,"g":0.5,"b":0.5},"x":0.5,"y":0.5}"""
        val theme = ProfileTheme.parse("""{"stops":[${List(6) { stop }.joinToString(",")}]}""")!!
        assertEquals(ThemeLook.MAX_STOPS, theme.look.stops.size)
    }

    @Test
    fun addingAndRemovingStopsStaysWithinBounds() {
        var look = ProfileTheme.starting(ProfileTheme.hexColor(0xC1575C)).look
        look = look.withAddedStop().withAddedStop()
        assertEquals(ThemeLook.MAX_STOPS, look.stops.size)
        look = look.withoutStop(0).withoutStop(0).withoutStop(0)
        assertEquals(1, look.stops.size)
    }

    @Test
    fun movingAStopKeepsItsBrightness() {
        val look = ProfileTheme.starting(ProfileTheme.hexColor(0x3EB489)).look.withStopLightness(0, 0.3)
        val moved = look.withStopAt(0, 0.1, 0.5)
        assertEquals(0.3, ThemeLook.lightness(moved.stops[0]), 0.01)
        assertEquals(0.1, moved.stops[0].x, 0.0)
    }

    @Test
    fun angleWrapsIntoAWholeDegree() {
        val look = ProfileTheme.starting(ProfileTheme.hexColor(0xC07A98)).look
        assertEquals(330.0, look.withAngle(-30.4).angle!!, 0.0)
        assertEquals(1.0, look.withAngle(721.0).angle!!, 0.0)
    }

    @Test
    fun startingThemeCentresOnTheSwatchHue() {
        val swatch = ProfileTheme.hexColor(0x4691C3)
        val theme = ProfileTheme.starting(swatch)
        val hue = Hsl.of(theme.accent).first
        assertTrue(abs(hue - Hsl.of(swatch).first) < 0.1)
    }

    @Test
    fun splitThemesEditTheHalfThatShows() {
        val theme = ProfileTheme.parse(macJson)!!
        val (look, editsDark) = theme.editing(appDark = false)
        assertEquals(true, editsDark)
        val replaced = theme.replacing(look.withAngle(10.0), editsDark)
        assertEquals(10.0, replaced.dark!!.angle!!, 0.0)
        assertEquals(theme.look, replaced.look)
    }

    @Test
    fun presetEditsRoundTripAndDropUnknownKeys() {
        val theme = ProfileTheme.starting(ProfileTheme.hexColor(0xD87249))
        val json = ProfileTheme.presetsJson(mapOf("orange" to theme))
        assertEquals(mapOf("orange" to theme), ProfileTheme.presets(json, Appearance.presetKeys))
        assertTrue(ProfileTheme.presets("""{"teal":{"stops":[]},"orange":5}""", Appearance.presetKeys).isEmpty())
    }
}
