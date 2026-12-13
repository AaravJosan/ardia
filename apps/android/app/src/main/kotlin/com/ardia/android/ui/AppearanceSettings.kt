package com.ardia.android.ui

import android.os.Build
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import com.ardia.android.browse.Browser
import com.ardia.android.theme.Appearance
import com.ardia.android.theme.AppearanceWriter
import com.ardia.android.theme.BarTintChoice
import com.ardia.android.theme.InterfaceChoice
import com.ardia.android.theme.LocalAppDark
import com.ardia.android.theme.ProfileTheme
import com.ardia.android.theme.ThemeColor
import com.ardia.android.theme.ThemeEdits
import com.ardia.android.theme.ThemeLook
import com.ardia.android.theme.ThemeMode
import com.ardia.android.theme.ThemeTexture
import com.ardia.android.theme.swatchHex
import com.ardia.design.LocalProfileLook
import com.ardia.design.ProfileLook
import com.ardia.mobile.SettingKey
import com.ardia.mobile.SettingValue
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.roundToInt
import kotlin.math.sin

private val schemeChoices = listOf("system" to "System", "light" to "Light", "dark" to "Dark")

private const val PAD_REACH_DP = 28f

private val rainbow: List<Color> = (0..12).map { step ->
    val angle = step / 12.0 * 2 * Math.PI
    ThemeLook.padColor(0.5 + 0.5 * cos(angle), 0.5 + 0.5 * sin(angle)).compose()
}

internal fun ThemeColor.compose(): Color = Color(argb.toInt())

private fun ProfileTheme.brush(): Brush {
    val colors = look.stops.map { it.color.compose() }
    return Brush.linearGradient(if (colors.size > 1) colors else colors + colors)
}

@Composable
internal fun rememberAppearance(browser: Browser): Appearance {
    val values by browser.store.settingValues.collectAsState()
    return remember(values) { Appearance.of(values) }
}

@Composable
private fun rememberEdits(browser: Browser, appearance: Appearance): ThemeEdits {
    val syncEnabled = syncedView(syncStateOf(rememberAndroidSync())) != null
    return remember(appearance, syncEnabled) {
        ThemeEdits(appearance, object : AppearanceWriter {
            override fun write(key: SettingKey, value: SettingValue) = browser.store.set(key, value)
        }, syncEnabled)
    }
}

