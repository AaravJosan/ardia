package com.ardia.android.system

import android.content.Context
import com.ardia.android.core.CoreStore
import com.ardia.android.sync.AndroidSync
import com.ardia.android.sync.PendingSends
import com.ardia.android.sync.SyncHealth
import com.ardia.mobile.SettingKey
import com.ardia.mobile.SettingValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

object SystemEntryPoints {
    fun watch(context: Context, store: CoreStore, sync: AndroidSync, scope: CoroutineScope) {
        val app = context.applicationContext
        val exporter = SystemSnapshotExporter(app, SystemStore.shared(app))
        scope.launch {
            sync.loaded.first { it }
            combine(
                sync.state,
                store.snapshot.map { it.spaces.current }.distinctUntilChanged(),
                store.settingValues.map { (it[SettingKey.COLOR] as? SettingValue.Text)?.v1 }.distinctUntilChanged(),
            ) { state, space, color ->
                if (state.isEnabled && state.view == null) null else SystemSnapshots.of(state, space, color)
            }
                .filterNotNull()
                .distinctUntilChanged()
                .collectLatest(exporter::export)
        }
        scope.launch {
            sync.state
                .map { it.health is SyncHealth.Ok }
                .distinctUntilChanged()
                .filter { it }
                .collect { PendingSends.resume(app, sync) }
        }
    }
}
