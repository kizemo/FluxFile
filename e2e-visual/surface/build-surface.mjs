import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(fileURLToPath(new URL('../..', import.meta.url)));
const require = createRequire(path.join(ROOT, 'package.json'));
const esbuild = require('esbuild');

const outFile = path.join(ROOT, 'e2e-visual', 'surface', 'dist', 'bundle.js');

try {
  esbuild.buildSync({
    entryPoints: [path.join(ROOT, 'e2e-visual', 'surface', 'main.js')],
    bundle: true,
    format: 'iife',
    outfile: outFile,
    loader: {
      '.png': 'file',
      '.svg': 'file',
      '.woff': 'file',
      '.woff2': 'file',
      '.ttf': 'file',
    },
    assetNames: 'assets/[name]',
    logLevel: 'silent',
  });
}
catch (err) {
  console.error('SURFACE_BUILD_FAIL', err && err.message ? err.message : err);
  process.exit(1);
}

console.log('SURFACE_BUILD_OK bytes=' + fs.statSync(outFile).size);
