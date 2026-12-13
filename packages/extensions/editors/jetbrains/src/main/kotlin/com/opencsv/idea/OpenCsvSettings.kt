package com.opencsv.idea

import com.intellij.openapi.application.ApplicationManager
import com.intellij.openapi.components.PersistentStateComponent
import com.intellij.openapi.components.State
import com.intellij.openapi.components.Storage

@State(name = "OpenCsvSettings", storages = [Storage("opencsv.xml")])
class OpenCsvSettings : PersistentStateComponent<OpenCsvSettings> {
    var cliPath: String = OpenCsvCli.DEFAULT_CLI

    override fun getState(): OpenCsvSettings = this
    override fun loadState(state: OpenCsvSettings) {
        cliPath = state.cliPath
    }

    companion object {
        val instance: OpenCsvSettings
            get() =
                ApplicationManager.getApplication()
                    .getService(OpenCsvSettings::class.java)

        var cliPath: String
            get() = instance.cliPath
            set(value) {
                instance.cliPath = value
            }
    }
}
