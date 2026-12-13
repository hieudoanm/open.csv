/** Custom editor for SQLite databases: browse tables and edit rows
 * through the `open-csv` CLI (`sqlite rows|update|insert|delete`). */

import * as vscode from 'vscode';
import { runOpenCsv } from './cli';

const VIEW_TYPE = 'opencsv.sqliteEditor';
const ROW_LIMIT = 1000;

interface WebviewMessage {
  command: string;
  table?: string;
  rowid?: number;
  col?: string;
  value?: string;
}

export function registerSqliteEditor(
  context: vscode.ExtensionContext,
  output: vscode.OutputChannel
): vscode.Disposable {
  const provider = new SqliteEditorProvider(output);
  const registration = vscode.window.registerCustomEditorProvider(
    VIEW_TYPE,
    provider,
    { webviewOptions: { retainContextWhenHidden: true } }
  );
  context.subscriptions.push(registration, provider);
  return registration;
}

let activePanel: vscode.WebviewPanel | undefined;
let activeUri: vscode.Uri | undefined;

/** The SQLite resource backing the currently focused custom editor, if any. */
export function activeSqliteDocument(): vscode.Uri | undefined {
  return activePanel?.active ? activeUri : undefined;
}

class SqliteEditorProvider implements vscode.CustomReadonlyEditorProvider {
  constructor(private readonly output: vscode.OutputChannel) {}

  dispose(): void {}

  /** The webview edits go through the `open-csv` CLI directly, so the
   * document model is just the resource URI — no TextDocument/backup. */
  async openCustomDocument(
    resource: vscode.Uri
  ): Promise<vscode.CustomDocument> {
    return { uri: resource, dispose: async () => {} };
  }

  resolveCustomEditor(
    document: vscode.CustomDocument,
    webviewPanel: vscode.WebviewPanel
  ): void {
    const resource = document.uri;
    activePanel = webviewPanel;
    activeUri = resource;
    webviewPanel.onDidDispose(() => {
      if (activePanel === webviewPanel) {
        activePanel = undefined;
        activeUri = undefined;
      }
    });
    webviewPanel.onDidChangeViewState((e) => {
      if (e.webviewPanel.active) {
        activePanel = webviewPanel;
        activeUri = resource;
      }
    });
    webviewPanel.webview.options = {
      enableScripts: true,
      localResourceRoots: [],
    };
    webviewPanel.webview.html = this.html();
    webviewPanel.webview.onDidReceiveMessage((msg: WebviewMessage) =>
      this.onMessage(resource, webviewPanel.webview, msg)
    );
    void this.sendTables(resource, webviewPanel.webview);
  }

  private async onMessage(
    resource: vscode.Uri,
    webview: vscode.Webview,
    msg: WebviewMessage
  ): Promise<void> {
    const db = resource.fsPath;
    switch (msg.command) {
      case 'ready':
      case 'refresh':
        await this.sendTables(resource, webview);
        break;
      case 'selectTable':
        if (msg.table) {
          await this.sendRows(db, webview, msg.table);
        }
        break;
      case 'updateCell':
        if (msg.table && msg.rowid !== undefined && msg.col && msg.value !== undefined) {
          const { code, stderr } = await runOpenCsv(
            [
              'sqlite', 'update', db, msg.table,
              '--rowid', String(msg.rowid),
              '--set', `${msg.col}=${msg.value}`,
            ],
            this.output
          );
          webview.postMessage({
            type: code === 0 ? 'cellSaved' : 'error',
            col: msg.col,
            rowid: msg.rowid,
            message: code === 0 ? undefined : stderr.trim() || 'update failed',
          });
        }
        break;
      case 'insertRow':
        if (msg.table) {
          const { stdout, stderr, code } = await runOpenCsv(
            ['sqlite', 'insert', db, msg.table],
            this.output
          );
          if (code !== 0) {
            webview.postMessage({ type: 'error', message: stderr.trim() });
          } else {
            const m = /rowid (\d+)/.exec(stdout);
            webview.postMessage({
              type: 'rowInserted',
              table: msg.table,
              rowid: m ? Number(m[1]) : undefined,
            });
          }
        }
        break;
      case 'deleteRow':
        if (msg.table && msg.rowid !== undefined) {
          const { code, stderr } = await runOpenCsv(
            ['sqlite', 'delete', db, msg.table, '--rowid', String(msg.rowid)],
            this.output
          );
          webview.postMessage({
            type: code === 0 ? 'rowDeleted' : 'error',
            rowid: msg.rowid,
            message: code === 0 ? undefined : stderr.trim() || 'delete failed',
          });
        }
        break;
      case 'dbml': {
        const out = db.replace(/\.[^.]+$/, '') + '.dbml';
        const { code, stderr } = await runOpenCsv(
          ['sqlite', 'dbml', db, '-o', out],
          this.output
        );
        if (code === 0) {
          const doc = await vscode.workspace.openTextDocument(out);
          await vscode.window.showTextDocument(doc);
          webview.postMessage({ type: 'status', message: `wrote ${out}` });
        } else {
          webview.postMessage({
            type: 'error',
            message: stderr.trim() || 'dbml generation failed',
          });
        }
        break;
      }
    }
  }

