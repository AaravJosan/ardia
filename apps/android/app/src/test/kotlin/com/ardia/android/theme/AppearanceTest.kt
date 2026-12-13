package com.ardia.android.theme

import com.ardia.design.ProfileLook
import com.ardia.mobile.SettingKey
import com.ardia.mobile.SettingValue
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AppearanceTest {
    private class Store(initial: Map<SettingKey, SettingValue> = emptyMap()) : AppearanceWriter {
        val values = initial.toMutableMap()
        override fun write(key: SettingKey, value: SettingValue) {
            if (value is SettingValue.Unset) values.remove(key) else values[key] = value
        }
        val appearance: Appearance get() = Appearance.of(values)
        fun edits(syncEnabled: Boolean = false) = ThemeEdits(appearance, this, syncEnabled)
    }

    private val glass = mapOf<SettingKey, SettingValue>(SettingKey.MATERIAL_YOU to SettingValue.Bool(false))

    @Test
    fun unsetMaterialKeepsTheMaterialLookAndExpoGlassCarriesOver() {
        assertEquals(InterfaceChoice.Material, Appearance().style)
        assertEquals(InterfaceChoice.Glass, Store(glass).appearance.style)
        assertEquals(InterfaceChoice.Classic, Store(glass + (SettingKey.INTERFACE_STYLE to SettingValue.Text("classic"))).appearance.style)
    }

    @Test
    fun matchingTheMacLocksEditing() {
        assertNull(Appearance().target(syncEnabled = true))
        assertEquals(ThemeTarget.Preset(ProfileLook.Preset.Plum), Appearance().target(syncEnabled = false))
    }

    @Test
    fun savingAPresetEditKeepsThePresetChosenAndPaintsIt() {
        val store = Store(glass + (SettingKey.COLOR to SettingValue.Text("blue")))
        val target = ThemeTarget.Preset(ProfileLook.Preset.Blue)
        val theme = store.appearance.starting(target, ProfileLook.plum).let { it.copy(look = it.look.withAddedStop()) }
        store.edits().save(theme, target)
        val appearance = store.appearance
        assertEquals("blue", appearance.color)
        assertEquals(theme, appearance.presetThemes["blue"])
        assertEquals(ProfileLook.Preset.Blue, appearance.editedPreset)
        assertEquals(theme, appearance.ownTheme)
        assertTrue(appearance.look().showsTheme(dark = false, themed = true))
    }

    @Test
    fun materialIgnoresPresetEditsButKeepsThem() {
        val theme = ProfileTheme.starting(ProfileTheme.hexColor(0x4691C3))
        val store = Store(mapOf(SettingKey.COLOR to SettingValue.Text("blue"), SettingKey.PRESET_THEMES to SettingValue.Text(ProfileTheme.presetsJson(mapOf("blue" to theme)))))
        assertNull(store.appearance.ownTheme)
        assertNull(store.appearance.editedPreset)
        assertEquals(theme, store.appearance.presetThemes["blue"])
    }

    @Test
    fun resetRemovesOnlyThatPresetsEdits() {
        val store = Store(glass + (SettingKey.COLOR to SettingValue.Text("blue")))
        store.edits().save(ProfileTheme.starting(ProfileTheme.hexColor(0xC1575C)), ThemeTarget.Preset(ProfileLook.Preset.Red))
        store.edits().save(ProfileTheme.starting(ProfileTheme.hexColor(0x4691C3)), ThemeTarget.Preset(ProfileLook.Preset.Blue))
        store.edits().reset(ProfileLook.Preset.Blue)
        assertEquals(setOf("red"), store.appearance.presetThemes.keys)
    }

    @Test
    fun choosingCustomStartsFromTheCurrentLookOnce() {
        val store = Store(glass + (SettingKey.COLOR to SettingValue.Text("orange")))
        store.edits().chooseCustom(ProfileLook.of(ProfileLook.Preset.Orange))
        val first = store.appearance.customTheme
        assertNotNull(first)
        assertEquals(CUSTOM_CHOICE, store.appearance.color)
        store.write(SettingKey.COLOR, SettingValue.Text("green"))
        store.edits().chooseCustom(ProfileLook.of(ProfileLook.Preset.Green))
        assertEquals(first, store.appearance.customTheme)
    }

    @Test
    fun stoppingMatchingKeepsTheMacsLook() {
        val store = Store(glass)
        store.edits(syncEnabled = true).matchMac(false, ProfileLook.of(ProfileLook.Preset.Pink))
        assertEquals("pink", store.appearance.color)
        store.edits(syncEnabled = true).matchMac(true, ProfileLook.of(ProfileLook.Preset.Pink))
        assertNull(store.appearance.color)
        store.edits(syncEnabled = true).matchMac(false, ProfileLook.of("#123456"))
        assertEquals(CUSTOM_CHOICE, store.appearance.color)
        assertNotNull(store.appearance.customTheme)
    }

    @Test
    fun choosingAStyleWritesOnlyWhatChanges() {
        val store = Store()
        store.edits().chooseStyle(InterfaceChoice.Classic)
        assertEquals(InterfaceChoice.Classic, store.appearance.style)
        store.edits().chooseStyle(InterfaceChoice.Material)
        assertEquals(InterfaceChoice.Material, store.appearance.style)
        assertEquals(SettingValue.Text("classic"), store.values[SettingKey.INTERFACE_STYLE])
        store.edits().chooseStyle(InterfaceChoice.Glass)
        assertEquals(InterfaceChoice.Glass, store.appearance.style)
    }

    @Test
    fun wallpaperColorsOnlyApplyInMaterial() {
        assertTrue(Appearance().usesWallpaper)
        assertFalse(Store(glass).appearance.usesWallpaper)
        assertFalse(Appearance(color = "blue").usesWallpaper)
        assertTrue(Appearance(color = "blue", wallpaperColors = true).usesWallpaper)
    }

    @Test
    fun customPaintsInEveryStyle() {
        val theme = ProfileTheme.starting(ProfileTheme.hexColor(0xE3AC38))
        val appearance = Appearance(color = CUSTOM_CHOICE, customTheme = theme)
        assertEquals(theme, appearance.ownTheme)
        assertEquals("yellow", ThemeChoice(appearance).seedKey())
    }
}
