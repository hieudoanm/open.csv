// Bundle the extension to a single CJS file — the extension host has no
// bundler at runtime. No wasm/assets to copy for OpenCSV.

import { build } from 'esbuild';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

await build({
  entryPoints: [path.join(root, 'src/extension.ts')],
  bundle: true,
  platform: 'node',
  format: 'cjs',
  target: 'node22',
  external: ['vscode'],
  outfile: path.join(root, 'dist/extension.js'),
  sourcemap: true,
  logLevel: 'warning',
});
console.log('built dist/extension.js');
