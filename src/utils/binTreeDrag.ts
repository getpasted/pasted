import type { Bin } from '../types';
import { binDepth, orderedBinTree } from './binHierarchy.ts';

export interface BinTreeMove {
  parentId: number | null;
  position: number;
  depth: number;
  slot: number;
}

export function requestedBinDepth(originalDepth: number, horizontalMovement: number, rtl: boolean): number {
  return originalDepth + Math.round((rtl ? -horizontalMovement : horizontalMovement) / 20);
}

export function binSubtreeIds(bins: Bin[], id: number): Set<number> {
  const ids = new Set([id]);
  for (let size = 0; size !== ids.size;) {
    size = ids.size;
    for (const bin of bins) {
      if (bin.parent_id != null && ids.has(bin.parent_id)) ids.add(bin.id);
    }
  }
  return ids;
}

export function visibleBinTree(bins: Bin[], collapsed: ReadonlySet<number>): Bin[] {
  const hidden = new Set<number>();
  return bins.filter((bin) => {
    if (bin.parent_id != null && (hidden.has(bin.parent_id) || collapsed.has(bin.parent_id))) {
      hidden.add(bin.id);
      return false;
    }
    return true;
  });
}

export function planBinTreeMove(
  bins: Bin[], visible: Bin[], draggedId: number, slot: number, requestedDepth: number,
): BinTreeMove | null {
  const dragged = bins.find((bin) => bin.id === draggedId);
  if (!dragged) return null;
  const subtree = binSubtreeIds(bins, draggedId);
  const remaining = visible.filter((bin) => !subtree.has(bin.id));
  if (slot < 0 || slot > remaining.length) return null;
  const previous = remaining[slot - 1];
  const next = remaining[slot];
  const originalDepth = binDepth(dragged, bins);
  const subtreeHeight = Math.max(0, ...bins.filter((bin) => subtree.has(bin.id))
    .map((bin) => binDepth(bin, bins) - originalDepth));
  const minimumDepth = next ? binDepth(next, bins) : 0;
  const maximumDepth = Math.min(previous ? binDepth(previous, bins) + 1 : 0, 7 - subtreeHeight);
  if (minimumDepth > maximumDepth) return null;
  const depth = Math.max(minimumDepth, Math.min(maximumDepth, requestedDepth));
  const parentId = depth === 0 ? null : [...remaining.slice(0, slot)].reverse()
    .find((bin) => binDepth(bin, bins) === depth - 1)?.id ?? null;
  if (depth > 0 && parentId === null) return null;
  const siblings = bins.filter((bin) => !subtree.has(bin.id) && (bin.parent_id ?? null) === parentId);
  const nextSibling = next?.parent_id === parentId && binDepth(next, bins) === depth ? next : null;
  const position = nextSibling ? siblings.findIndex((bin) => bin.id === nextSibling.id) : siblings.length;
  const currentPosition = bins.filter((bin) => (bin.parent_id ?? null) === (dragged.parent_id ?? null))
    .findIndex((bin) => bin.id === draggedId);
  if (parentId === (dragged.parent_id ?? null) && position === currentPosition) return null;
  return { parentId, position, depth, slot };
}

export function previewBinTree(bins: Bin[], draggedId: number, move: BinTreeMove): Bin[] {
  const preview = bins.map((bin) => ({ ...bin }));
  const dragged = preview.find((bin) => bin.id === draggedId);
  if (!dragged) return bins;
  const originalParent = dragged.parent_id ?? null;
  dragged.parent_id = move.parentId;
  const assignOrder = (ids: number[]) => {
    for (const [index, id] of ids.entries()) {
      const bin = preview.find((entry) => entry.id === id);
      if (bin) bin.sort_order = index;
    }
  };
  if (originalParent !== move.parentId) {
    assignOrder(bins.filter((bin) => bin.id !== draggedId
      && (bin.parent_id ?? null) === originalParent).map((bin) => bin.id));
  }
  const destination = bins.filter((bin) => bin.id !== draggedId
    && (bin.parent_id ?? null) === move.parentId).map((bin) => bin.id);
  destination.splice(move.position, 0, draggedId);
  assignOrder(destination);
  return orderedBinTree(preview);
}
