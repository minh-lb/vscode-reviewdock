import { runDiff } from './rustEngine';
import type { DiffRow } from './types';

export interface GitLabDiscussionPosition {
  provider: 'gitlab';
  oldPath: string;
  newPath: string;
  oldLine?: number;
  newLine?: number;
  baseSha: string;
  startSha: string;
  headSha: string;
}
/** Maps a diff row to a single-line GitLab discussion position using one exact diff version. */
export function mapGitLabDiscussionPosition(input: {
  row: DiffRow;
  oldPath?: string;
  newPath?: string;
  baseSha?: string;
  startSha?: string;
  headSha?: string;
}): GitLabDiscussionPosition | null {
  return runDiff('gitlab', input);
}
