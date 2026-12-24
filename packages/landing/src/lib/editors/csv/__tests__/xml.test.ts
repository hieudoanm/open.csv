import { escapeXml, parseXmlToGrid } from '@/lib/editors/csv/xml';

describe('escapeXml', () => {
  it('escapes XML-sensitive characters', () => {
    expect(escapeXml('a<&>\"')).toBe('a&lt;&amp;&gt;&quot;');
  });
});

describe('parseXmlToGrid', () => {
  it('parses object-shaped repeated rows with a header', () => {
    expect(
      parseXmlToGrid(
        '<data><row><name>Alice</name><age>30</age></row><row><name>Bob</name><age>25</age></row></data>'
      )
    ).toEqual([
      ['name', 'age'],
      ['Alice', '30'],
      ['Bob', '25'],
    ]);
  });

  it('parses positional spreadsheet rows without adding a header', () => {
    expect(
      parseXmlToGrid(
        '<spreadsheet><sheet><row><cell>h1</cell><cell>h2</cell></row><row><cell>a</cell><cell>b</cell></row></sheet></spreadsheet>'
      )
    ).toEqual([
      ['h1', 'h2'],
      ['a', 'b'],
    ]);
  });

  it('decodes entities and unions sparse columns', () => {
    expect(
      parseXmlToGrid(
        '<data><row><name>A &amp; B</name></row><row><name>C</name><extra>x</extra></row></data>'
      )
    ).toEqual([
      ['name', 'extra'],
      ['A & B', ''],
      ['C', 'x'],
    ]);
  });

  it('rejects malformed or rowless XML', () => {
    expect(() => parseXmlToGrid('<data>')).toThrow();
    expect(() => parseXmlToGrid('<data />')).toThrow();
  });
});