  private async sendTables(
    resource: vscode.Uri,
    webview: vscode.Webview
  ): Promise<void> {
    const { stdout, code } = await runOpenCsv(
      ['sqlite', 'tables', resource.fsPath, '--json'],
      this.output
    );
    if (code !== 0) {
      webview.postMessage({ type: 'error', message: 'failed to list tables' });
      return;
    }
    try {
      const tables = JSON.parse(stdout) as { name: string; rows: number }[];
      webview.postMessage({ type: 'tables', tables });
    } catch {
      webview.postMessage({ type: 'error', message: 'could not parse tables' });
    }
  }

  private async sendRows(
    db: string,
    webview: vscode.Webview,
    table: string
  ): Promise<void> {
    const { stdout, code, stderr } = await runOpenCsv(
      ['sqlite', 'rows', db, table, '--limit', String(ROW_LIMIT + 1)],
      this.output
    );
    if (code !== 0) {
      webview.postMessage({ type: 'error', message: stderr.trim() });
      return;
    }
    try {
      const all = JSON.parse(stdout) as Record<string, unknown>[];
      const truncated = all.length > ROW_LIMIT;
      webview.postMessage({
        type: 'rows',
        table,
        rows: truncated ? all.slice(0, ROW_LIMIT) : all,
        truncated,
      });
    } catch {
      webview.postMessage({ type: 'error', message: 'could not parse rows' });
    }
  }

