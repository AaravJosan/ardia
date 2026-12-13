package com.ardia.android.theme

import androidx.compose.runtime.Immutable
import com.ardia.design.ProfileLook
import com.ardia.mobile.SettingKey
import com.ardia.mobile.SettingValue

enum class InterfaceChoice(val key: String, val title: String) {
    Glass("glass", "Glass"),
    Classic("classic", "Classic"),
    Material("material", "Material 3"),
}

enum class BarTintChoice(val key: String, val title: String) {
    Bar("bar", "Whole Bar"),
    Plus("plus", "New Tab Button"),
    None("none", "None"),
    ;

    companion object {
        fun of(key: String?): BarTintChoice = entries.firstOrNull { it.key == key } ?: None
    }
}

sealed interface ThemeTarget {
    val choice: String

    data object Custom : ThemeTarget {
        override val choice: String = CUSTOM_CHOICE
    }

    data class Preset(val preset: ProfileLook.Preset) : ThemeTarget {
        override val choice: String = preset.key
    }
}

const val CUSTOM_CHOICE = "custom"

const val CLARITY_STANDARD = 0.5

@Immutable
data class Appearance(
    val color: String? = null,
    val customTheme: ProfileTheme? = null,
    val presetThemes: Map<String, ProfileTheme> = emptyMap(),
    val wallpaperColors: Boolean? = null,
    val materialYou: Boolean? = null,
    val interfaceStyle: String = "glass",
    val clarity: Double = CLARITY_STANDARD,
    val barMatchesPage: Boolean = true,
    val barTint: BarTintChoice = BarTintChoice.None,
    val tintsNewTabMenu: Boolean = false,
    val scheme: String = "matchMac",
    val deckGrid: Boolean = false,
) {
    val material: Boolean get() = materialYou ?: true

    val style: InterfaceChoice get() = when {
        material -> InterfaceChoice.Material
        interfaceStyle == InterfaceChoice.Classic.key -> InterfaceChoice.Classic
        else -> InterfaceChoice.Glass
    }

    val isCustom: Boolean get() = color == CUSTOM_CHOICE

    val preset: ProfileLook.Preset? get() = ProfileLook.Preset.fromKey(color)

    val usesWallpaper: Boolean get() = material && (wallpaperColors ?: (preset == null))

    val ownTheme: ProfileTheme? get() = when {
        color == null -> null
        isCustom -> customTheme
        material -> null
        else -> presetThemes[color]
    }

    val editedPreset: ProfileLook.Preset? get() = preset?.takeIf { !material && presetThemes.containsKey(it.key) }

    fun matchingMac(syncEnabled: Boolean): Boolean = syncEnabled && color == null

    fun target(syncEnabled: Boolean): ThemeTarget? = when {
        matchingMac(syncEnabled) -> null
        isCustom -> ThemeTarget.Custom
        else -> ThemeTarget.Preset(preset ?: ProfileLook.Preset.Plum)
    }

    fun stored(target: ThemeTarget): ProfileTheme? = when (target) {
        ThemeTarget.Custom -> customTheme
        is ThemeTarget.Preset -> presetThemes[target.preset.key]
    }

    fun starting(target: ThemeTarget, current: ProfileLook): ProfileTheme = stored(target) ?: when (target) {
        ThemeTarget.Custom -> ProfileTheme.starting(swatchOf(current))
        is ThemeTarget.Preset -> ProfileTheme.starting(ProfileTheme.hexColor(target.preset.swatchHex))
    }

    fun look(): ProfileLook {
        ownTheme?.let { return lookOf(it, preset) }
        return ProfileLook.forApp(color, syncEnabled = false)
    }

    companion object {
        val presetKeys: List<String> = ProfileLook.Preset.entries.map { it.key }

        fun of(values: Map<SettingKey, SettingValue>): Appearance {
            fun text(key: SettingKey): String? = (values[key] as? SettingValue.Text)?.v1
            fun flag(key: SettingKey): Boolean? = (values[key] as? SettingValue.Bool)?.v1
            return Appearance(
                color = text(SettingKey.COLOR),
                customTheme = ProfileTheme.parse(text(SettingKey.CUSTOM_THEME)),
                presetThemes = ProfileTheme.presets(text(SettingKey.PRESET_THEMES), presetKeys),
                wallpaperColors = flag(SettingKey.DYNAMIC_COLORS),
                materialYou = flag(SettingKey.MATERIAL_YOU),
                interfaceStyle = text(SettingKey.INTERFACE_STYLE) ?: "glass",
                clarity = (values[SettingKey.GLASS_CLARITY] as? SettingValue.Number)?.v1?.takeIf { it.isFinite() }?.coerceIn(0.0, 1.0) ?: CLARITY_STANDARD,
                barMatchesPage = flag(SettingKey.BAR_MATCHES_PAGE) ?: true,
                barTint = BarTintChoice.of(text(SettingKey.BAR_TINT)),
                tintsNewTabMenu = flag(SettingKey.TINT_NEW_TAB_MENU) ?: false,
                scheme = text(SettingKey.SCHEME_CHOICE) ?: "matchMac",
                deckGrid = flag(SettingKey.DECK_GRID) ?: false,
            )
        }

        fun lookOf(theme: ProfileTheme, preset: ProfileLook.Preset? = null): ProfileLook {
            val dark = theme.dark?.palette ?: if (theme.mode == ThemeMode.Dark) theme.look.palette else null
            val light = theme.look.palette
            val colors = if (light.size == 1) light + light else light
            return ProfileLook.of(preset?.key, colors, dark?.let { if (it.size == 1) it + it else it })
        }

        fun swatchOf(look: ProfileLook): ThemeColor {
            val color = look.swatchColor
            return ThemeColor(color.red.toDouble(), color.green.toDouble(), color.blue.toDouble())
        }
    }
}

