package com.ardia.android.system

import com.ardia.android.core.CoreStore
import com.ardia.browser.SitePreferences
import com.ardia.mobile.SettingKey

object AppLinks {
    const val IN_ARDIA = "ardia"
    const val IN_APP = "app"

    fun choice(stored: String?, explicit: Boolean): String = if (explicit && stored == IN_APP) IN_APP else IN_ARDIA

    fun choice(store: CoreStore): String = choice(store.text(SettingKey.APP_LINKS), store.isExplicit(SettingKey.APP_LINKS))

    fun opensInApps(store: CoreStore): Boolean = choice(store) == IN_APP
}

class AppLinkPreferences(private val store: CoreStore) : SitePreferences by SitePreferences.Defaults {
    override fun opensLinksInApps(host: String?, isPrivate: Boolean): Boolean = AppLinks.opensInApps(store)
}
