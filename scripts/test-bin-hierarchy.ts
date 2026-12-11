import assert from 'node:assert/strict';
import type { Bin } from '../src/types.ts';
import { availableBinParents, binDepth, binPath, hasBinHierarchy, orderedBinTree } from '../src/utils/binHierarchy.ts';
import { binSubtreeIds, planBinTreeMove, previewBinTree, requestedBinDepth, visibleBinTree } from '../src/utils/binTreeDrag.ts';
import { parseCollapsedBinIds } from '../src/utils/binTreeCollapseCodec.ts';

const bin = (id: number, name: string, parentId: number | null = null): Bin => ({
  id, name, parent_id: parentId, sort_order: id, icon: '📁', color: 'default', created_at: '',
});
const bins = [
  bin(1, 'Clients'), bin(2, 'Acme', 1), bin(3, 'Logins', 2),
  bin(4, 'Beta', 1), bin(5, 'Other'),
];

assert.equal(binDepth(bins[2], bins), 2);
assert.equal(hasBinHierarchy(bins), true);
assert.equal(hasBinHierarchy([bin(1, 'First'), bin(2, 'Second')]), false);
assert.equal(binPath(bins[2], bins), 'Clients / Acme / Logins');
assert.deepEqual(orderedBinTree(bins, [5, 1, 4, 2, 3]).map(({ id }) => id), [5, 1, 4, 2, 3]);
assert.deepEqual(availableBinParents(bins, bins[1]).map(({ id }) => id), [1, 4, 5]);
assert.deepEqual(availableBinParents(bins, null).map(({ id }) => id), [1, 2, 3, 4, 5]);
assert.deepEqual([...binSubtreeIds(bins, 2)], [2, 3]);
assert.deepEqual(visibleBinTree(bins, new Set([2])).map(({ id }) => id), [1, 2, 4, 5]);
assert.deepEqual(planBinTreeMove(bins, bins, 2, 3, 1), {
  parentId: 5, position: 0, depth: 1, slot: 3,
});
const preview = previewBinTree(bins, 2, { parentId: 5, position: 0, depth: 1, slot: 3 });
assert.deepEqual(preview.map(({ id }) => id), [1, 4, 5, 2, 3]);
assert.equal(preview.find(({ id }) => id === 2)?.parent_id, 5);
assert.equal(bins[1].parent_id, 1);
assert.deepEqual(planBinTreeMove(bins, bins, 5, 1, 1), {
  parentId: 1, position: 0, depth: 1, slot: 1,
});
assert.equal(planBinTreeMove(bins, bins, 1, 1, 8)?.depth, 1);
assert.equal(requestedBinDepth(1, 22, false), 2);
assert.equal(requestedBinDepth(1, -22, true), 2);
assert.deepEqual([...parseCollapsedBinIds('[2,3,2,-1,"4"]')], [2, 3]);

console.log('Bin hierarchy model tests passed.');
