package com.ardia.android.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ardia.android.browse.Browser
import com.ardia.android.browse.Surface as BrowserSurface
import com.ardia.android.media.MiniPlayerCover
import com.ardia.android.media.MiniPlayerModel
import com.ardia.android.media.MiniPlayerView
import com.ardia.android.media.NowPlaying
import com.ardia.android.media.PlayingMedia
import com.ardia.android.media.SkipControl
import com.ardia.android.theme.MaterialType
import com.ardia.design.ArdiaSymbols
import com.ardia.mobile.Tab

object MiniPlayerWords {
    const val play = "Play"
    const val pause = "Pause"
    const val previous = "Previous"
    const val next = "Next"
    const val close = "Close Mini Player"
    const val openHint = "Goes to its tab"
    fun back(seconds: Int) = "Back $seconds seconds"
    fun forward(seconds: Int) = "Forward $seconds seconds"
    fun open(title: String) = "Now playing: $title"
}

object MiniPlayerLayout {
    val height = 56.dp
    val inset = 8.dp
    val art = 40.dp
    val artRadius = 10.dp
    val gap = 10.dp
    val maxWidth = 480.dp
    val besideWidth = 64.dp
    val besideGap = 8.dp
    val besideArt = 22.dp
    val besideArtRadius = 6.dp
    val besideButton = 30.dp
    val travel = 8.dp
    const val IN_MS = 180
    const val OUT_MS = 150
    const val TEXT_SCALE = 1.35f
}

@Composable
fun miniPlayerView(browser: Browser, incognito: Boolean, cover: MiniPlayerCover): MiniPlayerView {
    val state by browser.media.state.collectAsState()
    val preferences by browser.media.preferences.collectAsState()
    val snapshot by browser.snapshot.collectAsState()
    return MiniPlayerModel.view(state, snapshot, incognito, preferences, cover, System.currentTimeMillis())
}

@Composable
fun MiniPlayerHost(browser: Browser, view: MiniPlayerView, surface: BrowserSurface, incognito: Boolean, beside: Boolean, pillWidthPx: Int) {
    val kept = remember { arrayOfNulls<Pair<PlayingMedia, Tab?>>(1) }
    val media = view.media
    if (media != null) kept[0] = media to view.tab
    else if (kept[0]?.first?.isPrivate != incognito) kept[0] = null
    LaunchedEffect(view.shows, media?.pageId, media?.startedAt) {
        if (view.shows && media != null) browser.media.shown(media)
    }
    val showing = kept[0] ?: return
    val navigationInset = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
    val barTop = when (surface) {
        BrowserSurface.Start -> StartLayout.barCenterFromBottom(navigationInset) + StartLayout.control / 2
        else -> navigationInset + Bar.inset + Bar.height
    }
    val density = LocalDensity.current
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val pillWidth = with(density) { pillWidthPx.toDp() }
        val besideLeft = maxWidth / 2 + pillWidth / 2 + MiniPlayerLayout.besideGap
        val besideFits = beside && pillWidthPx > 0 && besideLeft + MiniPlayerLayout.besideWidth <= maxWidth - Bar.inset
        val plateWidth = minOf(maxWidth - Bar.edge * 2, MiniPlayerLayout.maxWidth)
        AnimatedVisibility(
            visible = view.shows && !besideFits,
            modifier = Modifier.align(Alignment.BottomCenter).padding(start = Bar.edge, end = Bar.edge, bottom = barTop + MiniPlayerLayout.gap),
            enter = fadeIn(tween(MiniPlayerLayout.IN_MS, easing = EmphasizedDecelerate)) + slideInVertically(tween(MiniPlayerLayout.IN_MS, easing = EmphasizedDecelerate)) { with(density) { MiniPlayerLayout.travel.roundToPx() } },
            exit = fadeOut(tween(MiniPlayerLayout.OUT_MS, easing = EmphasizedAccelerate)) + slideOutVertically(tween(MiniPlayerLayout.OUT_MS, easing = EmphasizedAccelerate)) { with(density) { MiniPlayerLayout.travel.roundToPx() } },
            label = "miniPlayer",
        ) {
            MiniPlayerCard(browser, showing.first, showing.second, view.skipSeconds, plateWidth)
        }
        AnimatedVisibility(
            visible = view.shows && besideFits,
            modifier = Modifier
                .align(Alignment.BottomStart)
                .offset { IntOffset(besideLeft.roundToPx(), -(navigationInset + Bar.inset).roundToPx()) },
            enter = fadeIn(tween(MiniPlayerLayout.IN_MS, easing = EmphasizedDecelerate)),
            exit = fadeOut(tween(MiniPlayerLayout.OUT_MS, easing = EmphasizedAccelerate)),
            label = "miniPlayerBeside",
        ) {
            MiniPlayerBeside(browser, showing.first, showing.second)
        }
    }
}

