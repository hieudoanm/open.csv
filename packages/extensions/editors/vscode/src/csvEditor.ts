/** Custom editor for CSV/TSV files: a spreadsheet-style grid backed by the
 * document text. Edits are serialized back to CSV (quote-aware) and saved
 * through the backing TextDocument. */

import * as vscode from 'vscode';
import { sniffDelimiter } from './csv';

const VIEW_TYPE = 'opencsv.csvEditor';
const SAVE_DEBOUNCE_MS = 800;

interface WebviewMessage {
  command: string;
  csv?: string;
}

interface InitPayload {
  type: 'init';
  csv: string;
  delim: string;
}

export function registerCsvEditor(
  context: vscode.ExtensionContext
): vscode.Disposable {
  const provider = new CsvEditorProvider();
  const registration = vscode.window.registerCustomEditorProvider(
    VIEW_TYPE,
    provider,
    { webviewOptions: { retainContextWhenHidden: true } }
  );
  context.subscriptions.push(registration, provider);
  return registration;
}

let activePanel: vscode.WebviewPanel | undefined;
let activeDoc: vscode.TextDocument | undefined;

/** The CSV/TSV document backing the currently focused custom editor, if any. */
export function activeCsvDocument(): vscode.TextDocument | undefined {
  return activePanel?.active ? activeDoc : undefined;
}

class CsvEditorProvider implements vscode.CustomTextEditorProvider {
  /** document uri → true while we apply our own edit (ignore the echo). */
  private readonly ownEdits = new Set<string>();

  dispose(): void {}

  resolveCustomTextEditor(
    document: vscode.TextDocument,
    webviewPanel: vscode.WebviewPanel
  ): void {
    activePanel = webviewPanel;
    activeDoc = document;
    webviewPanel.onDidDispose(() => {
      if (activePanel === webviewPanel) {
        activePanel = undefined;
        activeDoc = undefined;
      }
    });
    webviewPanel.onDidChangeViewState((e) => {
      if (e.webviewPanel.active) {
        activePanel = webviewPanel;
        activeDoc = document;
      }
    });
    webviewPanel.webview.options = { enableScripts: true };
    webviewPanel.webview.html = this.html();
    webviewPanel.webview.onDidReceiveMessage((msg: WebviewMessage) =>
      this.onMessage(document, webviewPanel.webview, msg)
    );
    const changeSubscription = vscode.workspace.onDidChangeTextDocument(
      (event) => {
        const key = document.uri.toString();
        if (event.document.uri.toString() !== key || this.ownEdits.has(key)) {
          return;
        }
        this.post(document, webviewPanel.webview);
      }
    );
    webviewPanel.onDidDispose(() => changeSubscription.dispose());
    this.post(document, webviewPanel.webview);
  }

  private post(document: vscode.TextDocument, webview: vscode.Webview): void {
    const payload: InitPayload = {
      type: 'init',
      csv: document.getText(),
      delim: this.delimiterFor(document),
    };
    void webview.postMessage(payload);
  }

  private delimiterFor(document: vscode.TextDocument): string {
    if (/\.tsv$/i.test(document.fileName)) {
      return '\t';
    }
    const sample: string[] = [];
    const limit = Math.min(document.lineCount, 50);
    for (let i = 0; i < limit; i++) {
      sample.push(document.lineAt(i).text);
    }
    return sniffDelimiter(sample);
  }

  private async onMessage(
    document: vscode.TextDocument,
    webview: vscode.Webview,
    msg: WebviewMessage
  ): Promise<void> {
    if (msg.command !== 'save' || typeof msg.csv !== 'string') {
      return;
    }
    const key = document.uri.toString();
    this.ownEdits.add(key);
    try {
      const fullRange = new vscode.Range(
        document.positionAt(0),
        document.positionAt(document.getText().length)
      );
      const edit = new vscode.WorkspaceEdit();
      edit.replace(document.uri, fullRange, msg.csv);
      await vscode.workspace.applyEdit(edit);
      await document.save();
    } finally {
      setTimeout(() => this.ownEdits.delete(key), 500);
    }
  }