  private html(): string {
    const nonce = getNonce();
    const csp = [
      `default-src 'none'`,
      `script-src 'nonce-${nonce}'`,
      `style-src 'unsafe-inline'`,
    ].join('; ');
    return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="${csp}">
<style>
  :root { color-scheme: light dark; }
  * { box-sizing: border-box; }
  body { margin: 0; font: 13px/1.4 var(--vscode-font-family); color: var(--vscode-foreground); display: flex; height: 100vh; }
  #sidebar { width: 220px; min-width: 160px; border-right: 1px solid var(--vscode-panel-border); overflow-y: auto; padding: 8px; }
  #sidebar h3 { margin: 4px 0 8px; font-size: 11px; text-transform: uppercase; letter-spacing: .05em; opacity: .7; }
  .tbl { display: block; width: 100%; text-align: left; background: none; border: 0; color: inherit; font: inherit; padding: 4px 6px; border-radius: 4px; cursor: pointer; }
  .tbl:hover { background: var(--vscode-list-hoverBackground); }
  .tbl.active { background: var(--vscode-list-activeSelectionBackground); color: var(--vscode-list-activeSelectionForeground); }
  .tbl .cnt { opacity: .6; font-size: 11px; margin-left: 6px; }
  #main { flex: 1; display: flex; flex-direction: column; min-width: 0; }
  #toolbar { display: flex; gap: 6px; align-items: center; padding: 8px; border-bottom: 1px solid var(--vscode-panel-border); }
  #toolbar .name { font-weight: 600; margin-right: auto; }
  button { background: var(--vscode-button-background); color: var(--vscode-button-foreground); border: 0; border-radius: 4px; padding: 4px 10px; font: inherit; cursor: pointer; }
  button.secondary { background: var(--vscode-button-secondaryBackground); color: var(--vscode-button-secondaryForeground); }
  #status { padding: 4px 10px; font-size: 12px; min-height: 20px; color: var(--vscode-descriptionForeground); }
  #status.err { color: var(--vscode-errorForeground); }
  #gridwrap { flex: 1; overflow: auto; }
  table { border-collapse: collapse; font-size: 12px; }
  th, td { border: 1px solid var(--vscode-panel-border); padding: 0; }
  th { position: sticky; top: 0; background: var(--vscode-editor-background); z-index: 1; padding: 4px 8px; text-align: left; white-space: nowrap; }
  td { min-width: 80px; }
  td input { width: 100%; border: 0; background: transparent; color: inherit; font: inherit; padding: 3px 6px; }
  td input:focus { outline: 1px solid var(--vscode-focusBorder); outline-offset: -1px; }
  td.rowid, th.rowid { background: var(--vscode-sideBar-background); color: var(--vscode-descriptionForeground); text-align: right; padding: 3px 8px; user-select: none; }
  td.actions, th.actions { padding: 0 4px; text-align: center; }
  td.actions button { padding: 0 6px; font-size: 11px; background: none; color: var(--vscode-descriptionForeground); }
  td.actions button:hover { color: var(--vscode-errorForeground); }
  .dirty { outline: 1px dashed var(--vscode-charts-yellow, #cca700); outline-offset: -2px; }
  .saved { outline: 1px solid var(--vscode-charts-green, #89d185); outline-offset: -2px; }
  #empty { padding: 24px; opacity: .6; }
</style>
</head>
<body>
<div id="sidebar"><h3>Tables</h3><div id="tables"><div id="empty">loading…</div></div></div>
<div id="main">
  <div id="toolbar">
    <span class="name" id="tname">—</span>
    <button class="secondary" id="refresh">Refresh</button>
    <button class="secondary" id="addrow">+ Row</button>
    <button id="dbml">Generate DBML</button>
  </div>
  <div id="status"></div>
  <div id="gridwrap"><div id="empty">Select a table</div></div>
</div>
<script nonce="${nonce}">
const vscode = acquireVsCodeApi();
const $ = (s) => document.querySelector(s);
let currentTable = null;

function post(msg) { vscode.postMessage(msg); }
function status(text, isErr) {
  const el = $('#status');
  el.textContent = text || '';
  el.className = isErr ? 'err' : '';
}
function esc(s) {
  return String(s ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
}
function fmt(v) { return v === null || v === undefined ? '' : String(v); }

window.addEventListener('message', (e) => {
  const m = e.data;
  if (m.type === 'tables') {
    const el = $('#tables');
    el.innerHTML = '';
    if (!m.tables.length) { el.innerHTML = '<div id="empty">no tables</div>'; return; }
    for (const t of m.tables) {
      const b = document.createElement('button');
      b.className = 'tbl' + (t.name === currentTable ? ' active' : '');
      b.innerHTML = esc(t.name) + '<span class="cnt">' + t.rows + '</span>';
      b.onclick = () => { currentTable = t.name; post({command:'selectTable', table:t.name}); renderTables(m.tables); };
      el.appendChild(b);
    }
  } else if (m.type === 'rows') {
    renderRows(m.rows, m.truncated);
    status(m.truncated ? 'showing first ' + ${ROW_LIMIT} + ' rows' : '');
  } else if (m.type === 'cellSaved') {
    flash(m.rowid, m.col, 'saved');
  } else if (m.type === 'rowInserted') {
    status('row inserted' + (m.rowid ? ' (rowid ' + m.rowid + ')' : ''));
    if (currentTable) post({command:'selectTable', table: currentTable});
  } else if (m.type === 'rowDeleted') {
    document.querySelector('tr[data-rowid="' + m.rowid + '"]')?.remove();
  } else if (m.type === 'status') {
    status(m.message);
  } else if (m.type === 'error') {
    status(m.message || 'error', true);
  }
});

function renderTables(tables) {
  // re-render sidebar active state without refetching
  const el = $('#tables');
  el.innerHTML = '';
  for (const t of tables) {
    const b = document.createElement('button');
    b.className = 'tbl' + (t.name === currentTable ? ' active' : '');
    b.innerHTML = esc(t.name) + '<span class="cnt">' + t.rows + '</span>';
    b.onclick = () => { currentTable = t.name; post({command:'selectTable', table:t.name}); };
    el.appendChild(b);
  }
}

function renderRows(rows, truncated) {
  const wrap = $('#gridwrap');
  if (!rows.length) { wrap.innerHTML = '<div id="empty">(empty table)</div>'; return; }
  const keys = Object.keys(rows[0]).filter(k => k !== '_tb_rowid');
  const editable = rows.some(r => r._tb_rowid !== undefined && r._tb_rowid !== null);
  let html = '<table><thead><tr><th class="rowid">#</th>';
  for (const c of keys) html += '<th>' + esc(c) + '</th>';
  html += '<th class="actions"></th></tr></thead><tbody>';
  for (const r of rows) {
    const rid = r._tb_rowid;
    const dis = editable && rid !== undefined && rid !== null ? '' : ' disabled';
    html += '<tr data-rowid="' + esc(rid) + '"><td class="rowid">' + esc(rid ?? '') + '</td>';
    for (const c of keys) {
      html += '<td data-col="' + esc(c) + '"><input' + dis + ' value="' + esc(fmt(r[c])) + '" spellcheck="false"></td>';
    }
    html += '<td class="actions">' + (dis ? '' : '<button title="delete row">×</button>') + '</td></tr>';
  }
  html += '</tbody></table>';
  wrap.innerHTML = html;
  $('#tname').textContent = currentTable + (truncated ? ' (first ' + ${ROW_LIMIT} + ')' : '');

  wrap.querySelectorAll('td input:not([disabled])').forEach((input) => {
    input.addEventListener('blur', commit);
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') { e.preventDefault(); input.blur(); }
      if (e.key === 'Escape') { input.value = input.defaultValue; input.blur(); }
    });
  });
  wrap.querySelectorAll('td.actions button').forEach((btn) => {
    btn.addEventListener('click', () => {
      const tr = btn.closest('tr');
      const rid = Number(tr.dataset.rowid);
      if (confirm('Delete row ' + rid + '?')) post({command:'deleteRow', table:currentTable, rowid:rid});
    });
  });
}

function commit(e) {
  const input = e.target;
  if (input.value === input.defaultValue) return;
  const td = input.closest('td');
  const tr = input.closest('tr');
  const rid = Number(tr.dataset.rowid);
  const col = td.dataset.col;
  td.classList.add('dirty');
  status('saving ' + col + '…');
  post({command:'updateCell', table:currentTable, rowid:rid, col, value: input.value});
  input.defaultValue = input.value;
}

function flash(rowid, col, cls) {
  const tr = document.querySelector('tr[data-rowid="' + rowid + '"]');
  if (!tr) return;
  const td = tr.querySelector('td[data-col="' + col + '"]');
  if (td) { td.classList.remove('dirty'); td.classList.add(cls); setTimeout(() => td.classList.remove(cls), 800); }
}

$('#refresh').onclick = () => { post({command:'refresh'}); if (currentTable) post({command:'selectTable', table:currentTable}); };
$('#addrow').onclick = () => { if (currentTable) post({command:'insertRow', table:currentTable}); };
$('#dbml').onclick = () => post({command:'dbml'});

post({command:'ready'});
</script>
</body>
</html>`;
  }
}

function getNonce(): string {
  let text = '';
  const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';
  for (let i = 0; i < 32; i++) {
    text += chars.charAt(Math.floor(Math.random() * chars.length));
  }
  return text;
}
