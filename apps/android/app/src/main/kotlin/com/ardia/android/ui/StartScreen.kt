package com.ardia.android.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.dp
import com.ardia.android.browse.Browser
import com.ardia.android.theme.LocalAppDark
import com.ardia.android.theme.MaterialType
import com.ardia.design.ArdiaLogoMark
import com.ardia.design.ArdiaSymbols
import com.ardia.design.LocalProfileLook
import com.ardia.design.profileBackdrop

@Composable
fun StartScreen(browser: Browser) {
    val scheme = MaterialTheme.colorScheme
    val incognito by browser.incognito.collectAsState()
    val snapshot by browser.snapshot.collectAsState()
    val search by browser.search.collectAsState()
    val hasTabs = if (incognito) snapshot.privates.isNotEmpty() else snapshot.open.any { !it.isPrivate }
    val shown by animateFloatAsState(if (search != null) 0f else 1f, tween(if (search != null) 100 else 150, easing = Emphasized), label = "start")
    val look = LocalProfileLook.current
    val dark = LocalAppDark.current
    Box(
        Modifier
            .fillMaxSize()
            .then(if (incognito) Modifier.background(scheme.surface) else Modifier.profileBackdrop(look, dark)),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .windowInsetsPadding(WindowInsets.statusBars)
                .height(Bar.topAppBar)
                .padding(horizontal = 4.dp)
                .graphicsLayer { alpha = shown },
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            if (hasTabs) {
                BarIconButton(ArdiaSymbols.squareOnSquare, "Tabs", browser::showDeck, tint = scheme.onSurface)
            } else {
                BarIconButton(ArdiaSymbols.archivebox, "Archive", browser::openArchive, tint = scheme.onSurface)
            }
            Spacer(Modifier.weight(1f))
            if (incognito) {
                BarIconButton(ArdiaSymbols.plus, "New Tab", browser::newRegularTab, tint = scheme.onSurface)
            } else {
                BarIconButton(ArdiaSymbols.eyes, "New Incognito Tab", browser::newIncognitoTab, tint = scheme.onSurface)
            }
            if (snapshot.canReopen && !incognito) BarIconButton(ArdiaSymbols.arrowUturnBackward, "Reopen Closed Tab", browser::reopenLastClosed, tint = scheme.onSurface)
            BarIconButton(ArdiaSymbols.gearshape, "Settings", browser::openSettings, tint = scheme.onSurface)
        }
        Column(
            modifier = Modifier.align(Alignment.Center).graphicsLayer { alpha = shown },
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            if (incognito) {
                Symbol(ArdiaSymbols.eyes, size = 72.dp, tint = scheme.onSurface)
                Text("You’re browsing Incognito", style = MaterialType.titleMedium, color = scheme.onSurface)
            } else {
                ArdiaLogoMark(Modifier.size(if (hasTabs) 92.dp else 120.dp))
            }
        }
        if (search == null) {
            Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))) {
                BarPlace {
                    StartBar(incognito = incognito, hasTabs = hasTabs, onSearch = browser::newTab)
                }
            }
        }
    }
}
