package com.fograin.launcher.app

import com.fograin.launcher.platform.CoreTutorialGuide
import com.fograin.launcher.platform.currentSystemLanguageTag
import com.fograin.launcher.platform.decode
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/**
 * Loads the beginner guide from the Rust core and owns its sheet visibility.
 *
 * The step copy, localized titles and the completion marker all live in Rust;
 * this controller only passes the resolved UI language and presents the
 * returned guide.
 */
class TutorialActions(private val model: AppModel) {
    /** Opens the guide on demand from the Home menu or another entry point. */
    fun open() {
        model.scope.launch {
            try {
                val guide = fetch()
                show(guide)
            } catch (error: CancellationException) {
                throw error
            } catch (error: Throwable) {
                model.showError("无法打开新手教程", error)
            }
        }
    }

    /**
     * Shows the guide once for a new data root. The completion marker is
     * written when the sheet closes, so a user who dismisses it is not asked
     * again unless they reopen it from the menu.
     */
    suspend fun openOnFirstRun() {
        if (!model.isCoreAvailable) return
        val guide = try {
            fetch()
        } catch (error: CancellationException) {
            throw error
        } catch (_: Throwable) {
            return
        }
        if (!guide.completed && guide.steps.isNotEmpty()) {
            show(guide)
        }
    }

    /** Closes the sheet and persists that the guide has been seen. */
    fun close() {
        val guide = model.state.value.tutorial.guide
        model.setState { current ->
            current.copy(tutorial = current.tutorial.copy(open = false))
        }
        if (guide == null || guide.completed) return
        model.scope.launch {
            runCatching { model.core.rpc("tutorial.complete") }
        }
    }

    private fun show(guide: CoreTutorialGuide) {
        model.setState { current ->
            current.copy(tutorial = TutorialUiState(open = true, guide = guide))
        }
    }

    private suspend fun fetch(): CoreTutorialGuide {
        val language = model.state.value.language.resolve(currentSystemLanguageTag())
        val payload = model.core.rpc(
            "tutorial.get",
            buildJsonObject { put("language", language.wireValue) },
        )
        return payload.decode<CoreTutorialGuide>()
    }
}
