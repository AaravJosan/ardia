package com.ardia.android.ui

import android.app.role.RoleManager
import android.content.Intent
import android.os.Build
import android.provider.Settings as SystemSettings
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.ardia.android.ArdiaRustApp
import com.ardia.android.BuildConfig
import com.ardia.android.reading.ReadingSettings
import com.ardia.android.sync.AndroidSync
import com.ardia.android.sync.SyncSettingsPage
import com.ardia.android.sync.SyncSettingsRow
import com.ardia.android.browse.Browser
import com.ardia.android.theme.MaterialType
import com.ardia.android.theme.SeededSchemes
import com.ardia.android.theme.ThemeChoice
import com.ardia.android.theme.usesWallpaper
import com.ardia.design.ArdiaLogoMark
import com.ardia.design.ArdiaSymbols
import com.ardia.mobile.SettingKey
import com.ardia.mobile.SettingValue
import kotlinx.coroutines.launch

private enum class SettingsPage(val title: String) {
    Root("Settings"),
    General("General"),
    Tabs("Tabs"),
    Appearance("Appearance"),
    Search("Search"),
    SearchEngine("Search engine"),
    Summaries("Pinch to Summarize"),
    Sync("Sync"),
    ClearData("Clear browsing data"),
    About("About Ardia"),
}

private val archiveChoices = listOf(
    "oneHour" to "After 1 hour",
    "fourHours" to "After 4 hours",
    "twelveHours" to "After 12 hours",
    "day" to "After 1 day",
    "threeDays" to "After 3 days",
    "week" to "After 1 week",
    "never" to "Never",
)

private val colorNames = listOf("plum", "blue", "purple", "pink", "red", "orange", "yellow", "green", "neutral")

@Composable
fun SettingsScreen(browser: Browser) {
    val stack = remember { mutableStateListOf(SettingsPage.Root) }
    val page = stack.last()
    val sync = (LocalContext.current.applicationContext as? ArdiaRustApp)?.sync?.collectAsState()?.value
    val back: () -> Unit = {
        if (stack.size > 1) stack.removeAt(stack.lastIndex) else browser.closeSettings()
    }
    BackHandler { back() }
    val scheme = MaterialTheme.colorScheme
    Column(Modifier.fillMaxSize().background(scheme.surfaceContainer).windowInsetsPadding(WindowInsets.statusBars)) {
        Row(Modifier.fillMaxWidth().height(Bar.topAppBar).padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            if (page == SettingsPage.Root) {
                BarIconButton(ArdiaSymbols.xmark, "Close Settings", back, tint = scheme.onSurface)
            } else {
                BarIconButton(ArdiaSymbols.arrowRight, "Back", back, flipped = true, tint = scheme.onSurface)
            }
        }
        Text(page.title, modifier = Modifier.padding(start = 24.dp, end = 24.dp, bottom = 16.dp), style = MaterialType.headlineMedium, color = scheme.onSurface)
        Column(
            Modifier
                .fillMaxWidth()
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .windowInsetsPadding(WindowInsets.navigationBars)
                .padding(bottom = 24.dp),
        ) {
            when (page) {
                SettingsPage.Root -> RootPage(sync) { stack.add(it) }
                SettingsPage.General -> GeneralPage(browser) { stack.add(it) }
                SettingsPage.Tabs -> TabsPage(browser)
                SettingsPage.Appearance -> AppearancePage(browser)
                SettingsPage.Search -> SearchPage(browser) { stack.add(it) }
                SettingsPage.SearchEngine -> SearchEnginePage(browser)
                SettingsPage.Summaries -> ReadingSettings(browser.reading)
                SettingsPage.Sync -> sync?.let { SyncSettingsPage(it) }
                SettingsPage.ClearData -> ClearDataPage(browser) { back() }
                SettingsPage.About -> AboutPage(browser)
            }
        }
    }
}

