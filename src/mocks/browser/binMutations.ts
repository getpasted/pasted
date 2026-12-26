import type { MockBin } from './models';
import { handled, unhandled, type BrowserMockResult } from './result';

export function handleBinMutationsBrowserMock(
  command: string, args: Record<string, unknown> | undefined, bins: MockBin[],
): BrowserMockResult {
  switch (command) {
    case 'create_bin': {
      const id = Math.max(0, ...bins.map((bin) => bin.id)) + 1;
      const parentId = typeof args?.parentId === 'number' ? args.parentId : null;
      const created = {
        id,
        parent_id: parentId,
        sort_order: Math.max(-1, ...bins.filter((bin) => (bin.parent_id ?? null) === parentId)
          .map((bin) => bin.sort_order ?? bin.id)) + 1,
        name: typeof args?.name === 'string' ? args.name : 'Untitled Bin',
        icon: typeof args?.icon === 'string' ? args.icon : '📂',
        color: typeof args?.color === 'string' ? args.color : 'default',
        smart_rule: typeof args?.smartRule === 'string' ? args.smartRule : null,
        bin_type: 'category',
        protect_clips: false,
        conceal_clips: false,
      };
      bins.push(created);
      return handled(created);
    }
    case 'update_bin': {
      const input = args?.input as Record<string, unknown> | undefined;
      const bin = bins.find((item) => item.id === Number(args?.id));
      if (bin) {
        if (typeof input?.name === 'string') bin.name = input.name;
        if (typeof input?.icon === 'string') bin.icon = input.icon;
        if (typeof input?.color === 'string') bin.color = input.color;
        bin.smart_rule = typeof input?.smartRule === 'string' ? input.smartRule : null;
        const parentId = typeof input?.parentId === 'number' ? input.parentId : null;
        if ((bin.parent_id ?? null) !== parentId) {
          bin.parent_id = parentId;
          bin.sort_order = Math.max(-1, ...bins.filter((candidate) => (candidate.parent_id ?? null) === parentId)
            .map((candidate) => candidate.sort_order ?? candidate.id)) + 1;
        }
      }
      return handled(null);
    }
    case 'reorder_bin_siblings': {
      const orderedIds = Array.isArray(args?.orderedIds) ? args.orderedIds.map(Number) : [];
      for (const [position, id] of orderedIds.entries()) {
        const bin = bins.find((candidate) => candidate.id === id);
        if (bin) bin.sort_order = position;
      }
      return handled(null);
    }
    case 'move_bin_subtree': {
      const bin = bins.find((item) => item.id === Number(args?.id));
      if (!bin) return handled(null);
      const parentId = typeof args?.parentId === 'number' ? args.parentId : null;
      const previousParent = bin.parent_id ?? null;
      const siblings = bins.filter((item) => item.id !== bin.id && (item.parent_id ?? null) === parentId)
        .sort((left, right) => (left.sort_order ?? left.id) - (right.sort_order ?? right.id) || left.id - right.id);
      siblings.splice(Number(args?.position), 0, bin);
      bin.parent_id = parentId;
      siblings.forEach((item, index) => { item.sort_order = index; });
      if (previousParent !== parentId) {
        bins.filter((item) => (item.parent_id ?? null) === previousParent)
          .sort((left, right) => (left.sort_order ?? left.id) - (right.sort_order ?? right.id) || left.id - right.id)
          .forEach((item, index) => { item.sort_order = index; });
      }
      return handled(null);
    }
    default:
      return unhandled;
  }
}
