package com.ardia.android.theme

import androidx.compose.runtime.Immutable
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.cbrt
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin

enum class ThemeTexture(val key: String, val title: String, val strength: Double) {
    Grain("grain", "Grain", 0.8),
    Sand("sand", "Sand", 0.15),
    Denim("denim", "Denim", 0.6),
    Tweed("tweed", "Tweed", 0.4),
    ;

    companion object {
        fun of(key: String?): ThemeTexture = entries.firstOrNull { it.key == key } ?: Grain
    }
}

enum class ThemeMode(val key: String, val title: String) {
    Light("light", "Light"),
    Dark("dark", "Dark"),
    Auto("auto", "Match System"),
    ;

    companion object {
        fun of(key: String?): ThemeMode = entries.firstOrNull { it.key == key } ?: Auto
    }
}

@Immutable
data class ThemeColor(val red: Double, val green: Double, val blue: Double, val alpha: Double = 1.0) {
    val argb: Long get() = 0xFF000000L or (byte(red) shl 16) or (byte(green) shl 8) or byte(blue)

    val hex: String get() = "#%06X".format(argb and 0xFFFFFF)

    companion object {
        private fun byte(value: Double): Long = (value.unit() * 255).roundToInt().toLong()
    }
}

@Immutable
data class ThemeStop(val color: ThemeColor, val x: Double, val y: Double)