  private html(): string {
    const nonce = getNonce();
    return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'nonce-${nonce}'; style-src 'unsafe-inline';">
<style>
  body { font: 13px/1.4 var(--vscode-font-family); margin: 0; display: flex; flex-direction: column; height: 100vh; }
  #bar { display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-bottom: 1px solid var(--vscode-panel-border); }
  #status { color: var(--vscode-descriptionForeground); font-size: 12px; }
  #grid-wrap { flex: 1; overflow: auto; }
  table { border-collapse: collapse; }
  td { border: 1px solid var(--vscode-panel-border); padding: 0; }
  td.rowhead { background: var(--vscode-sideBar-background); color: var(--vscode-descriptionForeground); min-width: 40px; text-align: center; font-size: 11px; padding: 2px 6px; user-select: none; position: sticky; left: 0; z-index: 2; }
  tr.head td { background: var(--vscode-editor-inactiveSelectionBackground); font-weight: 600; position: sticky; top: 0; z-index: 1; }
  input { width: 100%; min-width: 90px; border: 0; outline: none; background: transparent; color: var(--vscode-editor-foreground); font: inherit; padding: 4px 6px; box-sizing: border-box; }
  input:focus { background: var(--vscode-editor-selectionBackground); }
  td.selected-row, td.selected-col { background: var(--vscode-editor-inactiveSelectionBackground); }
  td.rowhead { cursor: pointer; }
  .btn { margin: 0 10px 10px; }
</style>
</head>
<body>
<div id="bar">
  <strong>open-csv</strong>
  <span id="status"></span>
  <span style="flex:1"></span>
  <button id="addrow">+ Row</button>
  <button id="addcol">+ Column</button>
  <button id="delrow">− Row</button>
  <button id="delcol">− Column</button>
  <button id="rowup">Row ↑</button>
  <button id="rowdown">Row ↓</button>
  <button id="colleft">Col ←</button>
  <button id="colright">Col →</button>
</div>
<div id="grid-wrap"><table id="grid"></table></div>
<button id="savebtn" class="btn">Save now</button>
<script nonce="${nonce}">
const vscode = acquireVsCodeApi();
const grid = document.getElementById('grid');
const statusEl = document.getElementById('status');
let rows = [];
let delim = ',';
let dirty = false;
let saveTimer = null;
let selected = { r: 0, c: 0 };

function parseCsv(text, d) {
  const out = [];
  let row = [], field = '', inQ = false, i = 0;
  const pushField = () => { row.push(field); field = ''; };
  const pushRow = () => { pushField(); out.push(row); row = []; };
  while (i < text.length) {
    const ch = text[i];
    if (inQ) {
      if (ch === '"') {
        if (text[i + 1] === '"') { field += '"'; i += 2; continue; }
        inQ = false; i++; continue;
      }
      field += ch; i++; continue;
    }
    if (ch === '"' && field === '') { inQ = true; i++; continue; }
    if (ch === d) { pushField(); i++; continue; }
    if (ch === '\\r') { i++; continue; }
    if (ch === '\\n') { pushRow(); i++; continue; }
    field += ch; i++;
  }
  pushRow();
  const last = out[out.length - 1];
  if (out.length > 1 && last.length === 1 && last[0] === '') out.pop();
  return out.length ? out : [['']];
}

function esc(v) {
  return v.includes('"') || v.includes('\\n') || v.includes('\\r') ||
         v.includes(delim) || v !== v.trim()
    ? '"' + v.replace(/"/g, '""') + '"'
    : v;
}

function serialize() {
  return rows.map(r => r.map(esc).join(delim)).join('\\n') + '\\n';
}

function colCount() {
  return Math.max(1, ...rows.map(r => r.length));
}

function render() {
  grid.innerHTML = '';
  const cols = colCount();
  for (let r = 0; r < rows.length; r++) {
    const tr = document.createElement('tr');
    if (r === 0) tr.className = 'head';
    const rh = document.createElement('td');
    rh.className = 'rowhead' + (r === selected.r ? ' selected-row' : '');
    rh.textContent = String(r + 1);
    rh.addEventListener('click', () => {
      selected = { r, c: selected.c };
      paintSelection();
    });
    tr.appendChild(rh);
    for (let c = 0; c < cols; c++) {
      const td = document.createElement('td');
      if (r === selected.r) td.classList.add('selected-row');
      if (c === selected.c) td.classList.add('selected-col');
      const inp = document.createElement('input');
      inp.value = rows[r][c] ?? '';
      inp.addEventListener('input', () => {
        while (rows[r].length < cols) rows[r].push('');
        rows[r][c] = inp.value;
        markDirty();
      });
      inp.addEventListener('focus', () => {
        selected = { r, c };
        paintSelection();
      });
      td.appendChild(inp);
      tr.appendChild(td);
    }
    grid.appendChild(tr);
  }
  statusEl.textContent =
    rows.length + ' rows × ' + cols + ' cols' + (dirty ? ' • unsaved' : '');
}

function paintSelection() {
  Array.from(grid.children).forEach((tr, r) => {
    Array.from(tr.children).forEach((td, index) => {
      td.classList.toggle('selected-row', r === selected.r);
      if (index > 0) td.classList.toggle('selected-col', index - 1 === selected.c);
    });
  });
}

function markDirty() {
  dirty = true;
  statusEl.textContent =
    rows.length + ' rows × ' + colCount() + ' cols • unsaved';
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(save, ${SAVE_DEBOUNCE_MS});
}

function save() {
  if (!dirty) return;
  dirty = false;
  vscode.postMessage({ command: 'save', csv: serialize() });
  statusEl.textContent = rows.length + ' rows × ' + colCount() + ' cols • saved';
}

document.getElementById('savebtn').addEventListener('click', save);
document.getElementById('addrow').addEventListener('click', () => {
  rows.push(new Array(colCount()).fill(''));
  render(); markDirty();
});
document.getElementById('addcol').addEventListener('click', () => {
  for (const r of rows) r.push('');
  render(); markDirty();
});

function normalizeRows() {
  const cols = colCount();
  rows = rows.map((row) => {
    const next = row.slice();
    while (next.length < cols) next.push('');
    return next;
  });
}

function deleteRow() {
  if (rows.length <= 1) return;
  rows.splice(selected.r, 1);
  selected.r = Math.min(selected.r, rows.length - 1);
  render(); markDirty();
}

function deleteColumn() {
  if (colCount() <= 1) return;
  for (const row of rows) row.splice(selected.c, 1);
  selected.c = Math.min(selected.c, colCount() - 1);
  render(); markDirty();
}

function moveRow(delta) {
  const to = selected.r + delta;
  if (to < 0 || to >= rows.length) return;
  const row = rows.splice(selected.r, 1)[0];
  rows.splice(to, 0, row);
  selected.r = to;
  render(); markDirty();
}

function moveColumn(delta) {
  const cols = colCount();
  const to = selected.c + delta;
  if (to < 0 || to >= cols) return;
  normalizeRows();
  for (const row of rows) {
    const cell = row.splice(selected.c, 1)[0];
    row.splice(to, 0, cell);
  }
  selected.c = to;
  render(); markDirty();
}

document.getElementById('delrow').addEventListener('click', deleteRow);
document.getElementById('delcol').addEventListener('click', deleteColumn);
document.getElementById('rowup').addEventListener('click', () => moveRow(-1));
document.getElementById('rowdown').addEventListener('click', () => moveRow(1));
document.getElementById('colleft').addEventListener('click', () => moveColumn(-1));
document.getElementById('colright').addEventListener('click', () => moveColumn(1));
document.addEventListener('keydown', (event) => {
  if (!event.altKey || !event.shiftKey) return;
  if (event.key === 'ArrowUp') moveRow(-1);
  else if (event.key === 'ArrowDown') moveRow(1);
  else if (event.key === 'ArrowLeft') moveColumn(-1);
  else if (event.key === 'ArrowRight') moveColumn(1);
  else return;
  event.preventDefault();
});

window.addEventListener('message', (e) => {
  const m = e.data;
  if (m && m.type === 'init' && typeof m.csv === 'string') {
    delim = typeof m.delim === 'string' && m.delim ? m.delim : ',';
    rows = parseCsv(m.csv, delim);
    dirty = false;
    render();
  }
});
</script>
</body>
</html>`;
  }
}

function getNonce(): string {
  const chars =
    'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';
  let nonce = '';
  for (let i = 0; i < 32; i++) {
    nonce += chars.charAt(Math.floor(Math.random() * chars.length));
  }
  return nonce;
}
