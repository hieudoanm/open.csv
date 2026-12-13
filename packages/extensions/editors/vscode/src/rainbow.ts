/** Rainbow-column highlighting for CSV/TSV — the Rainbow CSV replacement.
 * Each field gets a background tint cycling through `opencsv.rainbow.N`
 * theme colors contributed by this extension. */

import * as vscode from 'vscode';
import { sniffDelimiter, splitLine } from './csv';

const MAX_SAMPLE_LINES = 50;
const MAX_DECORATED_LINES = 5000;
const COLOR_COUNT = 12;

interface DocState {
  enabled: boolean;
  timeout?: NodeJS.Timeout;
}

export class RainbowHighlighter {
  private readonly docs = new Map<string, DocState>();
  private types?: vscode.TextEditorDecorationType[];

  constructor(private readonly output: vscode.OutputChannel) {}

  isEnabled(document: vscode.TextDocument): boolean {
    const key = document.uri.toString();
    return (
      this.docs.get(key)?.enabled ??
      vscode.workspace
        .getConfiguration('open-csv')
        .get<boolean>('rainbow.enabled', true)
    );
  }

  toggle(document: vscode.TextDocument): boolean {
    const key = document.uri.toString();
    const enabled = !this.isEnabled(document);
    this.docs.set(key, { enabled });
    this.refresh(document);
    return enabled;
  }

  /** Recompute decorations for an editor (debounced on text changes). */
  scheduleRefresh(editor: vscode.TextEditor): void {
    const doc = editor.document;
    if (!this.isTableDocument(doc) || !this.isEnabled(doc)) {
      return;
    }
    const key = doc.uri.toString();
    let s = this.docs.get(key);
    if (!s) {
      s = { enabled: this.isEnabled(doc) };
      this.docs.set(key, s);
    }
    if (s.timeout) {
      clearTimeout(s.timeout);
    }
    s.timeout = setTimeout(() => this.refresh(doc), 250);
  }

  refresh(document: vscode.TextDocument): void {
    const editor = vscode.window.visibleTextEditors.find(
      (e) => e.document.uri.toString() === document.uri.toString()
    );
    if (!editor) {
      return;
    }
    if (!this.isTableDocument(document)) {
      this.clear(editor);
      return;
    }
    if (this.isEnabled(document)) {
      this.apply(editor);
    } else {
      this.clear(editor);
    }
  }

  private isTableDocument(doc: vscode.TextDocument): boolean {
    if (doc.languageId === 'csv' || doc.languageId === 'tsv') {
      return true;
    }
    return /\.(csv|tsv)$/i.test(doc.fileName) && doc.languageId === 'plaintext';
  }

  private decorationTypes(): vscode.TextEditorDecorationType[] {
    if (!this.types) {
      const n = Math.min(
        Math.max(
          vscode.workspace
            .getConfiguration('open-csv')
            .get<number>('rainbow.colors', COLOR_COUNT),
          2
        ),
        COLOR_COUNT
      );
      this.types = Array.from({ length: n }, (_, i) =>
        vscode.window.createTextEditorDecorationType({
          backgroundColor: new vscode.ThemeColor(`opencsv.rainbow.${i}`),
        })
      );
    }
    return this.types;
  }

  private clear(editor: vscode.TextEditor): void {
    for (const t of this.decorationTypes()) {
      editor.setDecorations(t, []);
    }
  }

  private apply(editor: vscode.TextEditor): void {
    const doc = editor.document;
    const types = this.decorationTypes();
    const perType: vscode.DecorationOptions[][] = types.map(() => []);

    if (doc.lineCount > MAX_DECORATED_LINES) {
      this.output.appendLine(
        `open-csv: rainbow highlighting skipped — ${doc.lineCount} lines > ${MAX_DECORATED_LINES}`
      );
      this.clear(editor);
      return;
    }

    const sample: string[] = [];
    const limit = Math.min(doc.lineCount, MAX_SAMPLE_LINES);
    for (let i = 0; i < limit; i++) {
      sample.push(doc.lineAt(i).text);
    }
    const delim = sniffDelimiter(sample);

    for (let i = 0; i < doc.lineCount; i++) {
      const line = doc.lineAt(i);
      if (line.text.trim() === '') {
        continue;
      }
      const parsed = splitLine(line.text, delim);
      for (let c = 0; c < parsed.fields.length; c++) {
        const start = parsed.starts[c];
        const end = Math.max(parsed.ends[c], start + 1);
        perType[c % types.length].push({
          range: new vscode.Range(i, start, i, end),
        });
      }
    }
    types.forEach((t, i) => editor.setDecorations(t, perType[i]));
  }

  dispose(): void {
    for (const s of this.docs.values()) {
      if (s.timeout) {
        clearTimeout(s.timeout);
      }
    }
    this.docs.clear();
    for (const t of this.types ?? []) {
      t.dispose();
    }
    this.types = undefined;
  }
}