@Immutable
data class ThemeLook(
    val stops: List<ThemeStop>,
    val intensity: Double,
    val grain: Double,
    val texture: ThemeTexture,
    val translucency: Double,
    val angle: Double? = null,
) {
    val shownAngle: Double get() = angle ?: DEFAULT_ANGLE

    val palette: List<String> get() = stops.map { it.color.hex }

    val accent: ThemeColor get() = area(0.5, 0.5, 1.0, 1.0)

    val layerAlpha: Double get() = 1 - translucency.unit() * (1 - (0.2 + 0.55 * intensity.unit()))

    fun area(x: Double, y: Double, width: Double, height: Double): ThemeColor {
        val first = stops.firstOrNull()?.color ?: return ThemeColor(0.0, 0.0, 0.0)
        val second = stops.getOrNull(1)?.color ?: first
        val t = (along(shownAngle, x, y, width, height) { w, h, dx, dy -> baseHalf(w, h, dx, dy) } / 0.75).unit()
        val base = Oklab.mix(first, second, t)
        val third = stops.getOrNull(2)?.color ?: return base.clamped()
        val a = along(shownAngle + 45, x, y, width, height) { w, h, dx, dy -> overlayHalf(w, h, dx, dy) }.unit() * third.alpha
        return ThemeColor(
            base.red + (third.red - base.red) * a,
            base.green + (third.green - base.green) * a,
            base.blue + (third.blue - base.blue) * a,
        ).clamped()
    }

    fun withStopAt(index: Int, x: Double, y: Double): ThemeLook {
        val stop = stops.getOrNull(index) ?: return this
        val color = padColor(x, y, lightness(stop)).copy(alpha = stop.color.alpha)
        return copy(stops = stops.mapIndexed { i, s -> if (i == index) ThemeStop(color, x, y) else s })
    }

    fun withStopLightness(index: Int, lightness: Double): ThemeLook {
        val stop = stops.getOrNull(index) ?: return this
        val color = padColor(stop.x, stop.y, lightness).copy(alpha = stop.color.alpha)
        return copy(stops = stops.mapIndexed { i, s -> if (i == index) s.copy(color = color) else s })
    }

    fun withAngle(degrees: Double): ThemeLook {
        val rounded = if (degrees.isFinite()) Math.round(degrees).toDouble() else DEFAULT_ANGLE
        return copy(angle = ((rounded % 360) + 360) % 360)
    }

    fun withAddedStop(): ThemeLook {
        if (stops.size >= MAX_STOPS) return this
        val last = stops.lastOrNull()
        val lx = last?.x ?: 0.8
        val ly = last?.y ?: 0.5
        val angle = atan2(ly - 0.5, lx - 0.5) + 2 * PI / 5
        val radius = max(0.3, hypot(lx - 0.5, ly - 0.5))
        val x = 0.5 + radius * cos(angle)
        val y = 0.5 + radius * sin(angle)
        return copy(stops = stops + ThemeStop(padColor(x, y), x, y))
    }

    fun withoutStop(index: Int): ThemeLook {
        if (stops.size <= 1 || index !in stops.indices) return this
        return copy(stops = stops.filterIndexed { i, _ -> i != index })
    }

    fun withTexture(next: ThemeTexture): ThemeLook = copy(texture = next, grain = if (grain == 0.0) STARTING_NOISE else grain)

    internal fun toJson(): JSONObject = JSONObject().apply {
        put("stops", JSONArray(stops.map { stop ->
            JSONObject()
                .put("color", JSONObject().put("r", stop.color.red).put("g", stop.color.green).put("b", stop.color.blue).put("a", stop.color.alpha))
                .put("x", stop.x)
                .put("y", stop.y)
        }))
        put("intensity", intensity)
        put("grain", grain)
        put("texture", texture.key)
        put("translucency", translucency)
        angle?.let { put("angle", it) }
    }

    companion object {
        const val MAX_STOPS = 3
        const val DEFAULT_ANGLE = 135.0
        const val PAD_LIGHTNESS = 0.6
        const val STARTING_NOISE = 0.5

        fun lightness(stop: ThemeStop): Double = Hsl.of(stop.color.clamped()).third

        fun padColor(x: Double, y: Double, lightness: Double = PAD_LIGHTNESS): ThemeColor {
            val dx = x.unit() - 0.5
            val dy = y.unit() - 0.5
            var hue = atan2(dy, dx) / (2 * PI)
            if (hue < 0) hue += 1
            val saturation = min(1.0, hypot(dx, dy) / 0.5)
            return Hsl.rgb(hue, saturation, lightness.unit())
        }

        fun padPosition(color: ThemeColor): Pair<Double, Double> {
            val (hue, saturation) = Hsl.of(color.clamped())
            val angle = hue * 2 * PI
            return Pair(0.5 + 0.5 * saturation * cos(angle), 0.5 + 0.5 * saturation * sin(angle))
        }

        fun padPoint(x: Float, y: Float, side: Float): Pair<Double, Double> {
            if (side <= 0f) return Pair(0.5, 0.5)
            val px = (x / side).toDouble().unit()
            val py = (y / side).toDouble().unit()
            val dx = px - 0.5
            val dy = py - 0.5
            val radius = hypot(dx, dy)
            return if (radius <= 0.5) Pair(px, py) else Pair(0.5 + dx / radius * 0.5, 0.5 + dy / radius * 0.5)
        }

        internal fun fromJson(value: Any?): ThemeLook? {
            val obj = value as? JSONObject ?: return null
            val raw = obj.optJSONArray("stops") ?: return null
            val kept = mutableListOf<ThemeStop>()
            for (i in 0 until min(raw.length(), 16)) {
                if (kept.size >= MAX_STOPS) break
                val stop = raw.opt(i) as? JSONObject ?: continue
                val color = colorOf(stop.opt("color")) ?: continue
                kept += ThemeStop(color, number(stop.opt("x"), 0.5).unit(), number(stop.opt("y"), 0.5).unit())
            }
            if (kept.isEmpty()) return null
            return ThemeLook(
                stops = kept,
                intensity = number(obj.opt("intensity"), 0.6).unit(),
                grain = number(obj.opt("grain"), 0.0).unit(),
                texture = ThemeTexture.of(obj.opt("texture") as? String),
                translucency = number(obj.opt("translucency"), 1.0).unit(),
                angle = finite(obj.opt("angle"))?.let { ((it % 360) + 360) % 360 },
            )
        }

        private fun finite(value: Any?): Double? = (value as? Number)?.toDouble()?.takeIf { it.isFinite() }

        private fun number(value: Any?, fallback: Double): Double = finite(value) ?: fallback

        private fun colorOf(value: Any?): ThemeColor? {
            val obj = value as? JSONObject ?: return null
            val red = finite(obj.opt("r")) ?: return null
            val green = finite(obj.opt("g")) ?: return null
            val blue = finite(obj.opt("b")) ?: return null
            if (listOf(red, green, blue).any { abs(it) >= 4 }) return null
            return ThemeColor(red, green, blue, number(obj.opt("a"), 1.0).unit())
        }

        private fun direction(degrees: Double): Pair<Double, Double> {
            val radians = degrees * PI / 180
            return Pair(sin(radians), -cos(radians))
        }

        private fun baseHalf(width: Double, height: Double, dx: Double, dy: Double): Double =
            hypot(width * dx, height * dy) * hypot(width, height) / (2 * max(width, height))

        private fun overlayHalf(width: Double, height: Double, dx: Double, dy: Double): Double =
            (width * abs(dx) + height * abs(dy)) / 2

        private fun along(degrees: Double, x: Double, y: Double, width: Double, height: Double, half: (Double, Double, Double, Double) -> Double): Double {
            val (dx, dy) = direction(degrees)
            val span = 2 * half(width, height, dx, dy)
            if (span <= 0) return 0.5
            return ((x - width / 2) * dx + (y - height / 2) * dy) / span + 0.5
        }
    }
}

