package com.opencsv.idea.actions

import com.google.gson.JsonParser
import com.intellij.openapi.project.Project
import com.intellij.openapi.ui.DialogWrapper
import com.intellij.openapi.ui.ComboBox
import com.intellij.ui.components.JBScrollPane
import com.opencsv.idea.OpenCsvCli
import java.awt.BorderLayout
import java.awt.FlowLayout
import javax.swing.JButton
import javax.swing.JLabel
import javax.swing.JPanel
import javax.swing.JTable
import javax.swing.SwingConstants
import javax.swing.table.AbstractTableModel
import javax.swing.table.DefaultTableCellRenderer

private const val ROW_LIMIT = 1000

/** Parsed `open-csv sqlite tables --json` entry. */
private data class TableRef(val name: String, val rows: Long)

/** One grid row: `rowid` is null for WITHOUT ROWID tables (read-only). */
private data class GridRow(val rowid: Long?, val cells: MutableList<Any?>)

/** Editable grid model — column 0 is the rowid, data columns follow. Cell
 * edits are delegated to [editHandler] which persists via the CLI. */
private class GridModel(
    private val editHandler: (rowid: Long, col: String, value: Any?, revert: () -> Unit) -> Unit,
) : AbstractTableModel() {
    var columns: List<String> = emptyList()
        private set
    private val rows = mutableListOf<GridRow>()
    private var editable = true
        private set

    fun setData(cols: List<String>, data: List<GridRow>, canEdit: Boolean) {
        columns = cols
        rows.clear()
        rows.addAll(data)
        editable = canEdit
        fireTableStructureChanged()
    }

    fun rowCount() = rows.size
    fun rowidAt(viewRow: Int): Long? = rows.getOrNull(viewRow)?.rowid

    override fun getRowCount() = rows.size
    override fun getColumnCount() = columns.size + 1

    override fun getColumnName(column: Int): String =
        if (column == 0) "#" else columns[column - 1]

    override fun getValueAt(rowIndex: Int, columnIndex: Int): Any? =
        if (columnIndex == 0) rows[rowIndex].rowid else rows[rowIndex].cells[columnIndex - 1]

    override fun isCellEditable(rowIndex: Int, columnIndex: Int): Boolean =
        editable && columnIndex > 0 && rows[rowIndex].rowid != null

    override fun setValueAt(value: Any?, row: Int, col: Int) {
        val old = getValueAt(row, col)
        if (col == 0) return
        rows[row].cells[col - 1] = value
        fireTableCellUpdated(row, col)
        val rowid = rows[row].rowid ?: return
        val name = columns[col - 1]
        editHandler(rowid, name, value) {
            rows[row].cells[col - 1] = old
            fireTableCellUpdated(row, col)
        }
    }
}

/**
 * Browse and edit the tables of a SQLite database through the `open-csv`
 * CLI — the IntelliJ counterpart of the VS Code SQLite custom editor.
 */
