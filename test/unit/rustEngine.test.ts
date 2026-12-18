import { describe, expect, it } from 'vitest';
import { runDiff } from '../../src/domain/diff/rustEngine';

// Exercise the generated WASM boundary, not a JS fallback or a mocked Rust runtime.
describe('Rust diff engine', () => {
  it('preserves Unicode, filenames, provider positions and missing fields through WASM', () => {
    expect(
      runDiff('parse', {
        path: 'thư-mục/a.ts',
        previousPath: 'old.ts',
        change: 'renamed',
        patch: '@@ -7 +7 @@\n-old\n+mới 🦀\n',
      }),
    ).toEqual({
      path: 'thư-mục/a.ts',
      previousPath: 'old.ts',
      change: 'renamed',
      status: 'available',
      rows: [
        { kind: 'hunk-header', text: '@@ -7 +7 @@', hunkIndex: 0, commentable: false },
        { kind: 'removed', text: 'old', oldLine: 7, hunkIndex: 0, commentable: true },
        { kind: 'added', text: 'mới 🦀', newLine: 7, hunkIndex: 0, commentable: true },
      ],
    });
  });

  it('rejects an unsupported line anchor rather than guessing', () => {
    expect(
      runDiff('github', {
        row: { kind: 'added', newLine: 1.5, commentable: true, hunkIndex: 0, text: '' },
        path: 'example.ts',
        commitSha: 'fixture',
      }),
    ).toBeNull();
  });
});

it('serializes a line-dense expanded diff without losing its context or anchor', () => {
  const unchanged = '\n'.repeat(49_999);
  const result = runDiff<import('../../src/domain/diff').ParsedDiff>('expand', {
    file: {
      path: 'lines.txt',
      change: 'modified',
      patch: '@@ -50000 +50000 @@\n-before\n+after\n',
    },
    oldContent: unchanged + 'before\n',
    newContent: unchanged + 'after\n',
  });
  expect(result.status).toBe('available');
  expect(result.rows).toHaveLength(50_002);
  expect(result.rows[0]).toMatchObject({ source: 'full-file', oldLine: 1, newLine: 1 });
  expect(result.rows.at(-1)).toMatchObject({ newLine: 50_000, text: 'after' });
});
