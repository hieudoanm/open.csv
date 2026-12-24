package com.opencsv.idea

import java.io.File

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class OpenCsvCliTest {
    @Test
    fun `inspectArgs builds the csv inspect command line`() {
        assertEquals(
            listOf("csv", "inspect", "data.csv"),
            OpenCsvCli.inspectArgs("data.csv"),
        )
    }

    @Test
    fun `statsArgs builds the csv stats command line`() {
        assertEquals(
            listOf("csv", "stats", "data.tsv"),
            OpenCsvCli.statsArgs("data.tsv"),
        )
    }

    @Test
    fun `toSqliteArgs builds the csv to-sqlite command line`() {
        assertEquals(
            listOf("csv", "to-sqlite", "data.csv", "out.db"),
            OpenCsvCli.toSqliteArgs("data.csv", "out.db"),
        )
    }

    @Test
    fun `csv transformation args build command lines`() {
        assertEquals(
            listOf("csv", "delete-rows", "data.csv", "--rows", "2,4-6", "-o", "out.csv"),
            OpenCsvCli.deleteRowsArgs("data.csv", "2,4-6", "out.csv"),
        )
        assertEquals(
            listOf("csv", "delete-columns", "data.csv", "--columns", "1,3", "-o", "out.csv"),
            OpenCsvCli.deleteColumnsArgs("data.csv", "1,3", "out.csv"),
        )
        assertEquals(
            listOf("csv", "move-row", "data.csv", "--from", "3", "--to", "1", "-o", "out.csv"),
            OpenCsvCli.moveRowArgs("data.csv", "3", "1", "out.csv"),
        )
        assertEquals(
            listOf("csv", "move-column", "data.csv", "--from", "4", "--to", "2", "-o", "out.csv"),
            OpenCsvCli.moveColumnArgs("data.csv", "4", "2", "out.csv"),
        )
    }

    @Test
    fun `splitArgs builds the csv split command line`() {
        assertEquals(
            listOf("csv", "split", "data.csv", "--rows", "10000", "-o", "parts"),
            OpenCsvCli.splitArgs("data.csv", "10000", "parts"),
        )
    }

    @Test
    fun `defaultSplitOutputDir uses a sibling stem-parts directory`() {
        assertEquals(
            listOf("data", "sales-parts").joinToString(File.separator),
            OpenCsvCli.defaultSplitOutputDir("data${File.separator}sales.csv"),
        )
    }

    @Test
    fun `xmlToCsvArgs builds the xml conversion command line`() {
        assertEquals(
            listOf("csv", "from-xml", "data.xml", "-o", "data.csv"),
            OpenCsvCli.xmlToCsvArgs("data.xml", "data.csv"),
        )
        assertEquals(
            listOf("data", "sales.csv").joinToString(File.separator),
            OpenCsvCli.defaultXmlCsvOutput("data${File.separator}sales.xml"),
        )
    }

    @Test
    fun `tablesArgs builds the sqlite tables command line`() {
        assertEquals(
            listOf("sqlite", "tables", "app.db"),
            OpenCsvCli.tablesArgs("app.db"),
        )
    }

    @Test
    fun `schemaArgs lists all tables without a name`() {
        assertEquals(
            listOf("sqlite", "schema", "app.db"),
            OpenCsvCli.schemaArgs("app.db"),
        )
    }

    @Test
    fun `schemaArgs passes a table name`() {
        assertEquals(
            listOf("sqlite", "schema", "app.db", "users"),
            OpenCsvCli.schemaArgs("app.db", "users"),
        )
    }

    @Test
    fun `queryArgs builds the sqlite query command line`() {
        assertEquals(
            listOf("sqlite", "query", "app.db", "SELECT 1"),
            OpenCsvCli.queryArgs("app.db", "SELECT 1"),
        )
    }

    @Test
    fun `exportArgs builds the sqlite export command line`() {
        assertEquals(
            listOf("sqlite", "export", "app.db", "users", "users.csv"),
            OpenCsvCli.exportArgs("app.db", "users", "users.csv"),
        )
    }

    @Test
    fun `rowsArgs builds the sqlite rows command line`() {
        assertEquals(
            listOf("sqlite", "rows", "app.db", "users", "--limit", "500"),
            OpenCsvCli.rowsArgs("app.db", "users", 500),
        )
    }

    @Test
    fun `updateArgs builds the sqlite update command line`() {
        assertEquals(
            listOf("sqlite", "update", "app.db", "users", "--rowid", "7", "--set", "name=alice"),
            OpenCsvCli.updateArgs("app.db", "users", 7, "name", "alice"),
        )
    }

    @Test
    fun `insertArgs builds the sqlite insert command line`() {
        assertEquals(
            listOf("sqlite", "insert", "app.db", "users"),
            OpenCsvCli.insertArgs("app.db", "users"),
        )
    }

    @Test
    fun `deleteArgs builds the sqlite delete command line`() {
        assertEquals(
            listOf("sqlite", "delete", "app.db", "users", "--rowid", "7"),
            OpenCsvCli.deleteArgs("app.db", "users", 7),
        )
    }

    @Test
    fun `dbmlArgs builds the sqlite dbml command line`() {
        assertEquals(
            listOf("sqlite", "dbml", "app.db", "-o", "app.dbml"),
            OpenCsvCli.dbmlArgs("app.db", "app.dbml"),
        )
    }

    @Test
    fun `tablesJsonArgs adds the json flag`() {
        assertEquals(
            listOf("sqlite", "tables", "app.db", "--json"),
            OpenCsvCli.tablesJsonArgs("app.db"),
        )
    }

    @Test
    fun `isCsvFile accepts csv and tsv only`() {
        assertTrue(OpenCsvCli.isCsvFile("/data/users.csv"))
        assertTrue(OpenCsvCli.isCsvFile("/data/users.TSV"))
        assertFalse(OpenCsvCli.isCsvFile("/data/app.db"))
        assertFalse(OpenCsvCli.isCsvFile("/data/notes.txt"))
    }

    @Test
    fun `isSqliteFile accepts common database extensions`() {
        assertTrue(OpenCsvCli.isSqliteFile("/data/app.db"))
        assertTrue(OpenCsvCli.isSqliteFile("/data/app.sqlite"))
        assertTrue(OpenCsvCli.isSqliteFile("/data/app.sqlite3"))
        assertTrue(OpenCsvCli.isSqliteFile("/data/app.DB3"))
        assertFalse(OpenCsvCli.isSqliteFile("/data/users.csv"))
    }
}
