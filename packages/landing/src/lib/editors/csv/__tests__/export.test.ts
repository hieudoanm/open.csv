vi.mock('file-saver', () => ({
  saveAs: vi.fn(),
}));

import { saveAs } from 'file-saver';
import {
  downloadSplitCsv,
  downloadWorkbook,
  splitGridRows,
} from '@/lib/editors/csv/export';
import { createSheet, createWorkbook } from '@/lib/editors/csv/workbook';
import { vi } from 'vitest';

const buildWorkbook = (
  name = 'My Sheet'
): ReturnType<typeof createWorkbook> => {
  const workbook = createWorkbook([createSheet(name, 2, 2)]);
  const sheet = workbook.sheets[0];
  sheet.grid[0][0] = 'a';
  sheet.grid[0][1] = 'b';
  return workbook;
};

describe('downloadWorkbook', () => {
  beforeEach(() => {
    vi.mocked(saveAs, true).mockClear();
  });

  const lastBlob = (): Blob => {
    const call = vi.mocked(saveAs, true).mock.calls[0];
    return call[0] as Blob;
  };

  const readBlob = (blob: Blob): Promise<string> =>
    new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result));
      reader.onerror = () => reject(reader.error);
      reader.readAsText(blob);
    });

  it('splits grids into row-limited chunks with a repeated first row', () => {
    const grid = [
      ['h1', 'h2'],
      ['a1', 'b1'],
      ['a2', 'b2'],
      ['a3', 'b3'],
    ];
    expect(splitGridRows(grid, 2, true)).toEqual([
      [grid[0], grid[1], grid[2]],
      [grid[0], grid[3]],
    ]);
    expect(splitGridRows(grid, 2, false)).toEqual([
      [grid[0], grid[1]],
      [grid[2], grid[3]],
    ]);
    expect(() => splitGridRows(grid, 0, false)).toThrow(/positive integer/);
  });

  it('exports split CSV chunks as one ZIP archive', () => {
    const workbook = createWorkbook([createSheet('Big Sheet', 4, 1)]);
    downloadSplitCsv(workbook, 2, true);
    expect(vi.mocked(saveAs, true).mock.calls[0][1]).toBe(
      'Big_Sheet-split.zip'
    );
    expect(lastBlob().type).toBe('application/zip');
  });

  it('exports CSV', async () => {
    downloadWorkbook(buildWorkbook(), 'csv');
    const [, filename] = vi.mocked(saveAs, true).mock.calls[0];
    expect(filename).toBe('My_Sheet.csv');
    expect(lastBlob().type).toBe('text/csv;charset=utf-8');
    await expect(readBlob(lastBlob())).resolves.toBe('a,b\r\n,');
  });

  it('exports TSV', async () => {
    downloadWorkbook(buildWorkbook(), 'tsv');
    expect(vi.mocked(saveAs, true).mock.calls[0][1]).toBe('My_Sheet.tsv');
    expect(lastBlob().type).toBe('text/tab-separated-values;charset=utf-8');
    await expect(readBlob(lastBlob())).resolves.toBe('a\tb\r\n\t');
  });

  it('exports JSON', async () => {
    downloadWorkbook(buildWorkbook(), 'json');
    expect(vi.mocked(saveAs, true).mock.calls[0][1]).toBe('My_Sheet.json');
    expect(lastBlob().type).toBe('application/json;charset=utf-8');
    const parsed = JSON.parse(await readBlob(lastBlob())) as {
      name: string;
      rows: string[][];
    };
    expect(parsed.name).toBe('My Sheet');
    expect(parsed.rows[0]).toEqual(['a', 'b']);
  });

  it('exports HTML', async () => {
    downloadWorkbook(buildWorkbook(), 'html');
    expect(vi.mocked(saveAs, true).mock.calls[0][1]).toBe('My_Sheet.html');
    expect(lastBlob().type).toBe('text/html;charset=utf-8');
    const html = await readBlob(lastBlob());
    expect(html).toContain('<table>');
    expect(html).toContain('My Sheet');
    expect(html).toContain('<td data-col="0">1a</td>');
    expect(html).toContain('<td data-col="1">b</td>');
  });

  it('exports XML', async () => {
    downloadWorkbook(buildWorkbook(), 'xml');
    expect(vi.mocked(saveAs, true).mock.calls[0][1]).toBe('My_Sheet.xml');
    expect(lastBlob().type).toBe('application/xml;charset=utf-8');
    const xml = await readBlob(lastBlob());
    expect(xml).toContain('<spreadsheet>');
    expect(xml).toContain('<sheet name="My Sheet">');
    expect(xml).toContain('<cell>a</cell>');
  });

  it('exports XLSX as a ZIP blob', () => {
    downloadWorkbook(buildWorkbook(), 'xlsx');
    expect(vi.mocked(saveAs, true).mock.calls[0][1]).toBe('My_Sheet.xlsx');
    expect(lastBlob().type).toBe(
      'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
    );
  });

  it('escapes special characters in exported markup', async () => {
    const workbook = buildWorkbook('A & B');
    workbook.sheets[0].grid[0][0] = 'x<y>';
    downloadWorkbook(workbook, 'html');
    const html = await readBlob(lastBlob());
    expect(html).toContain('x&lt;y&gt;');
    expect(html).not.toContain('<td>a<');
  });

  it('sanitizes the sheet name for the filename', () => {
    downloadWorkbook(buildWorkbook('My/Sneaky:Name!'), 'csv');
    expect(vi.mocked(saveAs, true).mock.calls[0][1]).toBe(
      'My_Sneaky_Name_.csv'
    );
  });

  it('exports HTML for an empty sheet', async () => {
    const workbook = createWorkbook([createSheet('Empty', 0, 2)]);
    downloadWorkbook(workbook, 'html');
    const html = await readBlob(lastBlob());
    expect(html).toContain('<thead><tr></tr></thead>');
    expect(html).toContain('<h1>Empty</h1>');
  });
});
