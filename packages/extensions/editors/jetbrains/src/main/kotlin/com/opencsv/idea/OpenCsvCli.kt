package com.opencsv.idea

import java.io.File

/** Pure helpers shared by the plugin actions — kept IDE-free so they can be
 * unit-tested without the IntelliJ test framework. */
object OpenCsvCli {
    const val DEFAULT_CLI = "open-csv"

    /** `open-csv csv inspect <file>` */
    fun inspectArgs(file: String): List<String> = listOf("csv", "inspect", file)

    /** `open-csv csv stats <file>` */
    fun statsArgs(file: String): List<String> = listOf("csv", "stats", file)

    /** `open-csv csv to-sqlite <file> <db>` */
    fun toSqliteArgs(file: String, db: String): List<String> =
        listOf("csv", "to-sqlite", file, db)

    /** `open-csv csv delete-rows <file> --rows <rows> -o <out>` */
    fun deleteRowsArgs(file: String, rows: String, out: String): List<String> =
        listOf("csv", "delete-rows", file, "--rows", rows, "-o", out)

    /** `open-csv csv delete-columns <file> --columns <columns> -o <out>` */
    fun deleteColumnsArgs(file: String, columns: String, out: String): List<String> =
        listOf("csv", "delete-columns", file, "--columns", columns, "-o", out)

    /** `open-csv csv move-row <file> --from <from> --to <to> -o <out>` */
    fun moveRowArgs(file: String, from: String, to: String, out: String): List<String> =
        listOf("csv", "move-row", file, "--from", from, "--to", to, "-o", out)

    /** `open-csv csv move-column <file> --from <from> --to <to> -o <out>` */
    fun moveColumnArgs(file: String, from: String, to: String, out: String): List<String> =
        listOf("csv", "move-column", file, "--from", from, "--to", to, "-o", out)

    /** `open-csv csv split <file> --rows <rows> -o <output-dir>` */
    fun splitArgs(file: String, rows: String, outputDir: String): List<String> =
        listOf("csv", "split", file, "--rows", rows, "-o", outputDir)

    /** Default sibling directory used for CSV split chunks. */
    fun defaultSplitOutputDir(file: String): String {
        val source = File(file)
        val parent = source.parentFile ?: File(".")
        return File(parent, "${source.nameWithoutExtension}-parts").path
    }

    /** `open-csv csv from-xml <file> -o <out>` */
    fun xmlToCsvArgs(file: String, out: String): List<String> =
        listOf("csv", "from-xml", file, "-o", out)

    /** Default CSV output path beside an XML input. */
    fun defaultXmlCsvOutput(file: String): String =
        File(File(file).parentFile ?: File("."), "${File(file).nameWithoutExtension}.csv").path

    /** `open-csv sqlite tables <db>` */
    fun tablesArgs(db: String): List<String> = listOf("sqlite", "tables", db)

    /** `open-csv sqlite schema <db> [table]` */
    fun schemaArgs(db: String, table: String? = null): List<String> =
        if (table == null) listOf("sqlite", "schema", db)
        else listOf("sqlite", "schema", db, table)

    /** `open-csv sqlite query <db> <sql>` */
    fun queryArgs(db: String, sql: String): List<String> =
        listOf("sqlite", "query", db, sql)

    /** `open-csv sqlite export <db> <source> <out>` */
    fun exportArgs(db: String, source: String, out: String): List<String> =
        listOf("sqlite", "export", db, source, out)

    /** `open-csv sqlite tables <db> --json` */
    fun tablesJsonArgs(db: String): List<String> =
        listOf("sqlite", "tables", db, "--json")

    /** `open-csv sqlite rows <db> <table> --limit <n>` */
    fun rowsArgs(db: String, table: String, limit: Int = 1000): List<String> =
        listOf("sqlite", "rows", db, table, "--limit", limit.toString())

    /** `open-csv sqlite update <db> <table> --rowid <id> --set <col=value>` */
    fun updateArgs(db: String, table: String, rowid: Long, col: String, value: String): List<String> =
        listOf("sqlite", "update", db, table, "--rowid", rowid.toString(), "--set", "$col=$value")

    /** `open-csv sqlite insert <db> <table>` — DEFAULT VALUES row. */
    fun insertArgs(db: String, table: String): List<String> =
        listOf("sqlite", "insert", db, table)

    /** `open-csv sqlite delete <db> <table> --rowid <id>` */
    fun deleteArgs(db: String, table: String, rowid: Long): List<String> =
        listOf("sqlite", "delete", db, table, "--rowid", rowid.toString())

    /** `open-csv sqlite dbml <db> -o <out>` */
    fun dbmlArgs(db: String, out: String): List<String> =
        listOf("sqlite", "dbml", db, "-o", out)

    /** True for files the CSV commands accept. */
    fun isCsvFile(path: String): Boolean {
        val lower = path.lowercase()
        return lower.endsWith(".csv") || lower.endsWith(".tsv")
    }

    /** True for files the SQLite commands accept. */
    fun isSqliteFile(path: String): Boolean {
        val lower = path.lowercase()
        return lower.endsWith(".db") || lower.endsWith(".sqlite") ||
            lower.endsWith(".sqlite3") || lower.endsWith(".db3") ||
            lower.endsWith(".sdb")
    }
}
