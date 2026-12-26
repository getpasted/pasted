export function parseCollapsedBinIds(value: string | null): Set<number> {
  try {
    const parsed: unknown = JSON.parse(value ?? '[]');
    if (!Array.isArray(parsed) || parsed.length > 2048) return new Set();
    return new Set(parsed.filter((id): id is number => Number.isSafeInteger(id) && id > 0));
  } catch {
    return new Set();
  }
}
