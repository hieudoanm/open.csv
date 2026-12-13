package com.opencsv.idea

import com.intellij.openapi.options.Configurable
import com.intellij.openapi.options.ConfigurationException
import com.intellij.openapi.ui.TextFieldWithBrowseButton
import com.intellij.ui.components.JBLabel
import com.intellij.util.ui.FormBuilder
import java.awt.BorderLayout
import javax.swing.JComponent
import javax.swing.JPanel

class OpenCsvSettingsConfigurable : Configurable {
    private val cliPathField = TextFieldWithBrowseButton().apply {
        text = OpenCsvSettings.cliPath
    }
    private var panel: JPanel? = null

    override fun getDisplayName() = "open-csv"

    override fun createComponent(): JComponent {
        val form =
            FormBuilder.createFormBuilder()
                .addLabeledComponent(JBLabel("open-csv CLI path:"), cliPathField)
                .addComponentFillVertically(JPanel(), 0)
                .panel
        panel = JPanel(BorderLayout()).apply { add(form, BorderLayout.NORTH) }
        return panel!!
    }

    override fun isModified(): Boolean = cliPathField.text != OpenCsvSettings.cliPath

    @Throws(ConfigurationException::class)
    override fun apply() {
        OpenCsvSettings.cliPath =
            cliPathField.text.trim().ifEmpty { OpenCsvCli.DEFAULT_CLI }
    }

    override fun reset() {
        cliPathField.text = OpenCsvSettings.cliPath
    }

    override fun disposeUIResources() {
        panel = null
    }
}
