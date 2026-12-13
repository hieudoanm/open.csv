package com.opencsv.idea.actions

import com.intellij.notification.NotificationGroupManager
import com.intellij.notification.NotificationType
import com.intellij.openapi.actionSystem.AnAction
import com.intellij.openapi.actionSystem.AnActionEvent
import com.intellij.openapi.actionSystem.CommonDataKeys
import com.intellij.openapi.application.ApplicationManager
import com.intellij.openapi.fileChooser.FileChooser
import com.intellij.openapi.fileChooser.FileChooserDescriptor
import com.intellij.openapi.project.Project
import com.intellij.openapi.ui.Messages
import com.intellij.openapi.vfs.VirtualFile
import com.opencsv.idea.OpenCsvCli
import com.opencsv.idea.OpenCsvSettings
import java.io.File

internal fun notify(
    project: Project,
    message: String,
    type: NotificationType = NotificationType.INFORMATION,
) {
    ApplicationManager.getApplication().invokeLater {
        NotificationGroupManager.getInstance().getNotificationGroup("open-csv")
            ?.createNotification(message, type)
            ?.notify(project)
    }
}

internal fun notifyError(project: Project, message: String) =
    notify(project, message, NotificationType.ERROR)

internal fun notifyInfo(project: Project, message: String) =
    notify(project, message, NotificationType.INFORMATION)

/** The file selected in the project tree / editor, if any. */
private fun selectedFile(e: AnActionEvent): VirtualFile? =
    e.getData(CommonDataKeys.VIRTUAL_FILE)

/** Runs a `open-csv` CLI command off the EDT and reports the outcome. The
 * result text is surfaced via [onOutput] (or a balloon notification). */
internal fun runCli(
    project: Project,
    args: List<String>,
    onOutput: ((String) -> Unit)? = null,
    onError: ((String) -> Unit)? = null,
) {
    val cmd = listOf(OpenCsvSettings.cliPath) + args
    ApplicationManager.getApplication().executeOnPooledThread {
        try {
            val pb = ProcessBuilder(cmd).redirectErrorStream(true)
            pb.directory(File(project.basePath ?: "."))
            val proc = pb.start()
            val output = proc.inputStream.bufferedReader().readText()
            val code = proc.waitFor()
            ApplicationManager.getApplication().invokeLater {
                if (code == 0) {
                    if (onOutput != null) onOutput(output)
                    else notifyInfo(project, "open-csv ${args.first()} succeeded")
                } else {
                    val message =
                        "open-csv ${args.joinToString(" ")} failed (exit $code):\n${output.take(500)}"
                    if (onError != null) onError(message) else notifyError(project, message)
                }
            }
        } catch (ex: Exception) {
            ApplicationManager.getApplication().invokeLater {
                val message =
                    "Failed to run open-csv: ${ex.message} — install it or set the CLI path in Settings → Tools → open-csv"
                if (onError != null) onError(message) else notifyError(project, message)
            }
        }
    }
}

private fun requireCsv(e: AnActionEvent, project: Project): String? {
    val file = selectedFile(e)
    if (file == null || !OpenCsvCli.isCsvFile(file.path)) {
        notifyError(project, "Select a .csv or .tsv file first")
        return null
    }
    return file.path
}

private fun requireSqlite(e: AnActionEvent, project: Project): String? {
    val file = selectedFile(e)
    if (file == null || !OpenCsvCli.isSqliteFile(file.path)) {
        notifyError(project, "Select a .db/.sqlite file first")
        return null
    }
    return file.path
}

/** `open-csv csv inspect <file>` — shape report in a balloon. */
class InspectCsvAction : AnAction(
    "Inspect CSV",
    "Show delimiter, rows, columns and header for the selected CSV/TSV",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireCsv(e, project) ?: return
        runCli(project, OpenCsvCli.inspectArgs(path)) { output ->
            notifyInfo(project, output.trim().take(900))
        }
    }
}

/** `open-csv csv stats <file>` — per-column statistics. */
class CsvStatsAction : AnAction(
    "CSV Column Stats",
    "Per-column fill/numeric/min/max stats for the selected CSV/TSV",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireCsv(e, project) ?: return
        runCli(project, OpenCsvCli.statsArgs(path)) { output ->
            notifyInfo(project, output.trim().take(900))
        }
    }
}

