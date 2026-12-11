import React from 'react';
import { ChevronDown, ChevronRight, Edit3, Trash2 } from 'lucide-react';

import { translate } from '../localization/runtime';
import type { Bin } from '../types';
import { binTextColor } from '../utils/binColor';
import { getClipCollection } from '../utils/clipCollections';
import { formatEmojiIcon } from '../utils/emoji';
import { binDepth, binPath } from '../utils/binHierarchy';
import { activateSidebarBin } from '../utils/sidebarBinActivation';
import { OverflowText } from './OverflowText';
import { SidebarBinCount } from './SidebarBinCount';

interface SidebarBinRowProps {
  bin: Bin;
  allBins: Bin[];
  isCollapsed: boolean;
  hasChildren: boolean;
  showTreeGutter: boolean;
  isBranchDragging: boolean;
  isHoverMuted: boolean;
  isClipDragging: boolean;
  isSelected: boolean;
  isHovered: boolean;
  draggedClipId?: number | null;
  disabledDropBinId?: number | null;
  pointerDropTargetBinId?: number | null;
  onToggleCollapsed: (id: number) => void;
  onStartBinDrag: (id: number, event: React.PointerEvent<HTMLElement>) => void;
  consumeBinDragClick: () => boolean;
  onSelectBin: (id: number) => void;
  onClipDropOnBin?: (clipId: number, binId: number) => void;
  onEditBin?: (bin: Bin) => void;
  onDeleteBin?: (bin: Bin) => void;
  onBinContextMenu?: (x: number, y: number, bin: Bin) => void;
}