@Immutable
data class ProfileTheme(val look: ThemeLook, val mode: ThemeMode = ThemeMode.Auto, val dark: ThemeLook? = null) {
    val accent: ThemeColor get() = look.accent

    fun isDark(appDark: Boolean): Boolean = when (mode) {
        ThemeMode.Auto -> appDark
        ThemeMode.Light -> false
        ThemeMode.Dark -> true
    }

    fun resolved(wantsDark: Boolean): ThemeLook = if (wantsDark) dark ?: look else look

    fun shown(appDark: Boolean): ThemeLook = resolved(isDark(appDark))

    fun editing(appDark: Boolean): Pair<ThemeLook, Boolean?> {
        if (dark == null) return Pair(look, null)
        val editsDark = isDark(appDark)
        return Pair(resolved(editsDark), editsDark)
    }

    fun replacing(edited: ThemeLook, editsDark: Boolean?): ProfileTheme = if (editsDark == true) copy(dark = edited) else copy(look = edited)

    fun toJson(): String = jsonObject().toString()

    internal fun jsonObject(): JSONObject = look.toJson().apply {
        put("mode", mode.key)
        dark?.let { put("dark", it.toJson()) }
    }

    companion object {
        const val LONGEST_STORED = 16 * 1024
        const val LONGEST_PRESETS = 64 * 1024

        fun starting(swatch: ThemeColor): ProfileTheme {
            val (bx, by) = ThemeLook.padPosition(swatch)
            val angle = atan2(by - 0.5, bx - 0.5)
            val radius = max(0.3, hypot(bx - 0.5, by - 0.5))
            fun stop(offset: Double): ThemeStop {
                val x = 0.5 + radius * cos(angle + offset)
                val y = 0.5 + radius * sin(angle + offset)
                return ThemeStop(ThemeLook.padColor(x, y), x, y)
            }
            return ProfileTheme(ThemeLook(listOf(stop(-0.45), stop(0.45)), intensity = 0.6, grain = 0.0, texture = ThemeTexture.Grain, translucency = 1.0))
        }

        fun parse(json: String?): ProfileTheme? {
            if (json == null || json.length > LONGEST_STORED) return null
            return runCatching { of(JSONObject(json)) }.getOrNull()
        }

        internal fun of(value: Any?): ProfileTheme? {
            val obj = value as? JSONObject ?: return null
            val look = ThemeLook.fromJson(obj) ?: return null
            return ProfileTheme(look, ThemeMode.of(obj.opt("mode") as? String), ThemeLook.fromJson(obj.opt("dark")))
        }

        fun presets(json: String?, keys: Collection<String>): Map<String, ProfileTheme> {
            if (json == null || json.length > LONGEST_PRESETS) return emptyMap()
            val obj = runCatching { JSONObject(json) }.getOrNull() ?: return emptyMap()
            return keys.mapNotNull { key -> of(obj.opt(key))?.let { key to it } }.toMap()
        }

        fun presetsJson(presets: Map<String, ProfileTheme>): String {
            val obj = JSONObject()
            presets.toSortedMap().forEach { (key, theme) -> obj.put(key, theme.jsonObject()) }
            return obj.toString()
        }

        fun hexColor(swatch: Long): ThemeColor = ThemeColor(((swatch shr 16) and 0xFF) / 255.0, ((swatch shr 8) and 0xFF) / 255.0, (swatch and 0xFF) / 255.0)
    }
}