/** `open-csv csv to-sqlite <file> <db>` — import the selected CSV into a
 * database chosen via the file chooser. */
class CsvToSqliteAction : AnAction(
    "Import CSV into SQLite",
    "Import the selected CSV/TSV into a SQLite database",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireCsv(e, project) ?: return
        val descriptor = FileChooserDescriptor(false, false, true, false, false, false)
            .withTitle("Choose target SQLite database")
        val db = FileChooser.chooseFile(descriptor, project, null) ?: return
        runCli(project, OpenCsvCli.toSqliteArgs(path, db.path)) { output ->
            notifyInfo(project, output.trim().lineSequence().lastOrNull() ?: "import finished")
        }
    }
}

/** `open-csv sqlite tables <db>` on the selected database file. */
class SqliteTablesAction : AnAction(
    "List SQLite Tables",
    "List tables and row counts in the selected database",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireSqlite(e, project) ?: return
        runCli(project, OpenCsvCli.tablesArgs(path)) { output ->
            notifyInfo(project, output.trim().take(900))
        }
    }
}

/** `open-csv sqlite schema <db> [table]` on the selected database file. */
class SqliteSchemaAction : AnAction(
    "Show SQLite Schema",
    "Show CREATE TABLE statements for the selected database",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireSqlite(e, project) ?: return
        val table = Messages.showInputDialog(
            project,
            "Table name (empty for all tables):",
            "SQLite Schema",
            null,
        )?.trim()?.ifEmpty { null }
        runCli(project, OpenCsvCli.schemaArgs(path, table)) { output ->
            notifyInfo(project, output.trim().take(900))
        }
    }
}

/** `open-csv sqlite query <db> <sql>` — prompts for SQL, prints JSON rows. */
class SqliteQueryAction : AnAction(
    "Query SQLite Database",
    "Run a SQL query against the selected database",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireSqlite(e, project) ?: return
        val sql = Messages.showInputDialog(
            project,
            "SQL query:",
            "SQLite Query",
            null,
        )?.trim()
        if (sql.isNullOrEmpty()) return
        runCli(project, OpenCsvCli.queryArgs(path, sql)) { output ->
            notifyInfo(project, output.trim().take(900))
        }
    }
}

/** Open the editable SQLite table browser for the selected database. */
class BrowseSqliteTablesAction : AnAction(
    "Browse SQLite Tables",
    "Open an editable table browser for the selected database",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireSqlite(e, project) ?: return
        SqliteBrowserDialog(project, path).show()
    }
}

/** `open-csv sqlite dbml <db> -o <db>.dbml` on the selected database. */
class SqliteDbmlAction : AnAction(
    "Generate DBML",
    "Write a DBML (dbdiagram.io) schema file next to the selected database",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireSqlite(e, project) ?: return
        val out = path.substringBeforeLast('.') + ".dbml"
        runCli(project, OpenCsvCli.dbmlArgs(path, out)) { output ->
            notifyInfo(project, output.trim().lineSequence().lastOrNull() ?: "wrote $out")
        }
    }
}

/** `open-csv sqlite export <db> <source> <out>` — table or query → CSV. */
class SqliteExportAction : AnAction(
    "Export SQLite to CSV",
    "Export a table or query result from the selected database to CSV",
    null,
) {
    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = e.project != null
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val path = requireSqlite(e, project) ?: return
        val source = Messages.showInputDialog(
            project,
            "Table name or SELECT query:",
            "Export SQLite to CSV",
            null,
        )?.trim()
        if (source.isNullOrEmpty()) return
        val descriptor = FileChooserDescriptor(false, true, false, false, false, false)
            .withTitle("Choose CSV output")
        val out = FileChooser.chooseFile(descriptor, project, null) ?: return
        runCli(project, OpenCsvCli.exportArgs(path, source, out.path)) { output ->
            notifyInfo(project, output.trim().lineSequence().lastOrNull() ?: "export finished")
        }
    }
}