export function SidebarBinRow({
  bin, allBins, isCollapsed, hasChildren, showTreeGutter, isBranchDragging, isHoverMuted, isClipDragging,
  isSelected, isHovered, draggedClipId, disabledDropBinId, pointerDropTargetBinId,
  onToggleCollapsed, onStartBinDrag, consumeBinDragClick, onSelectBin, onClipDropOnBin,
  onEditBin, onDeleteBin, onBinContextMenu,
}: SidebarBinRowProps) {
  const [dropTarget, setDropTarget] = React.useState(false);
  const depth = binDepth(bin, allBins);
  const path = binPath(bin, allBins);
  const isManualBin = Boolean(getClipCollection('bin', bin)?.capabilities.acceptsClipDrop);
  const isDisabledDropTarget = isClipDragging && disabledDropBinId === bin.id;
  const isIneligibleSmartBin = isClipDragging && !isManualBin;
  const isDropTarget = (dropTarget || pointerDropTargetBinId === bin.id)
    && isManualBin && !isDisabledDropTarget;
  const isBinHovered = !isHoverMuted && isHovered;
  const dropAccent = binTextColor(bin.color) ?? 'var(--accent-primary)';

  return (
    <div
      data-bin-tree-id={bin.id}
      style={{ '--sidebar-bin-drop-color': dropAccent } as React.CSSProperties}
      data-sidebar-hover-key={`bin:${bin.id}`}
      data-bin-drop-id={isManualBin && !isDisabledDropTarget ? bin.id : undefined}
      title={isDisabledDropTarget
        ? translate('component.sidebar.alreadyInThisBin')
        : isIneligibleSmartBin ? translate('component.sidebar.smartBinAutomatic') : path}
      onPointerDown={(event) => onStartBinDrag(bin.id, event)}
      onDragOver={(event) => {
        if (!isManualBin || isDisabledDropTarget) return;
        event.preventDefault();
        event.stopPropagation();
        event.dataTransfer.dropEffect = 'copy';
        if (!dropTarget) setDropTarget(true);
      }}
      onDragEnter={(event) => {
        if (!isManualBin || isDisabledDropTarget) return;
        event.preventDefault();
        event.stopPropagation();
        event.dataTransfer.dropEffect = 'copy';
        setDropTarget(true);
      }}
      onDragLeave={(event) => {
        if (!isManualBin || isDisabledDropTarget) return;
        event.preventDefault();
        if (event.relatedTarget && event.currentTarget.contains(event.relatedTarget as Node)) return;
        const rect = event.currentTarget.getBoundingClientRect();
        if (event.clientX >= rect.left && event.clientX <= rect.right
          && event.clientY >= rect.top && event.clientY <= rect.bottom) return;
        setDropTarget(false);
      }}
      onDrop={(event) => {
        if (!isManualBin || isDisabledDropTarget) return;
        event.preventDefault();
        event.stopPropagation();
        setDropTarget(false);
        const parsedClip = parseInt(event.dataTransfer.getData('clip_id'), 10);
        const parsedText = parseInt(event.dataTransfer.getData('text/plain'), 10);
        const targetClipId = !Number.isNaN(parsedClip) && parsedClip > 0
          ? parsedClip : !Number.isNaN(parsedText) && parsedText > 0 ? parsedText : draggedClipId;
        if (targetClipId) onClipDropOnBin?.(targetClipId, bin.id);
      }}
      onClick={() => activateSidebarBin(bin.id, isBranchDragging ? bin.id : null, consumeBinDragClick, onSelectBin)}
      onContextMenu={(event) => {
        event.preventDefault();
        event.stopPropagation();
        onBinContextMenu?.(event.clientX, event.clientY, bin);
      }}
      className={`sidebar-nav-row justify-between select-none transition-[background-color,border-color,color,box-shadow,opacity] duration-100 ${
        isDisabledDropTarget || isIneligibleSmartBin ? 'cursor-not-allowed'
          : isClipDragging || isBranchDragging ? 'cursor-grabbing' : 'cursor-pointer active:cursor-grabbing'
      } ${isDropTarget ? 'sidebar-bin-drop-target'
        : isDisabledDropTarget || isIneligibleSmartBin ? 'sidebar-bin-ineligible'
        : isClipDragging && isManualBin ? 'sidebar-bin-drop-eligible font-normal'
        : isSelected ? 'sidebar-item-active font-medium'
        : isBinHovered ? 'sidebar-item-hovered font-normal' : 'sidebar-item-idle font-normal'} ${isBranchDragging ? 'sidebar-bin-tree-preview' : ''}`}
    >
      <div className="flex items-center gap-1.5 truncate pe-1 min-w-0" style={{ paddingInlineStart: `${depth * 12}px` }}>
        {hasChildren ? (
          <button
            type="button"
            aria-expanded={!isCollapsed}
            aria-label={translate(isCollapsed ? 'component.sidebar.expandBin' : 'component.sidebar.collapseBin', { name: path })}
            title={translate(isCollapsed ? 'component.sidebar.expandBin' : 'component.sidebar.collapseBin', { name: path })}
            onPointerDown={(event) => event.stopPropagation()}
            onClick={(event) => { event.stopPropagation(); onToggleCollapsed(bin.id); }}
            onKeyDown={(event) => event.stopPropagation()}
            className="sidebar-row-action theme-focusable inline-flex h-4 w-4 shrink-0 items-center justify-center rounded cursor-pointer"
          >
            {isCollapsed ? <ChevronRight className="h-3 w-3 rtl:-scale-x-100" aria-hidden="true" />
              : <ChevronDown className="h-3 w-3" aria-hidden="true" />}
          </button>
        ) : showTreeGutter ? <span className="inline-block h-4 w-4 shrink-0" aria-hidden="true" /> : null}
        <button type="button" aria-label={path} aria-current={isSelected ? 'page' : undefined}
          className={`theme-inline-action theme-focusable flex items-center ${showTreeGutter ? 'gap-1.5' : 'gap-3'} truncate min-w-0 rounded cursor-pointer`}>
          <span className="sidebar-nav-icon sidebar-nav-icon-emoji sidebar-icon-primary text-sm">{formatEmojiIcon(bin.icon)}</span>
          <OverflowText text={bin.name} className="truncate" style={{ color: binTextColor(bin.color) }} />
        </button>
      </div>
      <div className="flex items-center justify-end shrink-0 ps-1">
        <SidebarBinCount bin={bin} isHovered={isBinHovered} isDragging={isBranchDragging} />
        <div className={`${isBinHovered && !isBranchDragging ? 'flex' : 'hidden'} items-center space-x-1`}>
          <button type="button" onPointerDown={(event) => event.stopPropagation()} onMouseDown={(event) => event.stopPropagation()} onClick={(event) => { event.stopPropagation(); onEditBin?.(bin); }} className="sidebar-row-action is-edit p-1 rounded transition-colors cursor-pointer" title={translate('component.sidebar.editBin')}>
            <Edit3 className="w-3.5 h-3.5" />
          </button>
          <button type="button" onPointerDown={(event) => event.stopPropagation()} onMouseDown={(event) => event.stopPropagation()} onClick={(event) => { event.stopPropagation(); onDeleteBin?.(bin); }} className="sidebar-row-action is-danger p-1 rounded transition-colors cursor-pointer" title={translate('component.sidebar.deleteBin')}>
            <Trash2 className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    </div>
  );
}
