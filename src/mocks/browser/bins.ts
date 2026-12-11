import { handled, unhandled, type BrowserMockResult } from './result';
import { browserClipMatchesBin } from './smartBins';

interface BrowserBin { id: number; parent_id?: number | null; sort_order?: number; smart_rule?: string | null }
interface BrowserClip { is_trashed: number; source: string; bin_ids: number[] }

export function handleBinBrowserMock(command: string, bins: readonly BrowserBin[], clips: readonly BrowserClip[]): BrowserMockResult {
  if (command !== 'get_bins') return unhandled;
  const children = new Map<number | null, BrowserBin[]>();
  for (const bin of bins) {
    const parentId = bin.parent_id ?? null;
    children.set(parentId, [...(children.get(parentId) ?? []), bin]);
  }
  const ordered: BrowserBin[] = [];
  const append = (parentId: number | null) => {
    for (const bin of (children.get(parentId) ?? []).sort((left, right) =>
      (left.sort_order ?? left.id) - (right.sort_order ?? right.id) || left.id - right.id)) {
      ordered.push(bin);
      append(bin.id);
    }
  };
  append(null);
  return handled(ordered.map((bin) => ({
    ...bin,
    clip_count: clips.filter((clip) => clip.is_trashed === 0 && browserClipMatchesBin(clip, bin)).length,
  })));
}