@Composable
internal fun AppearancePane(browser: Browser, openTheme: () -> Unit) {
    val appearance = rememberAppearance(browser)
    val edits = rememberEdits(browser, appearance)
    val look = LocalProfileLook.current
    val syncEnabled = syncedView(syncStateOf(rememberAndroidSync())) != null
    val material = appearance.style == InterfaceChoice.Material
    val offersWallpaper = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
    val wallpaper = appearance.usesWallpaper && offersWallpaper
    SettingsGroup(header = "Interface style") {
        InterfaceStyles(appearance.style, look) { edits.chooseStyle(it) }
    }
    val footer = when {
        wallpaper -> "Uses your device wallpaper colors."
        material -> "Custom themes are available in Glass and Classic."
        else -> null
    }
    SettingsGroup(header = "Color", footer = footer) {
        if (material && offersWallpaper) {
            SettingsToggleRow("Dynamic Colors", wallpaper, divider = !wallpaper || syncEnabled) { on ->
                browser.store.setFlag(SettingKey.DYNAMIC_COLORS, on)
                if (!on && appearance.preset == null) browser.store.setText(SettingKey.COLOR, ProfileLook.Preset.Plum.key)
            }
        }
        if (!wallpaper) {
            Swatches(appearance, look, material, edits)
        }
        if (syncEnabled) {
            SettingsDivider()
            SettingsToggleRow("Match My Mac", appearance.matchingMac(true)) { edits.matchMac(it, look) }
        }
        if (!material) {
            SettingsDivider()
            SettingsNavRow("Edit Theme", onClick = openTheme)
            appearance.editedPreset?.let { preset ->
                SettingsDivider()
                SettingsButtonRow("Reset to ${preset.key.replaceFirstChar { it.uppercase() }}") { edits.reset(preset) }
            }
        }
    }
    if (appearance.style == InterfaceChoice.Glass) {
        SettingsGroup(header = "Glass") {
            ValueSlider("Clarity", appearance.clarity, clarityText(appearance.clarity)) { value, settle ->
                if (settle) browser.store.set(SettingKey.GLASS_CLARITY, SettingValue.Number((value * 100).roundToInt() / 100.0))
            }
        }
    }
    if (!material) {
        SettingsGroup(footer = "When off, the bar stays light or dark with the app.") {
            SettingsToggleRow("Match Bar to Page", appearance.barMatchesPage) { browser.store.setFlag(SettingKey.BAR_MATCHES_PAGE, it) }
        }
        SettingsGroup(footer = "Gives the bar the current Space's color. The start page stays clear, since its background already has the color.") {
            SettingsPickerRow("Bar Tint", BarTintChoice.entries.map { it to it.title }, appearance.barTint, divider = true) {
                browser.store.setText(SettingKey.BAR_TINT, it.key)
            }
            SettingsToggleRow("Tint New Tab Menu", appearance.tintsNewTabMenu) { browser.store.setFlag(SettingKey.TINT_NEW_TAB_MENU, it) }
        }
    }
    val scheme = if (appearance.scheme == "matchMac") "system" else appearance.scheme
    SettingsGroup(header = "Light or dark", footer = "System follows this device.") {
        schemeChoices.forEachIndexed { index, (id, title) ->
            SettingsCheckRow(title, scheme == id, divider = index < schemeChoices.lastIndex) { browser.store.setText(SettingKey.SCHEME_CHOICE, id) }
        }
    }
}

private fun clarityText(clarity: Double): String {
    val percent = (clarity * 100).roundToInt()
    return when {
        percent <= 0 -> "Frosted"
        percent >= 100 -> "Clear"
        percent == 50 -> "Standard"
        else -> "$percent%"
    }
}

@Composable
private fun InterfaceStyles(selected: InterfaceChoice, look: ProfileLook, onSelect: (InterfaceChoice) -> Unit) {
    val ink = LocalSettingsInk.current
    val dark = LocalAppDark.current
    Row(Modifier.fillMaxWidth().padding(12.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        InterfaceChoice.entries.forEach { choice ->
            val chosen = choice == selected
            Column(
                Modifier
                    .weight(1f)
                    .selectable(chosen, role = Role.RadioButton) { onSelect(choice) }
                    .semantics { contentDescription = choice.title },
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .aspectRatio(0.8f)
                        .border(2.dp, if (chosen) ink.accent else Color.Transparent, RoundedCornerShape(14.dp))
                        .padding(4.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(Brush.verticalGradient(look.backdropColors(dark, themed = true).ifEmpty { listOf(ink.cell, ink.cell) })),
                    contentAlignment = Alignment.BottomCenter,
                ) {
                    val pill = when (choice) {
                        InterfaceChoice.Glass -> Color.White.copy(alpha = if (dark) 0.18f else 0.55f)
                        InterfaceChoice.Classic -> if (dark) Color(0xFF2C2C2E) else Color(0xFFF5F5F5)
                        InterfaceChoice.Material -> if (dark) Color(0xFF2B2930) else Color(0xFFECE6F0)
                    }
                    Box(
                        Modifier
                            .padding(8.dp)
                            .fillMaxWidth()
                            .height(18.dp)
                            .clip(CircleShape)
                            .background(pill)
                            .then(if (choice == InterfaceChoice.Glass) Modifier.border(1.dp, Color.White.copy(alpha = 0.4f), CircleShape) else Modifier),
                    )
                }
                Text(choice.title, style = SettingsType.subheadline, color = if (chosen) ink.label else ink.secondary)
            }
        }
    }
}

@Composable
private fun Swatches(appearance: Appearance, look: ProfileLook, material: Boolean, edits: ThemeEdits) {
    val matching = appearance.color == null
    val presets = ProfileLook.Preset.entries
    val rows = if (material) listOf(presets) else listOf(presets.take(5), presets.drop(5) + listOf(null))
    Column(Modifier.fillMaxWidth().padding(horizontal = 11.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        rows.forEach { row ->
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                row.forEach { preset ->
                    Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                        if (preset == null) {
                            val custom = appearance.customTheme
                            ThemeSwatch(
                                brush = custom?.brush() ?: Brush.sweepGradient(rainbow),
                                ring = custom?.accent?.compose() ?: LocalSettingsInk.current.secondary,
                                name = "Custom",
                                selected = appearance.isCustom,
                            ) { edits.chooseCustom(look) }
                        } else {
                            val edited = if (material) null else appearance.presetThemes[preset.key]
                            val selected = if (matching) look.preset == preset && appearance.ownTheme == null else appearance.color == preset.key
                            ThemeSwatch(
                                brush = edited?.brush() ?: Brush.linearGradient(List(2) { Color(0xFF000000 or preset.swatchHex) }),
                                ring = edited?.accent?.compose() ?: Color(0xFF000000 or preset.swatchHex),
                                name = preset.key.replaceFirstChar { it.uppercase() } + if (edited != null) ", edited" else "",
                                selected = selected,
                            ) { edits.choose(preset) }
                        }
                    }
                }
                if (row.size < 5) repeat(5 - row.size) { Box(Modifier.weight(1f)) }
            }
        }
    }
}