private fun Double.unit(): Double = if (isFinite()) coerceIn(0.0, 1.0) else 0.0

private fun ThemeColor.clamped(): ThemeColor = ThemeColor(red.unit(), green.unit(), blue.unit(), alpha)

internal object Hsl {
    fun of(c: ThemeColor): Triple<Double, Double, Double> {
        val max = maxOf(c.red, c.green, c.blue)
        val min = minOf(c.red, c.green, c.blue)
        val l = (max + min) / 2
        val d = max - min
        if (d == 0.0) return Triple(0.0, 0.0, l)
        val s = if (l > 0.5) d / (2 - max - min) else d / (max + min)
        val h = when (max) {
            c.red -> (c.green - c.blue) / d + if (c.green < c.blue) 6 else 0
            c.green -> (c.blue - c.red) / d + 2
            else -> (c.red - c.green) / d + 4
        }
        return Triple(h / 6, s, l)
    }

    fun rgb(h: Double, s: Double, l: Double): ThemeColor {
        if (s == 0.0) return ThemeColor(l, l, l)
        val q = if (l < 0.5) l * (1 + s) else l + s - l * s
        val p = 2 * l - q
        fun channel(offset: Double): Double {
            var t = offset
            if (t < 0) t += 1
            if (t > 1) t -= 1
            return when {
                t < 1.0 / 6 -> p + (q - p) * 6 * t
                t < 1.0 / 2 -> q
                t < 2.0 / 3 -> p + (q - p) * (2.0 / 3 - t) * 6
                else -> p
            }
        }
        return ThemeColor(channel(h + 1.0 / 3), channel(h), channel(h - 1.0 / 3))
    }
}

private object Oklab {
    private fun decode(v: Double): Double {
        val m = abs(v)
        val linear = if (m <= 0.04045) m / 12.92 else ((m + 0.055) / 1.055).pow(2.4)
        return if (v < 0) -linear else linear
    }

    private fun encode(v: Double): Double {
        val m = abs(v)
        val gamma = if (m <= 0.0031308) m * 12.92 else 1.055 * m.pow(1 / 2.4) - 0.055
        return if (v < 0) -gamma else gamma
    }

    private fun lab(c: ThemeColor): DoubleArray {
        val r = decode(c.red)
        val g = decode(c.green)
        val b = decode(c.blue)
        val l = cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
        val m = cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
        val s = cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
        return doubleArrayOf(
            0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
        )
    }

    private fun rgb(lab: DoubleArray): ThemeColor {
        val l = (lab[0] + 0.3963377774 * lab[1] + 0.2158037573 * lab[2]).pow(3)
        val m = (lab[0] - 0.1055613458 * lab[1] - 0.0638541728 * lab[2]).pow(3)
        val s = (lab[0] - 0.0894841775 * lab[1] - 1.291485548 * lab[2]).pow(3)
        return ThemeColor(
            encode(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
            encode(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
            encode(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
        )
    }

    fun mix(a: ThemeColor, b: ThemeColor, t: Double): ThemeColor {
        val from = lab(a)
        val to = lab(b)
        return rgb(DoubleArray(3) { from[it] + (to[it] - from[it]) * t })
    }
}
