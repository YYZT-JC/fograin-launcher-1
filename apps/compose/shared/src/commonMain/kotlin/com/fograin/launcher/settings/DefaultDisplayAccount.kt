package com.fograin.launcher.settings

/**
 * Which offline-name source the home header and game launches prefer.
 *
 * `COMMUNITY` uses the cached community ID and falls back to the launcher
 * offline account name when no community session is available, so it can
 * safely be the default.
 */
enum class DefaultDisplayAccount(val wireValue: String) {
    COMMUNITY("community"),
    LAUNCHER("launcher"),
    ;

    companion object {
        fun fromWire(value: String?): DefaultDisplayAccount =
            entries.firstOrNull { it.wireValue == value } ?: COMMUNITY
    }
}