@Composable
private fun Group(title: String? = null, content: @Composable () -> Unit) {
    if (title != null) {
        Text(title, modifier = Modifier.padding(start = 32.dp, top = 16.dp, bottom = 8.dp), style = MaterialType.titleSmall, color = MaterialTheme.colorScheme.primary)
    }
    Column(
        Modifier
            .padding(horizontal = 16.dp, vertical = 4.dp)
            .fillMaxWidth()
            .clip(RoundedCornerShape(20.dp))
            .background(MaterialTheme.colorScheme.surfaceContainerLowest),
    ) { content() }
}

@Composable
private fun SettingRow(
    title: String,
    detail: String? = null,
    vector: ImageVector? = null,
    enabled: Boolean = true,
    onClick: (() -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
) {
    val scheme = MaterialTheme.colorScheme
    val alpha = if (enabled) 1f else 0.38f
    Row(
        Modifier
            .fillMaxWidth()
            .then(if (onClick != null) Modifier.clickable(enabled = enabled, onClick = onClick) else Modifier)
            .heightIn(min = if (detail != null) 72.dp else 56.dp)
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        if (vector != null) {
            Box(Modifier.size(40.dp).clip(CircleShape).background(scheme.secondaryContainer), contentAlignment = Alignment.Center) {
                Symbol(vector, size = 22.dp, tint = scheme.onSecondaryContainer.copy(alpha = alpha))
            }
        }
        Column(Modifier.weight(1f)) {
            Text(title, style = MaterialType.bodyLarge, color = scheme.onSurface.copy(alpha = alpha))
            if (detail != null) Text(detail, style = MaterialType.bodyMedium, color = scheme.onSurfaceVariant.copy(alpha = alpha))
        }
        trailing?.invoke()
    }
}

@Composable
private fun ToggleRow(title: String, detail: String? = null, on: Boolean, enabled: Boolean = true, onChange: (Boolean) -> Unit) {
    SettingRow(title, detail, enabled = enabled, onClick = { onChange(!on) }) {
        Switch(checked = on, onCheckedChange = onChange, enabled = enabled)
    }
}

@Composable
private fun ChoiceRow(title: String, selected: Boolean, enabled: Boolean = true, leading: (@Composable () -> Unit)? = null, onClick: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .clickable(enabled = enabled, onClick = onClick)
            .heightIn(min = 56.dp)
            .padding(horizontal = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        leading?.invoke()
        Text(title, modifier = Modifier.weight(1f), style = MaterialType.bodyLarge, color = MaterialTheme.colorScheme.onSurface.copy(alpha = if (enabled) 1f else 0.38f))
        RadioButton(selected = selected, onClick = onClick, enabled = enabled)
    }
}

@Composable
private fun RootPage(sync: AndroidSync?, open: (SettingsPage) -> Unit) {
    if (sync != null) {
        Group {
            SyncSettingsRow(sync) { open(SettingsPage.Sync) }
        }
    }
    Group {
        SettingRow("General", vector = ArdiaSymbols.gear, onClick = { open(SettingsPage.General) })
        SettingRow("Tabs", vector = ArdiaSymbols.squareOnSquare, onClick = { open(SettingsPage.Tabs) })
    }
    Group {
        SettingRow("Appearance", vector = ArdiaSymbols.paintpaletteFill, onClick = { open(SettingsPage.Appearance) })
        SettingRow("Search", vector = ArdiaSymbols.magnifyingglass, onClick = { open(SettingsPage.Search) })
    }
    Group {
        SettingRow("Pinch to Summarize", vector = ArdiaSymbols.sparkles, onClick = { open(SettingsPage.Summaries) })
    }
}

@Composable
private fun GeneralPage(browser: Browser, open: (SettingsPage) -> Unit) {
    val context = LocalContext.current
    val values by browser.store.settingValues.collectAsState()
    val appLinks = (values[SettingKey.APP_LINKS] as? SettingValue.Text)?.v1 ?: "app"
    val clearsOnExit = (values[SettingKey.CLEAR_DATA_ON_EXIT] as? SettingValue.Bool)?.v1 ?: false
    val roles = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) { }
    Group {
        SettingRow("Default browser", "Make Ardia your default browser.", onClick = {
            val manager = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) context.getSystemService(RoleManager::class.java) else null
            if (manager != null && manager.isRoleAvailable(RoleManager.ROLE_BROWSER) && !manager.isRoleHeld(RoleManager.ROLE_BROWSER)) {
                roles.launch(manager.createRequestRoleIntent(RoleManager.ROLE_BROWSER))
            } else {
                runCatching { context.startActivity(Intent(SystemSettings.ACTION_MANAGE_DEFAULT_APPS_SETTINGS)) }
            }
        })
    }
    Group("Open app links in") {
        ChoiceRow("Ardia", appLinks == "ardia") { browser.store.setText(SettingKey.APP_LINKS, "ardia") }
        ChoiceRow("App", appLinks == "app") { browser.store.setText(SettingKey.APP_LINKS, "app") }
    }
    Group("Privacy") {
        SettingRow("Clear browsing data", "History, cookies and cached files.", onClick = { open(SettingsPage.ClearData) })
        ToggleRow("Clear data on exit", "Closes every tab and clears history, cookies and cached files when you leave Ardia.", clearsOnExit) {
            browser.store.setFlag(SettingKey.CLEAR_DATA_ON_EXIT, it)
        }
    }
    Group {
        SettingRow("About Ardia", onClick = { open(SettingsPage.About) })
    }
}

