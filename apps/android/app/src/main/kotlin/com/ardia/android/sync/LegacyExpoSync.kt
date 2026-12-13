package com.ardia.android.sync

import java.io.File
import org.json.JSONException
import org.json.JSONObject

sealed interface LegacyExpoSync {
    data object Absent : LegacyExpoSync

    data object Unreadable : LegacyExpoSync

    data class Present(val folders: Set<String>, val holdsSync: Boolean) : LegacyExpoSync

    val blocksPairing: Boolean get() = this == Unreadable || (this is Present && holdsSync)

    fun holdsFolder(treeUri: String): Boolean = when (this) {
        Absent -> false
        Unreadable -> true
        is Present -> treeUri in folders
    }

    companion object {
        const val UNREADABLE_PROBLEM =
            "Ardia can’t read the sync settings left by the previous version of the app, so sync can’t be set up on this phone yet. Browsing works as usual."
        const val HELD_PROBLEM =
            "Sync is paused to protect changes from the previous version of Ardia. You can keep browsing."

        private const val SYNC_DIRECTORY = "Sync"
        private const val PICKS_DIRECTORY = "PhoneSync"
        private const val PICKS_FILE = "folder-picks.json"
        private const val META_FILE = "sync.json"
        private const val KEYS_DIRECTORY = "Keys"
        private val SYNC_DATA = setOf("sync-state.nns", "sync-journal.nns", "sync-fresh.json")
        private const val LARGEST = 256 * 1024

        fun read(noBackup: File): LegacyExpoSync {
            val picks = readPicks(File(File(noBackup, PICKS_DIRECTORY), PICKS_FILE)) ?: return Unreadable
            val directory = File(noBackup, SYNC_DIRECTORY)
            if (!directory.exists()) return if (picks.isEmpty()) Absent else Present(picks, holdsSync = false)
            val names = directory.list() ?: return Unreadable
            val keys = File(directory, KEYS_DIRECTORY)
            val keysHeld = when {
                !keys.exists() -> false
                else -> (keys.list() ?: return Unreadable).isNotEmpty()
            }
            val dataHeld = keysHeld || names.any { it in SYNC_DATA }
            if (META_FILE !in names) return if (dataHeld) Unreadable else Present(picks, holdsSync = false)
            val meta = readMeta(File(directory, META_FILE)) ?: return Unreadable
            return Present(picks + listOfNotNull(meta.treeUri), holdsSync = dataHeld || meta.paired)
        }

        fun problem(legacy: LegacyExpoSync): String? = when {
            legacy == Unreadable -> UNREADABLE_PROBLEM
            legacy.blocksPairing -> HELD_PROBLEM
            else -> null
        }

        private class Meta(val treeUri: String?, val paired: Boolean)

        private fun readMeta(file: File): Meta? {
            val json = readJson(file) ?: return null
            if (json.has("enabled") && json.opt("enabled") !is Boolean) return null
            val deviceId = optionalString(json, "deviceId")
            val retiring = optionalString(json, "retiringDeviceId")
            val paired = json.optBoolean("enabled") || deviceId != null || retiring != null
            if (!json.has("folder") || json.isNull("folder")) return Meta(null, paired)
            val folder = json.optJSONObject("folder") ?: return null
            val treeUri = when (folder.optString("type")) {
                "tree" -> optionalString(folder, "treeUri") ?: return null
                "path", "drive" -> null
                else -> return null
            }
            return Meta(treeUri, paired)
        }

        private fun readPicks(file: File): Set<String>? {
            if (!file.exists()) return emptySet()
            val json = readJson(file) ?: return null
            val list = json.optJSONArray("picks") ?: return null
            val trees = LinkedHashSet<String>()
            for (index in 0 until list.length()) {
                val pick = list.optJSONObject(index) ?: return null
                trees += optionalString(pick, "tree") ?: return null
            }
            return trees
        }

        private fun readJson(file: File): JSONObject? {
            val bytes = DurableFile.read(file, LARGEST) ?: return null
            return try {
                JSONObject(String(bytes, Charsets.UTF_8))
            } catch (error: JSONException) {
                null
            }
        }

        private fun optionalString(json: JSONObject, key: String): String? =
            if (!json.has(key) || json.isNull(key)) null else json.optString(key).takeIf(String::isNotEmpty)
    }
}
