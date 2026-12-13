package com.ardia.android.sync

import android.content.Context
import com.ardia.android.system.SystemSnapshots
import com.ardia.android.telemetry.Counted
import com.ardia.android.telemetry.NativeTelemetry
import com.ardia.mobile.SyncView
import kotlinx.coroutines.delay
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withTimeoutOrNull
import org.json.JSONArray
import org.json.JSONObject

data class PendingSend(val key: String, val url: String, val title: String, val deviceId: String, val at: Long, val window: Long?, val spaceId: String? = null)

object SendWait {
    enum class Next { Send, Wait, GiveUp }

    fun destination(view: SyncView, deviceId: String, spaceId: String?, settled: Boolean): Pair<String, String>? {
        val requested = view.profiles.firstOrNull { it.syncId == spaceId }
        val fallback = if (settled) listOfNotNull(view.profiles.firstOrNull { it.isDefault }) + view.profiles else emptyList()
        return (listOfNotNull(requested) + fallback).firstNotNullOfOrNull { profile ->
            SystemSnapshots.receivers(view, profile.syncId).firstOrNull { it.id == deviceId }?.let { it.id to profile.syncId }
        }
    }

    fun next(isEnabled: Boolean, canSend: Boolean, settled: Boolean, deviceKnown: Boolean): Next = when {
        isEnabled && canSend && deviceKnown -> Next.Send
        isEnabled && settled -> Next.GiveUp
        isEnabled -> Next.Wait
        else -> Next.GiveUp
    }

    fun settled(state: SyncState): Boolean = state.health is SyncHealth.Ok && !state.cycling

    fun expired(item: PendingSend, now: Long): Boolean = now - item.at > PendingSends.MAXIMUM_AGE_MILLIS

    fun resumable(item: PendingSend, now: Long): Boolean = now - item.at >= PendingSends.WAIT_MILLIS
}

object PendingSends {
    const val WAIT_MILLIS = 20_000L
    const val MAXIMUM_AGE_MILLIS = 24L * 60 * 60 * 1000
    private const val POLL_MILLIS = 250L
    private const val PREFERENCES = "ardia-share-sends"
    private const val KEY = "pending"
    private val resuming = Mutex()

    private fun preferences(context: Context) = context.applicationContext.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)

    fun decode(text: String?): List<PendingSend> {
        val array = runCatching { JSONArray(text ?: "[]") }.getOrDefault(JSONArray())
        return (0 until array.length()).mapNotNull { index ->
            val item = array.optJSONObject(index) ?: return@mapNotNull null
            PendingSend(
                key = item.optString("key").takeIf { it.isNotEmpty() } ?: return@mapNotNull null,
                url = item.optString("url").takeIf { it.isNotEmpty() } ?: return@mapNotNull null,
                title = item.optString("title"),
                deviceId = item.optString("deviceId").takeIf { it.isNotEmpty() } ?: return@mapNotNull null,
                at = item.optLong("at"),
                window = if (item.has("window")) item.optLong("window") else null,
                spaceId = (item.opt("spaceId") as? String)?.takeIf { it.isNotBlank() },
            )
        }
    }

    fun encode(items: List<PendingSend>): String = JSONArray().apply {
        items.forEach { item ->
            put(JSONObject().apply {
                put("key", item.key)
                put("url", item.url)
                put("title", item.title)
                put("deviceId", item.deviceId)
                put("at", item.at)
                item.window?.let { put("window", it) }
                item.spaceId?.let { put("spaceId", it) }
            })
        }
    }.toString()

    fun pending(context: Context): List<PendingSend> = synchronized(this) { decode(preferences(context).getString(KEY, null)) }

    private fun save(context: Context, items: List<PendingSend>) {
        preferences(context).edit().putString(KEY, encode(items)).commit()
    }

    fun record(context: Context, item: PendingSend) = synchronized(this) {
        val current = pending(context)
        if (current.none { it.key == item.key }) save(context, current + item)
    }

    fun remove(context: Context, key: String) = synchronized(this) {
        save(context, pending(context).filter { it.key != key })
    }

    suspend fun send(context: Context, sync: AndroidSync, item: PendingSend): Boolean {
        sync.start()
        val destination = withTimeoutOrNull(WAIT_MILLIS) {
            while (true) {
                val state = sync.state.value
                val settled = SendWait.settled(state)
                val route = state.view?.let { SendWait.destination(it, item.deviceId, item.spaceId, settled) }
                when (SendWait.next(state.isEnabled, sync.canSend, settled, route != null)) {
                    SendWait.Next.Send -> return@withTimeoutOrNull route
                    SendWait.Next.GiveUp -> return@withTimeoutOrNull null
                    SendWait.Next.Wait -> delay(POLL_MILLIS)
                }
            }
            @Suppress("UNREACHABLE_CODE")
            null
        } ?: return false
        val (device, space) = destination
        val sent = sync.send(item.url, item.title, device, space, item.key)
        if (sent) {
            remove(context, item.key)
            NativeTelemetry.countIn(Counted.TabsSent, item.window)
        }
        return sent
    }

    suspend fun resume(context: Context, sync: AndroidSync, now: Long = System.currentTimeMillis()) = resuming.withLock {
        for (item in pending(context).filter { SendWait.resumable(it, now) }) {
            if (!send(context, sync, item) && SendWait.expired(item, now)) remove(context, item.key)
        }
    }
}