fun miniPlayerRoom(view: MiniPlayerView, besideFolded: Boolean): Dp = if (view.shows && !besideFolded) MiniPlayerLayout.height + MiniPlayerLayout.gap else 0.dp

private data class SkipLook(val label: String, val backwards: Boolean, val seconds: Int?)

private fun skipLook(control: SkipControl): SkipLook = when (control) {
    is SkipControl.Track -> SkipLook(if (control.next) MiniPlayerWords.next else MiniPlayerWords.previous, !control.next, null)
    is SkipControl.Seconds -> {
        val seconds = kotlin.math.abs(control.seconds)
        if (control.seconds < 0) SkipLook(MiniPlayerWords.back(seconds), true, seconds) else SkipLook(MiniPlayerWords.forward(seconds), false, seconds)
    }
}

@Composable
private fun MiniPlayerCard(browser: Browser, media: PlayingMedia, tab: Tab?, skipSeconds: Int, plateWidth: Dp) {
    val scheme = MaterialTheme.colorScheme
    val lines = NowPlaying.lines(media, tab?.title ?: "", shownHost(tab?.url))
    val controls = NowPlaying.skipControls(media, skipSeconds)
    val fontScale = LocalDensity.current.fontScale
    val fit = NowPlaying.controlsThatFit(plateWidth.value, fontScale, controls.back != null, controls.forward != null)
    val hidden = listOfNotNull(controls.back?.takeIf { !fit.back }, controls.forward?.takeIf { !fit.forward })
    val textScale = minOf(fontScale, MiniPlayerLayout.TEXT_SCALE) / fontScale.coerceAtLeast(0.01f)
    Surface(
        modifier = Modifier.widthIn(max = MiniPlayerLayout.maxWidth).fillMaxWidth().height(MiniPlayerLayout.height).testTag("miniPlayer"),
        shape = CircleShape,
        color = scheme.surfaceContainer,
        shadowElevation = 3.dp,
    ) {
        Row(Modifier.fillMaxHeight().padding(start = MiniPlayerLayout.inset, end = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Row(
                Modifier
                    .weight(1f)
                    .fillMaxHeight()
                    .clickable(onClickLabel = MiniPlayerWords.openHint, role = Role.Button) { openTab(browser, media) }
                    .semantics {
                        contentDescription = MiniPlayerWords.open(lines.title)
                        if (hidden.isNotEmpty()) customActions = hidden.map { control -> CustomAccessibilityAction(skipLook(control).label) { browser.media.skip(media, control); true } }
                    },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Artwork(media, tab, MiniPlayerLayout.art, RoundedCornerShape(topStart = 20.dp, bottomStart = 20.dp, topEnd = MiniPlayerLayout.artRadius, bottomEnd = MiniPlayerLayout.artRadius), 22.dp)
                Column(Modifier.weight(1f).padding(start = 10.dp, end = 4.dp)) {
                    Text(
                        lines.title,
                        style = MaterialType.titleSmall.copy(fontWeight = FontWeight.SemiBold, fontSize = MaterialType.titleSmall.fontSize * textScale, lineHeight = MaterialType.titleSmall.lineHeight * textScale),
                        color = scheme.onSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.testTag("miniPlayerTitle"),
                    )
                    if (lines.detail.isNotEmpty()) {
                        Text(
                            lines.detail,
                            style = MaterialType.bodySmall.copy(fontSize = MaterialType.bodySmall.fontSize * textScale, lineHeight = MaterialType.bodySmall.lineHeight * textScale),
                            color = scheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.testTag("miniPlayerDetail"),
                        )
                    }
                }
            }
            controls.back?.takeIf { fit.back }?.let { SkipButton(browser, media, it) }
            BarIconButton(
                if (media.playing) ArdiaSymbols.pauseFill else ArdiaSymbols.playFill,
                if (media.playing) MiniPlayerWords.pause else MiniPlayerWords.play,
                { browser.media.togglePlayback(media) },
                modifier = Modifier.testTag("miniPlayerPlayPause"),
                tint = scheme.onSurface,
            )
            controls.forward?.takeIf { fit.forward }?.let { SkipButton(browser, media, it) }
            BarIconButton(ArdiaSymbols.xmark, MiniPlayerWords.close, { browser.media.close(media) }, modifier = Modifier.testTag("miniPlayerClose"), size = 20.dp)
        }
    }
}

@Composable
private fun SkipButton(browser: Browser, media: PlayingMedia, control: SkipControl) {
    val look = skipLook(control)
    val tint = MaterialTheme.colorScheme.onSurface
    val tag = if (look.backwards) "miniPlayerBack" else "miniPlayerForward"
    val seconds = look.seconds
    if (seconds == null) {
        BarIconButton(if (look.backwards) ArdiaSymbols.backwardFill else ArdiaSymbols.forwardFill, look.label, { browser.media.skip(media, control) }, modifier = Modifier.testTag(tag), tint = tint)
        return
    }
    Box(
        Modifier
            .size(Bar.touchTarget)
            .clip(CircleShape)
            .clickable(role = Role.Button) { browser.media.skip(media, control) }
            .semantics { contentDescription = look.label }
            .testTag(tag),
        contentAlignment = Alignment.Center,
    ) {
        Symbol(ArdiaSymbols.arrowClockwise, size = 26.dp, tint = tint, flipped = look.backwards)
        Text(seconds.toString(), color = tint, fontSize = 8.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(top = 2.dp))
    }
}

@Composable
private fun MiniPlayerBeside(browser: Browser, media: PlayingMedia, tab: Tab?) {
    val scheme = MaterialTheme.colorScheme
    val lines = NowPlaying.lines(media, tab?.title ?: "", shownHost(tab?.url))
    Surface(
        modifier = Modifier.width(MiniPlayerLayout.besideWidth).height(Bar.pillHeight).testTag("miniPlayerBeside"),
        shape = CircleShape,
        color = scheme.surfaceContainer,
        shadowElevation = 3.dp,
    ) {
        Row(Modifier.fillMaxHeight().padding(start = (Bar.pillHeight - MiniPlayerLayout.besideArt) / 2, end = 2.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(
                Modifier
                    .fillMaxHeight()
                    .clickable(onClickLabel = MiniPlayerWords.openHint, role = Role.Button) { openTab(browser, media) }
                    .semantics { contentDescription = MiniPlayerWords.open(lines.title) }
                    .padding(end = 4.dp),
                contentAlignment = Alignment.Center,
            ) {
                Artwork(media, tab, MiniPlayerLayout.besideArt, RoundedCornerShape(topStart = 11.dp, bottomStart = 11.dp, topEnd = MiniPlayerLayout.besideArtRadius, bottomEnd = MiniPlayerLayout.besideArtRadius), 14.dp)
            }
            BarIconButton(
                if (media.playing) ArdiaSymbols.pauseFill else ArdiaSymbols.playFill,
                if (media.playing) MiniPlayerWords.pause else MiniPlayerWords.play,
                { browser.media.togglePlayback(media) },
                modifier = Modifier.testTag("miniPlayerBesidePlayPause"),
                tint = scheme.onSurface,
                size = 14.dp,
                width = MiniPlayerLayout.besideButton,
            )
        }
    }
}

@Composable
private fun Artwork(media: PlayingMedia, tab: Tab?, size: Dp, shape: RoundedCornerShape, iconSize: Dp) {
    val artworkUrl = media.artworkUrl?.takeIf { !media.isPrivate }
    var art by remember(artworkUrl) { mutableStateOf<ImageBitmap?>(artworkUrl?.let(FaviconCache::cached)) }
    LaunchedEffect(artworkUrl) {
        if (art == null && artworkUrl != null) art = FaviconCache.load(artworkUrl)
    }
    Box(
        Modifier.size(size).clip(shape).background(MaterialTheme.colorScheme.surfaceContainerHighest).testTag("miniPlayerArt"),
        contentAlignment = Alignment.Center,
    ) {
        val shown = art
        if (shown != null) {
            Image(shown, contentDescription = null, contentScale = ContentScale.Crop, modifier = Modifier.size(size).testTag("miniPlayerArtwork"))
        } else {
            Favicon(tab?.faviconUrl, tab?.url, iconSize)
        }
    }
}

private fun openTab(browser: Browser, media: PlayingMedia) {
    if (browser.tab(media.pageId) == null) return
    browser.media.opened(media)
    browser.showTab(media.pageId)
}
