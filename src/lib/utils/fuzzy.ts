/**
 * Simple fuzzy matching - checks if all characters of the query
 * appear in the target string in order
 */
export function fuzzyMatch(query: string, target: string): boolean {
  const q = query.toLowerCase();
  const t = target.toLowerCase();

  if (q.length === 0) return true;
  if (q.length > t.length) return false;

  let qi = 0;
  for (let ti = 0; ti < t.length && qi < q.length; ti++) {
    if (t[ti] === q[qi]) qi++;
  }
  return qi === q.length;
}

/**
 * Fuzzy match with score - higher score means better match
 */
export function fuzzyScore(query: string, target: string): number {
  const q = query.toLowerCase();
  const t = target.toLowerCase();

  if (q.length === 0) return 1;
  if (q.length > t.length) return 0;

  let score = 0;
  let qi = 0;
  let lastMatchIndex = -1;

  for (let ti = 0; ti < t.length && qi < q.length; ti++) {
    if (t[ti] === q[qi]) {
      score += 1;
      // Bonus for consecutive matches
      if (lastMatchIndex === ti - 1) score += 2;
      // Bonus for matching at word boundaries
      if (ti === 0 || t[ti - 1] === ' ' || t[ti - 1] === '_') score += 3;
      lastMatchIndex = ti;
      qi++;
    }
  }

  return qi === q.length ? score : 0;
}

/**
 * Truncate text with ellipsis
 */
export function truncate(text: string, maxLen: number): string {
  if (text.length <= maxLen) return text;
  return text.slice(0, maxLen - 1) + '…';
}

/**
 * Get a preview/snippet of text content
 */
export function contentPreview(text: string | null, maxLen = 80): string {
  if (!text) return '';
  const firstLine = text.split('\n')[0];
  return truncate(firstLine, maxLen);
}

/**
 * Format date string for display
 */
export function formatDate(dateStr: string): string {
  try {
    const date = new Date(dateStr.replace(' ', 'T'));
    const now = new Date();
    const diffMs = now.getTime() - date.getTime();
    const diffMins = Math.floor(diffMs / 60000);
    const diffHours = Math.floor(diffMs / 3600000);

    if (diffMins < 1) return '刚刚';
    if (diffMins < 60) return `${diffMins}分钟前`;
    if (diffHours < 24) return `${diffHours}小时前`;

    return date.toLocaleDateString('zh-CN', {
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit',
    });
  } catch {
    return dateStr;
  }
}

/**
 * Get content type badge color
 */
export function typeBadge(type: string): string {
  switch (type) {
    case 'url': return 'badge-info';
    case 'filepath': return 'badge-warning';
    case 'image': return 'badge-success';
    default: return 'badge-ghost';
  }
}

/**
 * Get content type icon
 */
export function typeIcon(type: string): string {
  switch (type) {
    case 'url': return 'url';
    case 'filepath': return 'file';
    case 'image': return 'image';
    default: return 'text';
  }
}
