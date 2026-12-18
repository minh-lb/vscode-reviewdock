import type { DiffFile } from '../models';
import { runDiff } from './rustEngine';
import type { ParsedDiff } from './types';

export function parseUnifiedDiff(file: DiffFile): ParsedDiff {
  return runDiff('parse', file);
}