@Composable
private fun ThemeSwatch(brush: Brush, ring: Color, name: String, selected: Boolean, onClick: () -> Unit) {
    val ink = LocalSettingsInk.current
    val outer = SettingsLayout.swatch + (SettingsLayout.swatchRing + SettingsLayout.swatchGap) * 2
    Box(
        Modifier
            .size(maxOf(outer, 44.dp))
            .clip(CircleShape)
            .selectable(selected, role = Role.RadioButton, onClick = onClick)
            .semantics { contentDescription = name },
        contentAlignment = Alignment.Center,
    ) {
        Box(
            Modifier.size(outer).then(if (selected) Modifier.border(SettingsLayout.swatchRing, ring, CircleShape) else Modifier),
            contentAlignment = Alignment.Center,
        ) {
            Box(Modifier.size(SettingsLayout.swatch).clip(CircleShape).background(brush).border(1.dp, ink.separator, CircleShape))
        }
    }
}

@Composable
private fun ValueSlider(title: String, value: Double, valueText: String, onChange: (Double, Boolean) -> Unit) {
    val ink = LocalSettingsInk.current
    var live by remember(value) { mutableStateOf<Float?>(null) }
    val shown = live ?: value.toFloat()
    Column(Modifier.fillMaxWidth().padding(horizontal = SettingsLayout.rowInset, vertical = 8.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text(title, modifier = Modifier.weight(1f), style = SettingsType.body, color = ink.label)
            Text(if (live == null) valueText else "${(shown * 100).roundToInt()}%", style = SettingsType.body, color = ink.secondary)
        }
        Slider(
            value = shown,
            onValueChange = {
                live = it
                onChange(it.toDouble(), false)
            },
            onValueChangeFinished = {
                live?.let { onChange(it.toDouble(), true) }
            },
            colors = SliderDefaults.colors(thumbColor = ink.accent, activeTrackColor = ink.accent),
            modifier = Modifier.semantics { contentDescription = title; stateDescription = valueText },
        )
    }
}

