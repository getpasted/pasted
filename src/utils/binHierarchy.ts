import type { Bin } from '../types';

export function hasBinHierarchy(bins: Bin[]): boolean {
  return bins.some((bin) => bin.parent_id != null);
}

export function binDepth(bin: Bin, bins: Bin[]): number {
  const byId = new Map(bins.map((entry) => [entry.id, entry]));
  let depth = 0;
  let parentId = bin.parent_id;
  while (parentId != null && byId.has(parentId) && depth < 8) {
    depth += 1;
    parentId = byId.get(parentId)?.parent_id;
  }
  return depth;
}

export function binPath(bin: Bin, bins: Bin[]): string {
  const byId = new Map(bins.map((entry) => [entry.id, entry]));
  const names = [bin.name];
  let parentId = bin.parent_id;
  while (parentId != null && byId.has(parentId) && names.length < 8) {
    const parent = byId.get(parentId)!;
    names.unshift(parent.name);
    parentId = parent.parent_id;
  }
  return names.join(' / ');
}

export function availableBinParents(bins: Bin[], editingBin: Bin | null | undefined): Bin[] {
  const excluded = new Set<number>();
  if (editingBin) {
    excluded.add(editingBin.id);
    let changed = true;
    while (changed) {
      changed = false;
      for (const bin of bins) {
        if (bin.parent_id != null && excluded.has(bin.parent_id) && !excluded.has(bin.id)) {
          excluded.add(bin.id);
          changed = true;
        }
      }
    }
  }
  const subtreeHeight = editingBin
    ? Math.max(0, ...bins.filter((bin) => excluded.has(bin.id)).map((bin) => binDepth(bin, bins) - binDepth(editingBin, bins)))
    : 0;
  return bins.filter((bin) => !excluded.has(bin.id) && binDepth(bin, bins) + subtreeHeight < 7);
}

export function orderedBinTree(bins: Bin[], preferredOrder: number[] = []): Bin[] {
  const positions = new Map(preferredOrder.map((id, index) => [id, index]));
  const children = new Map<number | null, Bin[]>();
  for (const bin of bins) {
    const parentId = bin.parent_id ?? null;
    children.set(parentId, [...(children.get(parentId) ?? []), bin]);
  }
  for (const siblings of children.values()) {
    siblings.sort((left, right) => {
      const leftOrder = positions.get(left.id);
      const rightOrder = positions.get(right.id);
      if (leftOrder !== undefined || rightOrder !== undefined) {
        if (leftOrder === undefined) return 1;
        if (rightOrder === undefined) return -1;
        return leftOrder - rightOrder;
      }
      return (left.sort_order ?? left.id) - (right.sort_order ?? right.id) || left.id - right.id;
    });
  }
  const ordered: Bin[] = [];
  const append = (parentId: number | null) => {
    for (const bin of children.get(parentId) ?? []) {
      ordered.push(bin);
      append(bin.id);
    }
  };
  append(null);
  return ordered;
}
