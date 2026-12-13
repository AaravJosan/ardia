package com.ardia.android.media

import com.ardia.browser.PageMediaSettings
import com.ardia.browser.PageMediaSettingsStore
import com.ardia.mobile.SettingKey
import com.ardia.mobile.SettingValue

data class MediaPreferences(
    val keepsPlaying: Boolean = true,
    val automaticPictureInPicture: Boolean = true,
    val miniPlayer: Boolean = true,
    val miniPlayerEverySpace: Boolean = false,
    val skipSeconds: Int = STANDARD_SKIP,
) {
    val engineSettings: PageMediaSettings get() = PageMediaSettings(keepsPlaying, skipSeconds, automaticPictureInPicture)

    companion object {
        const val STANDARD_SKIP = PageMediaSettingsStore.STANDARD_SKIP
        val SKIP_CHOICES = listOf(10, 15, 30)

        fun of(values: Map<SettingKey, SettingValue>): MediaPreferences {
            val standard = MediaPreferences()
            fun flag(key: SettingKey, fallback: Boolean) = (values[key] as? SettingValue.Bool)?.v1 ?: fallback
            return MediaPreferences(
                keepsPlaying = flag(SettingKey.KEEPS_PLAYING, standard.keepsPlaying),
                automaticPictureInPicture = flag(SettingKey.AUTO_PICTURE_IN_PICTURE, standard.automaticPictureInPicture),
                miniPlayer = flag(SettingKey.MINI_PLAYER, standard.miniPlayer),
                miniPlayerEverySpace = flag(SettingKey.MINI_PLAYER_EVERY_SPACE, standard.miniPlayerEverySpace),
                skipSeconds = skipOf((values[SettingKey.MEDIA_SKIP_SECONDS] as? SettingValue.Text)?.v1),
            )
        }

        fun skipOf(text: String?): Int = text?.toIntOrNull()?.takeIf { it in SKIP_CHOICES } ?: STANDARD_SKIP

        fun skipValue(seconds: Int): SettingValue = SettingValue.Text((seconds.takeIf { it in SKIP_CHOICES } ?: STANDARD_SKIP).toString())

        fun engineCarryOver(stored: Map<String, *>): Map<SettingKey, SettingValue> = buildMap {
            (stored[PageMediaSettingsStore.KEEPS_PLAYING] as? Boolean)?.let { put(SettingKey.KEEPS_PLAYING, SettingValue.Bool(it)) }
            (stored[PageMediaSettingsStore.AUTOMATIC_PICTURE_IN_PICTURE] as? Boolean)?.let { put(SettingKey.AUTO_PICTURE_IN_PICTURE, SettingValue.Bool(it)) }
            (stored[PageMediaSettingsStore.SKIP_SECONDS] as? Int)?.takeIf { it in SKIP_CHOICES }?.let { put(SettingKey.MEDIA_SKIP_SECONDS, skipValue(it)) }
        }
    }
}

object MediaPreferenceCarryOver {
    const val CARRIED = "carriedToCoreSettings"

    fun pending(stored: Map<String, *>): Boolean = stored[CARRIED] != true

    fun run(stored: Map<String, *>, current: (SettingKey) -> SettingValue?, write: (SettingKey, SettingValue) -> Boolean): Boolean =
        MediaPreferences.engineCarryOver(stored).all { (key, value) -> current(key) == value || write(key, value) }
}
