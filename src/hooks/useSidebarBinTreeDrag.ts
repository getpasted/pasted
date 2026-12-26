import { useCallback, useEffect, useRef, useState, type PointerEvent as ReactPointerEvent, type RefObject } from 'react';
import { binsApi } from '../api/bins';
import type { Bin } from '../types';
import { binDepth } from '../utils/binHierarchy';
import { binSubtreeIds, planBinTreeMove, requestedBinDepth, type BinTreeMove } from '../utils/binTreeDrag';

export type BinTreeDropPreview = BinTreeMove;

interface LayoutRow {
  top: number;
  height: number;
}

interface Gesture {
  id: number;
  pointerId: number;
  startX: number;
  startY: number;
  active: boolean;
  layout?: { rows: LayoutRow[]; scroll: HTMLElement | null; scrollTop: number };
}

export function useSidebarBinTreeDrag(
  bins: Bin[], visibleBins: Bin[], containerRef: RefObject<HTMLElement | null>,
  disabled: boolean, onRefreshBins?: () => void | Promise<void>, onExpandParent?: (id: number) => void,
) {
  const [draggedBinId, setDraggedBinId] = useState<number | null>(null);
  const [draggedIds, setDraggedIds] = useState<ReadonlySet<number>>(new Set());
  const [dropPreview, setDropPreview] = useState<BinTreeDropPreview | null>(null);
  const gestureRef = useRef<Gesture | null>(null);
  const previewRef = useRef<BinTreeDropPreview | null>(null);
  const removeListenersRef = useRef<(() => void) | null>(null);
  const suppressClickRef = useRef(false);
  const pendingRef = useRef(false);
  const binsRef = useRef(bins);
  const visibleRef = useRef(visibleBins);
  binsRef.current = bins;
  visibleRef.current = visibleBins;

  const clear = useCallback(() => {
    gestureRef.current = null;
    previewRef.current = null;
    removeListenersRef.current?.();
    setDraggedBinId(null);
    setDraggedIds(new Set());
    setDropPreview(null);
    document.documentElement.classList.remove('is-stable-reordering');
  }, []);

  const startBinDrag = useCallback((id: number, event: ReactPointerEvent<HTMLElement>) => {
    if (disabled || pendingRef.current || event.button !== 0) return;
    clear();
    const gesture: Gesture = {
      id, pointerId: event.pointerId, startX: event.clientX, startY: event.clientY, active: false,
    };
    gestureRef.current = gesture;

    const removeListeners = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onEnd);
      window.removeEventListener('pointercancel', onCancel);
      window.removeEventListener('keydown', onKeyDown);
      removeListenersRef.current = null;
    };
    const onMove = (pointer: PointerEvent) => {
      if (gestureRef.current !== gesture || pointer.pointerId !== gesture.pointerId) return;
      if (!gesture.active && Math.hypot(pointer.clientX - gesture.startX, pointer.clientY - gesture.startY) >= 6) {
        gesture.active = true;
        const subtree = binSubtreeIds(binsRef.current, id);
        const scroll = containerRef.current?.closest<HTMLElement>('.sidebar-scroll-container') ?? null;
        gesture.layout = {
          rows: Array.from(containerRef.current?.querySelectorAll<HTMLElement>('[data-bin-tree-id]') ?? [])
            .filter((row) => !subtree.has(Number(row.dataset.binTreeId)))
            .map((row) => {
              const rect = row.getBoundingClientRect();
              return { top: rect.top, height: rect.height };
            }),
          scroll,
          scrollTop: scroll?.scrollTop ?? 0,
        };
        setDraggedBinId(id);
        setDraggedIds(subtree);
        document.documentElement.classList.add('is-stable-reordering');
      }
      if (!gesture.active) return;
      pointer.preventDefault();
      const container = containerRef.current;
      if (!container) return;
      const scroll = gesture.layout?.scroll ?? null;
      if (scroll) {
        const bounds = scroll.getBoundingClientRect();
        if (pointer.clientY < bounds.top + 24) scroll.scrollTop -= 12;
        if (pointer.clientY > bounds.bottom - 24) scroll.scrollTop += 12;
      }
      const scrollShift = (scroll?.scrollTop ?? 0) - (gesture.layout?.scrollTop ?? 0);
      const rows = (gesture.layout?.rows ?? []).map((row) => ({
        top: row.top - scrollShift, height: row.height,
      }));
      const nextIndex = rows.findIndex((rect) => pointer.clientY < rect.top + rect.height / 2);
      const slot = nextIndex < 0 ? rows.length : nextIndex;
      const requestedDepth = requestedBinDepth(
        binDepth(binsRef.current.find((bin) => bin.id === id)!, binsRef.current),
        pointer.clientX - gesture.startX,
        document.documentElement.dir === 'rtl',
      );
      const plan = planBinTreeMove(binsRef.current, visibleRef.current, id, slot, requestedDepth);
      previewRef.current = plan;
      setDropPreview(plan);
    };
    const onEnd = (pointer: PointerEvent) => {
      if (gestureRef.current !== gesture || pointer.pointerId !== gesture.pointerId) return;
      const preview = previewRef.current;
      const wasActive = gesture.active;
      gestureRef.current = null;
      removeListeners();
      if (!wasActive) return;
      suppressClickRef.current = true;
      setTimeout(() => { suppressClickRef.current = false; }, 0);
      if (!preview) {
        clear();
        return;
      }
      pendingRef.current = true;
      void binsApi.moveSubtree(id, preview.parentId, preview.position)
        .then(async () => {
          if (preview.parentId !== null) onExpandParent?.(preview.parentId);
          await onRefreshBins?.();
          await new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));
        })
        .catch((error) => console.error('Could not move Bin:', error))
        .finally(() => {
          pendingRef.current = false;
          clear();
        });
    };
    const onCancel = (pointer: PointerEvent) => {
      if (gestureRef.current === gesture && pointer.pointerId === gesture.pointerId) clear();
    };
    const onKeyDown = (key: KeyboardEvent) => {
      if (key.key !== 'Escape' || gestureRef.current !== gesture) return;
      key.preventDefault();
      clear();
    };
    removeListenersRef.current = removeListeners;
    window.addEventListener('pointermove', onMove, { passive: false });
    window.addEventListener('pointerup', onEnd);
    window.addEventListener('pointercancel', onCancel);
    window.addEventListener('keydown', onKeyDown);
  }, [clear, containerRef, disabled, onExpandParent, onRefreshBins]);

  useEffect(() => {
    if (disabled) clear();
  }, [clear, disabled]);
  useEffect(() => () => clear(), [clear]);

  return {
    draggedBinId, draggedIds, dropPreview, isDragging: draggedIds.size > 0,
    startBinDrag,
    consumeBinDragClick: () => {
      const suppress = suppressClickRef.current;
      suppressClickRef.current = false;
      return suppress;
    },
  };
}
