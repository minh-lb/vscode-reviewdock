import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const manifest = resolve(root, 'rust/diff-core/Cargo.toml');
const target = resolve(root, process.env.CARGO_TARGET_DIR || 'rust/diff-core/target');
const out = resolve(root, 'src/domain/diff/generated');

export function buildRust() {
  execFileSync(
    'cargo',
    [
      'build',
      '--locked',
      '--release',
      '--target',
      'wasm32-unknown-unknown',
      '--target-dir',
      target,
      '--manifest-path',
      manifest,
    ],
    { cwd: root, stdio: 'inherit' },
  );
  mkdirSync(out, { recursive: true });
  execFileSync(
    'wasm-bindgen',
    [
      '--target',
      'web',
      '--omit-default-module-path',
      '--out-dir',
      out,
      resolve(target, 'wasm32-unknown-unknown/release/reviewdock_diff.wasm'),
    ],
    { cwd: root, stdio: 'inherit' },
  );
  const wasm = readFileSync(resolve(out, 'reviewdock_diff_bg.wasm'));
  // Embed the same artifact in both bundles; the webview needs no fetch
  // permission and the VSIX remains platform independent.
  writeFileSync(
    resolve(out, 'bytes.js'),
    `export default ${JSON.stringify(wasm.toString('base64'))};\n`,
  );
  writeFileSync(
    resolve(out, 'bytes.d.ts'),
    'declare const bytes: string;\nexport default bytes;\n',
  );
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) buildRust();
