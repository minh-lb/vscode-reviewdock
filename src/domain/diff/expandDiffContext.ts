import type { DiffFile } from '../models';
import { runDiff } from './rustEngine';
import type { ParsedDiff } from './types';

export function expandDiffContext(
  file: DiffFile,
  oldContent: string | undefined,
  newContent: string | undefined,
): ParsedDiff {
  return runDiff('expand', { file, oldContent, newContent });
}
