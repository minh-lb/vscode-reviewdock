import { runDiff } from './rustEngine';
import type { DiffRow } from './types';

export interface GitHubReviewLine {
  provider: 'github';
  path: string;
  line: number;
  side: 'LEFT' | 'RIGHT';
  commitSha: string;
}
/** Maps only rows supported by GitHub's single-line review-comment API. */
export function mapGitHubReviewLine(input: {
  row: DiffRow;
  path?: string;
  commitSha?: string;
}): GitHubReviewLine | null {
  return runDiff('github', input);
}