@Composable
private fun TabsPage(browser: Browser) {
    val values by browser.store.settingValues.collectAsState()
    val interval = (values[SettingKey.AUTO_ARCHIVE_INTERVAL] as? SettingValue.Text)?.v1 ?: "never"
    val collapses = (values[SettingKey.COLLAPSE_BOTTOM_BAR] as? SettingValue.Bool)?.v1 ?: true
    Group {
        ToggleRow("Collapse bottom bar", "Shrinks the bar to the page’s address while you scroll.", collapses) {
            browser.store.setFlag(SettingKey.COLLAPSE_BOTTOM_BAR, it)
        }
    }
    Group("Archive inactive tabs") {
        archiveChoices.forEach { (id, title) ->
            ChoiceRow(title, interval == id) {
                browser.store.setText(SettingKey.AUTO_ARCHIVE_INTERVAL, id)
                browser.runAutoArchive()
            }
        }
    }
}

@Composable
private fun AppearancePage(browser: Browser) {
    val values by browser.store.settingValues.collectAsState()
    val choice = ThemeChoice(
        color = (values[SettingKey.COLOR] as? SettingValue.Text)?.v1,
        wallpaperColors = (values[SettingKey.DYNAMIC_COLORS] as? SettingValue.Bool)?.v1,
        scheme = (values[SettingKey.SCHEME_CHOICE] as? SettingValue.Text)?.v1 ?: "matchMac",
    )
    val wallpaper = choice.usesWallpaper()
    Group("Theme") {
        ChoiceRow("System default", choice.scheme == "system" || choice.scheme == "matchMac") { browser.store.setText(SettingKey.SCHEME_CHOICE, "system") }
        ChoiceRow("Light", choice.scheme == "light") { browser.store.setText(SettingKey.SCHEME_CHOICE, "light") }
        ChoiceRow("Dark", choice.scheme == "dark") { browser.store.setText(SettingKey.SCHEME_CHOICE, "dark") }
    }
    Group("Color") {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            ToggleRow("Wallpaper colors", "Matches Ardia to your wallpaper.", wallpaper) { on ->
                browser.store.setFlag(SettingKey.DYNAMIC_COLORS, on)
                if (!on && (choice.color == null || choice.color !in colorNames)) browser.store.setText(SettingKey.COLOR, "plum")
            }
        }
        colorNames.forEach { name ->
            val seed = SeededSchemes.all[name]?.seed ?: 0xFF888888
            ChoiceRow(
                name.replaceFirstChar { it.uppercase() },
                selected = !wallpaper && choice.color == name,
                leading = { Box(Modifier.size(24.dp).clip(CircleShape).background(Color(seed)).border(1.dp, MaterialTheme.colorScheme.outlineVariant, CircleShape)) },
            ) {
                browser.store.setText(SettingKey.COLOR, name)
                browser.store.setFlag(SettingKey.DYNAMIC_COLORS, false)
            }
        }
    }
}

