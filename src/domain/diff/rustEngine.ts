import bytes from './generated/bytes.js';
import { initSync, run_diff } from './generated/reviewdock_diff.js';

let ready = false;

export function runDiff<T>(operation: 'parse' | 'expand' | 'github' | 'gitlab', input: unknown): T {
  if (!ready) {
    initSync({ module: Uint8Array.from(atob(bytes), (byte) => byte.charCodeAt(0)) });
    ready = true;
  }
  return JSON.parse(run_diff(operation, JSON.stringify(input))) as T;
}
