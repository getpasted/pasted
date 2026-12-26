import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { Bin } from '../types';
import { binsApi } from '../api/bins';
import { scheduleBackupClientStatePersistence } from '../utils/backupClientState';
import { orderedBinTree } from '../utils/binHierarchy';
import { readCollapsedBinIds, saveCollapsedBinIds } from '../utils/binTreeCollapse';
import { previewBinTree, visibleBinTree } from '../utils/binTreeDrag';
import { useSidebarBinTreeDrag } from './useSidebarBinTreeDrag';

const BIN_ORDER_KEY = 'pasted_bin_order';

function readBinOrder() {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(BIN_ORDER_KEY) || '[]');
    if (!Array.isArray(parsed)) return [];
    return Array.from(new Set(parsed.filter((id): id is number => Number.isInteger(id) && id > 0)));
  } catch {
    return [];
  }
}

export function useSidebarBinOrder(bins: Bin[], isClipDragging: boolean, onRefreshBins?: () => void | Promise<void>) {
  const [legacyOrder, setLegacyOrder] = useState<number[]>(readBinOrder);
  const [collapsedIds, setCollapsedIds] = useState(readCollapsedBinIds);
  const binListRef = useRef<HTMLElement>(null);
  const migrationStarted = useRef(false);
  const sortedBins = useMemo(() => orderedBinTree(bins, legacyOrder), [bins, legacyOrder]);
  const visibleBins = useMemo(() => visibleBinTree(sortedBins, collapsedIds), [sortedBins, collapsedIds]);

  useEffect(() => {
    if (migrationStarted.current || bins.length === 0) return;
    try {
      if (!localStorage.getItem(BIN_ORDER_KEY)) return;
    } catch {
      return;
    }
    migrationStarted.current = true;
    const ordered = orderedBinTree(bins, readBinOrder());
    const parents = new Set(ordered.map((bin) => bin.parent_id ?? null));
    Promise.all([...parents].map((parentId) => binsApi.reorderSiblings(
      parentId,
      ordered.filter((bin) => (bin.parent_id ?? null) === parentId).map((bin) => bin.id),
    ))).then(() => {
      localStorage.removeItem(BIN_ORDER_KEY);
      scheduleBackupClientStatePersistence();
      onRefreshBins?.();
      setLegacyOrder([]);
    }).catch(console.error);
  }, [bins, onRefreshBins]);

  useEffect(() => {
    if (bins.length === 0) return;
    const current = new Set(bins.map((bin) => bin.id));
    if ([...collapsedIds].every((id) => current.has(id))) return;
    const next = new Set([...collapsedIds].filter((id) => current.has(id)));
    setCollapsedIds(next);
    saveCollapsedBinIds(next);
  }, [bins, collapsedIds]);

  const toggleBinCollapsed = useCallback((id: number) => {
    setCollapsedIds((previous) => {
      const next = new Set(previous);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      saveCollapsedBinIds(next);
      return next;
    });
  }, []);
  const expandParent = useCallback((id: number) => {
    setCollapsedIds((previous) => {
      if (!previous.has(id)) return previous;
      const next = new Set(previous);
      next.delete(id);
      saveCollapsedBinIds(next);
      return next;
    });
  }, []);

  const drag = useSidebarBinTreeDrag(
    sortedBins, visibleBins, binListRef, isClipDragging, onRefreshBins, expandParent,
  );
  const renderedBins = useMemo(() => drag.draggedBinId !== null && drag.dropPreview
    ? previewBinTree(sortedBins, drag.draggedBinId, drag.dropPreview) : sortedBins,
  [sortedBins, drag.draggedBinId, drag.dropPreview]);
  const renderedVisibleBins = useMemo(() => {
    if (drag.dropPreview?.parentId === null || drag.dropPreview?.parentId === undefined
      || !collapsedIds.has(drag.dropPreview.parentId)) return visibleBinTree(renderedBins, collapsedIds);
    const expanded = new Set(collapsedIds);
    expanded.delete(drag.dropPreview.parentId);
    return visibleBinTree(renderedBins, expanded);
  }, [renderedBins, collapsedIds, drag.dropPreview]);
  return {
    sortedBins, visibleBins, renderedBins, renderedVisibleBins, collapsedIds,
    binListRef, toggleBinCollapsed,
    ...drag,
  };
}
