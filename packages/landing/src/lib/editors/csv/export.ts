import { saveAs } from 'file-saver';
import { serializeCsv, serializeTsv } from '@/lib/editors/csv/csv';
import { getActiveSheet } from '@/lib/editors/csv/workbook';
import { buildXlsx, zipFiles } from '@/lib/editors/csv/xlsx';
import { escapeXml } from '@/lib/editors/csv/xml';
import type { ExportFormat, Grid, Workbook } from '@/lib/editors/csv/types';

const serializeJson = (sheet: { name: string; grid: string[][] }): string =>
  JSON.stringify({ name: sheet.name, rows: sheet.grid }, null, 2);

const serializeHtml = (sheet: { name: string; grid: string[][] }): string =>
  `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>${escapeXml(sheet.name)}</title>
<style>table{border-collapse:collapse}th,td{border:1px solid #9ca3af;padding:4px 8px;font:13px/1.4 ui-monospace,monospace}th{background:#f3f4f6}td[data-col="0"]{font-weight:600;background:#f9fafb}</style>
</head>
<body>
<h1>${escapeXml(sheet.name)}</h1>
<table>
<thead><tr>${sheet.grid[0]?.map((_, i) => `<th>${String.fromCharCode(65 + (i % 26))}</th>`).join('') ?? ''}</tr></thead>
<tbody>
${sheet.grid
  .map(
    (row, r) =>
      `<tr>${row
        .map(
          (cell, c) =>
            `<td data-col="${c}">${c === 0 ? `${r + 1}` : ''}${escapeXml(cell)}</td>`
        )
        .join('')}</tr>`
  )
  .join('\n')}
</tbody>
</table>
</body>
</html>`;

const serializeXml = (sheet: { name: string; grid: string[][] }): string =>
  `<?xml version="1.0" encoding="UTF-8"?>
<spreadsheet>
  <sheet name="${escapeXml(sheet.name)}">
${sheet.grid
  .map(
    (row, r) =>
      `    <row index="${r + 1}">${row
        .map((cell) => `<cell>${escapeXml(cell)}</cell>`)
        .join('')}</row>`
  )
  .join('\n')}
  </sheet>
</spreadsheet>`;

const filenameFor = (name: string, format: ExportFormat): string =>
  `${name.replace(/[^a-z0-9_-]+/gi, '_')}.${format}`;

export const splitGridRows = (
  grid: Grid,
  rowsPerFile: number,
  repeatFirstRow: boolean
): Grid[] => {
  if (!Number.isInteger(rowsPerFile) || rowsPerFile < 1) {
    throw new Error('rows per file must be a positive integer');
  }
  const firstRow = repeatFirstRow ? grid[0] : undefined;
  const dataRows = repeatFirstRow ? grid.slice(1) : grid;
  if (dataRows.length === 0) return firstRow ? [[firstRow]] : [];
  const chunks: Grid[] = [];
  for (let start = 0; start < dataRows.length; start += rowsPerFile) {
    const rows = dataRows.slice(start, start + rowsPerFile);
    chunks.push(firstRow ? [firstRow, ...rows] : rows);
  }
  return chunks;
};

export const downloadSplitCsv = (
  workbook: Workbook,
  rowsPerFile: number,
  repeatFirstRow: boolean
): void => {
  const sheet = getActiveSheet(workbook);
  const chunks = splitGridRows(sheet.grid, rowsPerFile, repeatFirstRow);
  const baseName = sheet.name.replace(/[^a-z0-9_-]+/gi, '_');
  const encoder = new TextEncoder();
  const files = chunks.map((chunk, index) => {
    const part = String(index + 1).padStart(5, '0');
    return {
      name: `${baseName}.part-${part}.csv`,
      data: encoder.encode(serializeCsv(chunk)),
    };
  });
  const bytes = zipFiles(files);
  saveAs(
    new Blob([bytes as unknown as BlobPart], { type: 'application/zip' }),
    `${baseName}-split.zip`
  );
};

export const downloadWorkbook = (
  workbook: Workbook,
  format: ExportFormat
): void => {
  const sheet = getActiveSheet(workbook);
  const filename = filenameFor(sheet.name, format);

  switch (format) {
    case 'csv': {
      saveAs(
        new Blob([serializeCsv(sheet.grid)], {
          type: 'text/csv;charset=utf-8',
        }),
        filename
      );
      break;
    }
    case 'tsv': {
      saveAs(
        new Blob([serializeTsv(sheet.grid)], {
          type: 'text/tab-separated-values;charset=utf-8',
        }),
        filename
      );
      break;
    }
    case 'json': {
      saveAs(
        new Blob([serializeJson(sheet)], {
          type: 'application/json;charset=utf-8',
        }),
        filename
      );
      break;
    }
    case 'html': {
      saveAs(
        new Blob([serializeHtml(sheet)], { type: 'text/html;charset=utf-8' }),
        filename
      );
      break;
    }
    case 'xml': {
      saveAs(
        new Blob([serializeXml(sheet)], {
          type: 'application/xml;charset=utf-8',
        }),
        filename
      );
      break;
    }
    case 'xlsx': {
      const bytes = buildXlsx(sheet);
      saveAs(
        new Blob([bytes as unknown as BlobPart], {
          type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
        }),
        filename
      );
      break;
    }
  }
};