@Composable
internal fun ThemePane(browser: Browser) {
    val appearance = rememberAppearance(browser)
    val edits = rememberEdits(browser, appearance)
    val current = LocalProfileLook.current
    val dark = LocalAppDark.current
    val target = edits.target
    val locked = target == null
    val base = remember(appearance, target, current) {
        target?.let { appearance.starting(it, current) } ?: ProfileTheme.starting(Appearance.swatchOf(current))
    }
    val (edited, editsDark) = remember(base, dark, locked) { if (locked) Pair(base.shown(dark), null) else base.editing(dark) }
    var draft by remember(edited) { mutableStateOf<ThemeLook?>(null) }
    var selected by remember { mutableIntStateOf(0) }
    val look = draft ?: edited
    val index = selected.coerceIn(0, (look.stops.size - 1).coerceAtLeast(0))
    val commit: (ThemeLook) -> Unit = { next ->
        draft = null
        if (target != null) edits.save(base.replacing(next, editsDark), target)
    }
    SettingsGroup(header = "Preview", footer = if (locked) "Following your Mac’s theme." else null) {
        ThemePreview(look, dark, Modifier.fillMaxWidth().height(132.dp))
    }
    if (locked) {
        SettingsGroup {
            SettingsButtonRow("Stop matching to edit") { edits.matchMac(false, current) }
        }
        return
    }
    val footer = editsDark?.let { "Separate light and dark looks. Editing keeps the ${if (it) "dark" else "light"} one." }
    SettingsGroup(header = "Colors", footer = footer) {
        ColorPad(look, index, onSelect = { selected = it }, onChange = { draft = it }, onCommit = commit)
        val lightness = look.stops.getOrNull(index)?.let(ThemeLook::lightness) ?: ThemeLook.PAD_LIGHTNESS
        ValueSlider("Brightness", lightness, percent(lightness)) { value, settle ->
            val next = look.withStopLightness(index, value)
            if (settle) commit(next) else draft = next
        }
        SettingsDivider()
        SettingsNavRow(
            "${look.stops.size} of ${ThemeLook.MAX_STOPS} colors",
            chevron = false,
        )
        SettingsButtonRow("Add Color", enabled = look.stops.size < ThemeLook.MAX_STOPS, divider = true) {
            commit(look.withAddedStop())
            selected = look.stops.size
        }
        SettingsButtonRow("Remove Color", enabled = look.stops.size > 1, divider = true) {
            commit(look.withoutStop(index))
            selected = (index - 1).coerceAtLeast(0)
        }
        ValueSlider("Direction", look.shownAngle / 359.0, "${look.shownAngle.roundToInt()}°") { value, settle ->
            val next = look.withAngle(value * 359)
            if (settle) commit(next) else draft = next
        }
    }
    SettingsGroup(header = "Effects") {
        ValueSlider("Intensity", look.intensity, percent(look.intensity)) { value, settle ->
            val next = look.copy(intensity = value)
            if (settle) commit(next) else draft = next
        }
        ValueSlider("Pass-Through Blur", look.translucency, percent(look.translucency)) { value, settle ->
            val next = look.copy(translucency = value)
            if (settle) commit(next) else draft = next
        }
        ValueSlider("Noise", look.grain, percent(look.grain)) { value, settle ->
            val next = look.copy(grain = value)
            if (settle) commit(next) else draft = next
        }
        SettingsPickerRow("Texture", ThemeTexture.entries.map { it to it.title }, look.texture) { commit(look.withTexture(it)) }
    }
    SettingsGroup(header = "Appearance") {
        SettingsPickerRow("Mode", ThemeMode.entries.map { it to it.title }, base.mode) { mode ->
            if (target != null) edits.save(base.copy(mode = mode), target)
        }
    }
}

private fun percent(value: Double): String = "${(value * 100).roundToInt()}%"