val ProfileLook.Preset.swatchHex: Long get() = when (this) {
    ProfileLook.Preset.Plum -> 0xC07A98
    ProfileLook.Preset.Blue -> 0x4691C3
    ProfileLook.Preset.Purple -> 0x7873AF
    ProfileLook.Preset.Pink -> 0xD37B8B
    ProfileLook.Preset.Red -> 0xC1575C
    ProfileLook.Preset.Orange -> 0xD87249
    ProfileLook.Preset.Yellow -> 0xE3AC38
    ProfileLook.Preset.Green -> 0x3EB489
    ProfileLook.Preset.Neutral -> 0x8E8E93
}

interface AppearanceWriter {
    fun write(key: SettingKey, value: SettingValue)
}

class ThemeEdits(private val appearance: Appearance, private val writer: AppearanceWriter, private val syncEnabled: Boolean) {
    private fun text(key: SettingKey, value: String) = writer.write(key, SettingValue.Text(value))

    fun choose(preset: ProfileLook.Preset) {
        text(SettingKey.COLOR, preset.key)
        if (appearance.material) writer.write(SettingKey.DYNAMIC_COLORS, SettingValue.Bool(false))
    }

    fun chooseCustom(current: ProfileLook) {
        if (appearance.isCustom && appearance.customTheme != null) return
        if (appearance.customTheme == null) text(SettingKey.CUSTOM_THEME, ProfileTheme.starting(Appearance.swatchOf(current)).toJson())
        text(SettingKey.COLOR, CUSTOM_CHOICE)
    }

    fun save(theme: ProfileTheme, target: ThemeTarget) {
        when (target) {
            ThemeTarget.Custom -> text(SettingKey.CUSTOM_THEME, theme.toJson())
            is ThemeTarget.Preset -> text(SettingKey.PRESET_THEMES, ProfileTheme.presetsJson(appearance.presetThemes + (target.preset.key to theme)))
        }
        text(SettingKey.COLOR, target.choice)
    }

    fun reset(preset: ProfileLook.Preset) {
        if (!appearance.presetThemes.containsKey(preset.key)) return
        text(SettingKey.PRESET_THEMES, ProfileTheme.presetsJson(appearance.presetThemes - preset.key))
    }

    fun matchMac(on: Boolean, current: ProfileLook) {
        if (on) {
            writer.write(SettingKey.COLOR, SettingValue.Unset)
            return
        }
        val preset = current.preset
        if (preset != null) {
            text(SettingKey.COLOR, preset.key)
            return
        }
        if (appearance.customTheme == null) text(SettingKey.CUSTOM_THEME, ProfileTheme.starting(Appearance.swatchOf(current)).toJson())
        text(SettingKey.COLOR, CUSTOM_CHOICE)
    }

    fun chooseStyle(choice: InterfaceChoice) {
        if (choice == appearance.style) return
        if (choice != InterfaceChoice.Material) text(SettingKey.INTERFACE_STYLE, choice.key)
        val wantsMaterial = choice == InterfaceChoice.Material
        if (appearance.material != wantsMaterial) writer.write(SettingKey.MATERIAL_YOU, SettingValue.Bool(wantsMaterial))
    }

    val target: ThemeTarget? get() = appearance.target(syncEnabled)
}