class SqliteBrowserDialog(
    private val project: Project,
    private val dbPath: String,
) : DialogWrapper(project) {

    private val model = GridModel { rowid, col, value, revert ->
        val cliValue = when (value) {
            null -> "null"
            is Boolean -> value.toString()
            is Number -> value.toString()
            else -> value.toString()
        }
        val name = currentTable ?: return@GridModel
        runCli(
            project,
            OpenCsvCli.updateArgs(dbPath, name, rowid, col, cliValue),
            onOutput = {},
            onError = { revert() },
        )
    }
    private val table = JTable(model)
    private val tableCombo = ComboBox<String>()
    private var currentTable: String? = null

    init {
        title = "open-csv — ${dbPath.substringAfterLast('/').substringAfterLast('\\')}"
        setOKButtonText("Close")
        init()
        table.autoResizeMode = JTable.AUTO_RESIZE_OFF
        table.putClientProperty("terminateEditOnFocusLost", true)
        table.columnModel.getColumn(0).apply {
            preferredWidth = 60
            cellRenderer = DefaultTableCellRenderer().apply { horizontalAlignment = SwingConstants.RIGHT }
        }
        loadTables()
    }

    override fun createCenterPanel(): JPanel {
        val top = JPanel(FlowLayout(FlowLayout.LEFT))
        top.add(JLabel("Table:"))
        tableCombo.addActionListener {
            currentTable = tableCombo.selectedItem?.toString()
            currentTable?.let(::loadRows)
        }
        top.add(tableCombo)
        top.add(JButton("Refresh").apply {
            addActionListener {
                loadTables()
                currentTable?.let(::loadRows)
            }
        })
        top.add(JButton("Add Row").apply { addActionListener { addRow() } })
        top.add(JButton("Delete Row").apply { addActionListener { deleteRow() } })
        top.add(JButton("Generate DBML").apply { addActionListener { generateDbml() } })

        val panel = JPanel(BorderLayout())
        panel.add(top, BorderLayout.NORTH)
        panel.add(JBScrollPane(table), BorderLayout.CENTER)
        return panel
    }

    private fun loadTables() {
        runCli(project, OpenCsvCli.tablesJsonArgs(dbPath)) { output ->
            try {
                val arr = JsonParser.parseString(output).asJsonArray
                val refs = arr.map {
                    val obj = it.asJsonObject
                    TableRef(obj.get("name").asString, obj.get("rows").asLong)
                }
                tableCombo.removeAllItems()
                refs.forEach { tableCombo.addItem(it.name) }
                if (currentTable == null && refs.isNotEmpty()) {
                    currentTable = refs.first().name
                    tableCombo.selectedItem = currentTable
                }
                currentTable?.let(::loadRows)
            } catch (_: Exception) {
                notifyError(project, "open-csv: could not parse table list")
            }
        }
    }

    private fun loadRows(name: String) {
        runCli(project, OpenCsvCli.rowsArgs(dbPath, name, ROW_LIMIT + 1)) { output ->
            try {
                val arr = JsonParser.parseString(output).asJsonArray
                val first = arr.firstOrNull()?.asJsonObject
                val cols = first?.keySet()?.filter { it != "_tb_rowid" }?.toList() ?: emptyList()
                val data = arr.map { el ->
                    val obj = el.asJsonObject
                    GridRow(
                        rowid = obj.get("_tb_rowid")?.takeIf { !it.isJsonNull }?.asLong,
                        cells = cols.map { c ->
                            obj.get(c)?.takeIf { !it.isJsonNull }?.let { prim ->
                                when {
                                    prim.isJsonPrimitive && prim.asJsonPrimitive.isBoolean -> prim.asBoolean
                                    prim.isJsonPrimitive && prim.asJsonPrimitive.isNumber -> prim.asNumber
                                    else -> prim.asString
                                }
                            }
                        }.toMutableList(),
                    )
                }
                model.setData(cols, data, data.firstOrNull()?.rowid != null)
                if (arr.size() > ROW_LIMIT) {
                    notifyInfo(project, "open-csv: showing first $ROW_LIMIT rows")
                }
            } catch (_: Exception) {
                notifyError(project, "open-csv: could not parse rows for $name")
            }
        }
    }

    private fun addRow() {
        val name = currentTable ?: return
        runCli(project, OpenCsvCli.insertArgs(dbPath, name)) { output ->
            val m = Regex("""rowid (\d+)""").find(output)
            notifyInfo(project, "open-csv: row inserted${m?.let { " (rowid ${it.groupValues[1]})" } ?: ""}")
            loadTables()
            loadRows(name)
        }
    }

    private fun deleteRow() {
        val name = currentTable ?: return
        val rowid = model.rowidAt(table.selectedRow) ?: run {
            notifyInfo(project, "open-csv: select a row first")
            return
        }
        runCli(project, OpenCsvCli.deleteArgs(dbPath, name, rowid)) {
            loadTables()
            loadRows(name)
        }
    }

    private fun generateDbml() {
        val out = dbPath.substringBeforeLast('.') + ".dbml"
        runCli(project, OpenCsvCli.dbmlArgs(dbPath, out)) {
            notifyInfo(project, "open-csv: wrote $out")
        }
    }
}