@Composable
private fun SearchPage(browser: Browser, open: (SettingsPage) -> Unit) {
    val values by browser.store.settingValues.collectAsState()
    val suggestions = (values[SettingKey.SEARCH_SUGGESTIONS] as? SettingValue.Bool)?.v1 ?: true
    val engine = remember(values[SettingKey.SEARCH_ENGINE]) { browser.store.omnibox.currentEngine().name }
    Group {
        SettingRow("Search engine", engine, onClick = { open(SettingsPage.SearchEngine) })
        ToggleRow("Search suggestions", "Suggestions from your search engine as you type.", suggestions) {
            browser.store.setFlag(SettingKey.SEARCH_SUGGESTIONS, it)
        }
    }
}

@Composable
private fun SearchEnginePage(browser: Browser) {
    val values by browser.store.settingValues.collectAsState()
    val current = (values[SettingKey.SEARCH_ENGINE] as? SettingValue.Text)?.v1 ?: "google"
    val engines = remember { browser.store.omnibox.engines().filter { !it.custom } }
    Group {
        engines.forEach { engine ->
            ChoiceRow(engine.name, engine.id == current, leading = { Favicon(null, "https://${engine.host}/", 24.dp) }) {
                browser.store.setText(SettingKey.SEARCH_ENGINE, engine.id)
                browser.store.configureSearch()
            }
        }
    }
}

@Composable
private fun ClearDataPage(browser: Browser, done: () -> Unit) {
    val scope = rememberCoroutineScope()
    var range by remember { mutableStateOf("hour") }
    var history by remember { mutableStateOf(true) }
    var cookies by remember { mutableStateOf(true) }
    var cache by remember { mutableStateOf(true) }
    var clearing by remember { mutableStateOf(false) }
    Group("Time range") {
        ChoiceRow("Last hour", range == "hour") { range = "hour" }
        ChoiceRow("Last 24 hours", range == "day") { range = "day" }
        ChoiceRow("Last 7 days", range == "week") { range = "week" }
        ChoiceRow("All time", range == "all") { range = "all" }
    }
    Group("Clear") {
        CheckRow("History", history) { history = it }
        CheckRow("Cookies and site data", cookies, "Signs you out of most sites. Always clears for all time.") { cookies = it }
        CheckRow("Cached images and files", cache, "Always clears for all time.") { cache = it }
    }
    Box(Modifier.fillMaxWidth().padding(24.dp), contentAlignment = Alignment.CenterEnd) {
        Button(enabled = !clearing && (history || cookies || cache), onClick = {
            clearing = true
            val now = System.currentTimeMillis()
            val from = when (range) {
                "hour" -> now - 3_600_000L
                "day" -> now - 86_400_000L
                "week" -> now - 7 * 86_400_000L
                else -> null
            }
            scope.launch {
                browser.clearBrowsingData(from, history, cookies, cache)
                clearing = false
                browser.notice("Browsing data cleared")
                done()
            }
        }) { Text("Clear data") }
    }
}

@Composable
private fun CheckRow(title: String, on: Boolean, detail: String? = null, onChange: (Boolean) -> Unit) {
    SettingRow(title, detail, onClick = { onChange(!on) }) {
        Checkbox(checked = on, onCheckedChange = onChange)
    }
}

@Composable
private fun AboutPage(browser: Browser) {
    val scheme = MaterialTheme.colorScheme
    Column(Modifier.fillMaxWidth().padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        ArdiaLogoMark(Modifier.size(88.dp))
        Text("Ardia", style = MaterialType.titleLarge, color = scheme.onSurface)
        Text("Version ${BuildConfig.VERSION_NAME} (${BuildConfig.VERSION_CODE})", style = MaterialType.bodyMedium, color = scheme.onSurfaceVariant)
        Text("Core ${browser.store.version} · ${browser.engine.name}", style = MaterialType.bodySmall, color = scheme.onSurfaceVariant)
    }
}