@Composable
internal fun ThemePreview(look: ThemeLook, dark: Boolean, modifier: Modifier = Modifier) {
    val colors = look.stops.map { it.color.compose() }
    val first = colors.firstOrNull() ?: Color.Transparent
    val second = colors.getOrNull(1) ?: first
    val alpha = look.layerAlpha.toFloat()
    Canvas(modifier) {
        drawRect(if (dark) Color(0xFF292929) else Color(0xFFEBEBEB))
        val (start, end) = gradientEnds(look.shownAngle, size.width, size.height)
        drawRect(Brush.linearGradient(0f to first, 0.75f to second, start = start, end = end), alpha = alpha)
        colors.getOrNull(2)?.let { third ->
            val (from, to) = gradientEnds(look.shownAngle + 45, size.width, size.height)
            drawRect(Brush.linearGradient(listOf(third.copy(alpha = 0f), third), start = from, end = to), alpha = alpha * look.stops[2].color.alpha.toFloat())
        }
    }
}

private fun gradientEnds(degrees: Double, width: Float, height: Float): Pair<Offset, Offset> {
    val radians = Math.toRadians(degrees)
    val dx = (sin(radians) * width / 2).toFloat()
    val dy = (-cos(radians) * height / 2).toFloat()
    return Pair(Offset(width / 2 - dx, height / 2 - dy), Offset(width / 2 + dx, height / 2 + dy))
}

@Composable
private fun ColorPad(look: ThemeLook, selected: Int, onSelect: (Int) -> Unit, onChange: (ThemeLook) -> Unit, onCommit: (ThemeLook) -> Unit) {
    val ink = LocalSettingsInk.current
    BoxWithConstraints(Modifier.fillMaxWidth().padding(vertical = 12.dp), contentAlignment = Alignment.Center) {
        val side = minOf(maxWidth, 260.dp)
        val latest by rememberUpdatedState(look)
        val chosen by rememberUpdatedState(selected)
        Canvas(
            Modifier
                .size(side)
                .semantics { contentDescription = "Color Pad" }
                .pointerInput(Unit) {
                    awaitEachGesture {
                        val down = awaitFirstDown()
                        val px = size.width.toFloat()
                        val reach = PAD_REACH_DP * density
                        val nearest = latest.stops.withIndex()
                            .map { (i, stop) -> i to hypot(stop.x * px - down.position.x, stop.y * px - down.position.y) }
                            .filter { it.second <= reach }
                            .minByOrNull { it.second }?.first
                        val index = nearest ?: chosen
                        onSelect(index)
                        down.consume()
                        var last = if (nearest != null) latest else {
                            val (x, y) = ThemeLook.padPoint(down.position.x, down.position.y, px)
                            latest.withStopAt(index, x, y).also(onChange)
                        }
                        do {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            val (x, y) = ThemeLook.padPoint(change.position.x, change.position.y, px)
                            last = latest.withStopAt(index, x, y)
                            onChange(last)
                            change.consume()
                        } while (change.pressed)
                        onCommit(last)
                    }
                },
        ) {
            val radius = size.minDimension / 2
            drawCircle(Brush.sweepGradient(rainbow), radius)
            drawCircle(Brush.radialGradient(listOf(Color(0xFF999999), Color(0x00999999)), center, radius), radius)
            look.stops.forEachIndexed { i, stop ->
                val point = Offset((stop.x * size.width).toFloat(), (stop.y * size.height).toFloat())
                val dot = (if (i == selected) 16.dp else 12.dp).toPx()
                drawCircle(Color.Black.copy(alpha = 0.2f), dot + 2.dp.toPx(), point)
                drawCircle(Color.White, dot, point)
                drawCircle(stop.color.compose(), dot - (if (i == selected) 3.dp else 2.dp).toPx(), point)
            }
        }
        Box(Modifier.size(side).border(1.dp, ink.separator, CircleShape))
    }
}

@Composable
internal fun DeckBackdrop(look: ProfileLook, dark: Boolean, modifier: Modifier = Modifier) {
    val colors = look.deckBase(dark)
    Box(modifier.fillMaxSize().background(Brush.verticalGradient(colors.ifEmpty { listOf(Color.Transparent, Color.Transparent) })))
}

