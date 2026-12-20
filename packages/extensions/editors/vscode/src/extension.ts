/** open-csv — CSV/TSV + SQLite extension.
 * Activation wiring only; logic lives in csv/rainbow/inspect/cli modules. */

import * as vscode from 'vscode';
import { RainbowHighlighter } from './rainbow';
import { formatShape, inspectDocument } from './inspect';
import { pickDatabase, runOpenCsv } from './cli';
import { registerSqliteEditor } from './sqliteEditor';
import { registerCsvEditor } from './csvEditor';
import { activeTableDocument, activeTableUri } from './activeDocument';

let rainbow: RainbowHighlighter;
let output: vscode.OutputChannel;
let statusItem: vscode.StatusBarItem;

export function activate(context: vscode.ExtensionContext): void {
  output = vscode.window.createOutputChannel('open-csv');
  rainbow = new RainbowHighlighter(output);
  context.subscriptions.push(rainbow, output);

  statusItem = vscode.window.createStatusBarItem(
    vscode.StatusBarAlignment.Right,
    100
  );
  statusItem.command = 'opencsv.inspectCsv';
  context.subscriptions.push(statusItem);

  registerSqliteEditor(context, output);
  registerCsvEditor(context);

  const refreshStatus = (editor?: vscode.TextEditor) => {
    const doc =
      editor?.document ??
      vscode.window.activeTextEditor?.document ??
      activeTableDocument('csv');
    if (
      doc &&
      (doc.languageId === 'csv' ||
        doc.languageId === 'tsv' ||
        /\.(csv|tsv)$/i.test(doc.fileName))
    ) {
      const shape = inspectDocument(doc);
      statusItem.text = `$(table) ${shape.rows}×${shape.columns}`;
      statusItem.tooltip = `${doc.fileName} — ${shape.delimiter} delimited, ${shape.hasHeader ? 'header' : 'no header'}`;
      statusItem.show();
    } else {
      statusItem.hide();
    }
  };

  context.subscriptions.push(
    vscode.window.onDidChangeActiveTextEditor(refreshStatus),
    vscode.window.onDidChangeTextEditorSelection((e) =>
      refreshStatus(e.textEditor)
    ),
    vscode.workspace.onDidChangeTextDocument((e) => {
      const editor = vscode.window.visibleTextEditors.find(
        (ed) => ed.document === e.document
      );
      if (editor) {
        rainbow.scheduleRefresh(editor);
      }
      refreshStatus(editor);
    }),
    vscode.window.onDidChangeVisibleTextEditors((editors) => {
      for (const ed of editors) {
        rainbow.refresh(ed.document);
      }
      refreshStatus();
    })
  );
  refreshStatus();

  const applyCsvTransform = async (
    argsForFile: (file: string) => string[]
  ): Promise<void> => {
    const doc = activeTableDocument('csv');
    if (!doc) {
      vscode.window.showWarningMessage('open-csv: no active CSV/TSV file');
      return;
    }
    await doc.save();
    const { code, stdout, stderr } = await runOpenCsv(
      argsForFile(doc.fileName),
      output
    );
    if (code !== 0) {
      vscode.window.showErrorMessage(
        `open-csv: transform failed — ${stderr.trim() || 'see output'}`
      );
      return;
    }
    const edit = new vscode.WorkspaceEdit();
    edit.replace(
      doc.uri,
      new vscode.Range(doc.positionAt(0), doc.positionAt(doc.getText().length)),
      stdout
    );
    if (await vscode.workspace.applyEdit(edit)) {
      vscode.window.showInformationMessage('open-csv: CSV updated');
    }
  };

  const positionInput = async (
    title: string,
    placeHolder: string
  ): Promise<string | undefined> =>
    vscode.window.showInputBox({
      title,
      placeHolder,
      ignoreFocusOut: true,
      validateInput: (value) =>
        value.trim() ? undefined : 'Enter a 1-based position or range',
    });

  context.subscriptions.push(
    vscode.commands.registerCommand('opencsv.inspectCsv', async () => {
      const doc = activeTableDocument('csv');
      if (!doc) {
        vscode.window.showWarningMessage('open-csv: no active CSV/TSV file');
        return;
      }
      const shape = inspectDocument(doc);
      const text = formatShape(shape, doc.fileName);
      output.clear();
      output.appendLine(text);
      output.show(true);
      vscode.window.showInformationMessage(
        `open-csv: ${shape.rows} rows × ${shape.columns} cols (${shape.delimiter})`
      );
    }),

    vscode.commands.registerCommand('opencsv.statsCsv', async () => {
      const doc = activeTableDocument('csv');
      if (!doc) {
        vscode.window.showWarningMessage('open-csv: no active CSV/TSV file');
        return;
      }
      const file = doc.fileName;
      await doc.save();
      const { code } = await runOpenCsv(['csv', 'stats', file], output);
      if (code === 0) {
        output.show(true);
      } else {
        vscode.window.showErrorMessage('open-csv: stats failed — see output');
      }
    }),

    vscode.commands.registerCommand('opencsv.deleteCsvRows', async () => {
      const rows = await positionInput(
        'Delete CSV rows',
        'Rows to delete, e.g. 2,4-6 (1-based line numbers)'
      );
      if (!rows) return;
      await applyCsvTransform((file) => [
        'csv',
        'delete-rows',
        file,
        '--rows',
        rows.trim(),
      ]);
    }),

    vscode.commands.registerCommand('opencsv.deleteCsvColumns', async () => {
      const columns = await positionInput(
        'Delete CSV columns',
        'Columns to delete, e.g. 2,4-6 (1-based)'
      );
      if (!columns) return;
      await applyCsvTransform((file) => [
        'csv',
        'delete-columns',
        file,
        '--columns',
        columns.trim(),
      ]);
    }),

    vscode.commands.registerCommand('opencsv.moveCsvRow', async () => {
      const from = await positionInput('Move CSV row', 'Row to move (1-based)');
      if (!from) return;
      const to = await positionInput(
        'Move CSV row',
        'Destination row (1-based)'
      );
      if (!to) return;
      await applyCsvTransform((file) => [
        'csv',
        'move-row',
        file,
        '--from',
        from.trim(),
        '--to',
        to.trim(),
      ]);
    }),

    vscode.commands.registerCommand('opencsv.moveCsvColumn', async () => {
      const from = await positionInput(
        'Move CSV column',
        'Column to move (1-based)'
      );
      if (!from) return;
      const to = await positionInput(
        'Move CSV column',
        'Destination column (1-based)'
      );
      if (!to) return;
      await applyCsvTransform((file) => [
        'csv',
        'move-column',
        file,
        '--from',
        from.trim(),
        '--to',
        to.trim(),
      ]);
    }),

    vscode.commands.registerCommand('opencsv.toggleRainbow', () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor) {
        return;
      }
      const on = rainbow.toggle(editor.document);
      vscode.window.showInformationMessage(
        `open-csv: rainbow columns ${on ? 'on' : 'off'}`
      );
    }),

    vscode.commands.registerCommand('opencsv.csvToSqlite', async () => {
      const doc = activeTableDocument('csv');
      if (!doc) {
        vscode.window.showWarningMessage('open-csv: no active CSV/TSV file');
        return;
      }
      await doc.save();
      const db = await vscode.window.showSaveDialog({
        title: 'Import CSV into SQLite — choose database',
        filters: { SQLite: ['db', 'sqlite', 'sqlite3'] },
      });
      if (!db) {
        return;
      }
      const { code } = await runOpenCsv(
        ['csv', 'to-sqlite', doc.fileName, db.fsPath],
        output
      );
      if (code === 0) {
        vscode.window.showInformationMessage(
          `open-csv: imported ${doc.fileName} → ${db.fsPath}`
        );
      } else {
        vscode.window.showErrorMessage('open-csv: import failed — see output');
      }
    }),

    vscode.commands.registerCommand('opencsv.sqliteTables', async () => {
      const db =
        activeTableUri('sqlite') ?? (await pickDatabase('List SQLite tables'));
      if (!db) {
        return;
      }
      const { code } = await runOpenCsv(
        ['sqlite', 'tables', db.fsPath],
        output
      );
      if (code === 0) {
        output.show(true);
      }
    }),

    vscode.commands.registerCommand('opencsv.sqliteQuery', async () => {
      const db =
        activeTableUri('sqlite') ??
        (await pickDatabase('Query SQLite database'));
      if (!db) {
        return;
      }
      const sql = await vscode.window.showInputBox({
        title: 'SQL query',
        placeHolder: 'SELECT * FROM my_table LIMIT 10',
        ignoreFocusOut: true,
      });
      if (!sql) {
        return;
      }
      const { code } = await runOpenCsv(
        ['sqlite', 'query', db.fsPath, sql],
        output
      );
      if (code === 0) {
        output.show(true);
      } else {
        vscode.window.showErrorMessage('open-csv: query failed — see output');
      }
    }),

    vscode.commands.registerCommand('opencsv.sqliteExportCsv', async () => {
      const db =
        activeTableUri('sqlite') ?? (await pickDatabase('Export SQLite table'));
      if (!db) {
        return;
      }
      const source = await vscode.window.showInputBox({
        title: 'Table name or SELECT query',
        placeHolder: 'my_table  (or SELECT ...)',
        ignoreFocusOut: true,
      });
      if (!source) {
        return;
      }
      const out = await vscode.window.showSaveDialog({
        title: 'Export to CSV',
        filters: { CSV: ['csv'] },
        defaultUri: vscode.Uri.file(`${source.replace(/[^\w-]+/g, '_')}.csv`),
      });
      if (!out) {
        return;
      }
      const { code } = await runOpenCsv(
        ['sqlite', 'export', db.fsPath, source, out.fsPath],
        output
      );
      if (code === 0) {
        vscode.window.showInformationMessage(
          `open-csv: exported to ${out.fsPath}`
        );
      }
    }),

    vscode.commands.registerCommand('opencsv.sqliteDbml', async () => {
      const db =
        activeTableUri('sqlite') ??
        (await pickDatabase('Generate DBML from SQLite'));
      if (!db) {
        return;
      }
      const out = db.fsPath.replace(/\.[^.]+$/, '') + '.dbml';
      const { code, stderr } = await runOpenCsv(
        ['sqlite', 'dbml', db.fsPath, '-o', out],
        output
      );
      if (code === 0) {
        const doc = await vscode.workspace.openTextDocument(out);
        await vscode.window.showTextDocument(doc);
      } else {
        vscode.window.showErrorMessage(
          `open-csv: dbml failed — ${stderr.trim()}`
        );
      }
    })
  );
}

export function deactivate(): void {
  rainbow?.dispose();
  statusItem?.dispose();
}
