export const escapeXml = (value: string): string =>
  value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;');

import type { Grid } from '@/lib/editors/csv/types';

type XmlField = { name: string; value: string };

const elementChildren = (element: Element): Element[] =>
  Array.from(element.children);

const repeatedRows = (children: Element[]): Element[] => {
  if (children.length === 0) return [];
  const counts = new Map<string, number>();
  children.forEach((child) => {
    counts.set(child.tagName, (counts.get(child.tagName) ?? 0) + 1);
  });
  const [name, count] = Array.from(counts.entries()).sort(
    (a, b) => b[1] - a[1]
  )[0];
  if (count !== children.length && count < 2) return [];
  return children.filter((child) => child.tagName === name);
};

const tableRows = (root: Element): Element[] => {
  const direct = elementChildren(root);
  if (direct.length === 1) {
    const nested = repeatedRows(elementChildren(direct[0]));
    if (nested.length > 0) return nested;
  }
  const rows = repeatedRows(direct);
  if (rows.length > 0) return rows;
  return direct.length > 0 ? [root] : [];
};

const rowFields = (row: Element): XmlField[] => {
  const children = elementChildren(row);
  if (children.length === 0) {
    return [{ name: 'value', value: row.textContent ?? '' }];
  }
  return children.map((child) => ({
    name: child.tagName,
    value: child.textContent ?? '',
  }));
};

/** Parse repeated-row XML into a grid. Object-shaped row children become a
 * header; positional `<cell>` rows round-trip without a synthetic header. */
export const parseXmlToGrid = (xml: string): Grid => {
  const document = new DOMParser().parseFromString(xml, 'application/xml');
  if (document.getElementsByTagName('parsererror').length > 0) {
    throw new Error('Invalid XML document');
  }
  const root = document.documentElement;
  if (!root) throw new Error('XML document has no root element');
  const rows = tableRows(root);
  if (rows.length === 0) throw new Error('XML document has no repeated rows');

  const fields = rows.map(rowFields);
  const uniquePerRow = fields.every((row) => {
    const names = new Set<string>();
    return row.every(({ name }) => {
      if (names.has(name)) return false;
      names.add(name);
      return true;
    });
  });
  const uniformCellName =
    fields.length > 0 &&
    fields.every((row) => row.every(({ name }) => name === 'cell'));
  const objectShaped = uniquePerRow && !uniformCellName;

  if (!objectShaped) {
    return fields.map((row) => row.map(({ value }) => value));
  }

  const columns: string[] = [];
  fields.forEach((row) => {
    row.forEach(({ name }) => {
      if (!columns.includes(name)) columns.push(name);
    });
  });
  return [
    columns,
    ...fields.map((row) =>
      columns.map(
        (column) => row.find(({ name }) => name === column)?.value ?? ''
      )
    ),
  ];
};
