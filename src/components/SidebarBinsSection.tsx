import { Plus } from 'lucide-react';

import type { useSidebarBinOrder } from '../hooks/useSidebarBinOrder';
import { translate } from '../localization/runtime';
import type { Bin } from '../types';
import { hasBinHierarchy } from '../utils/binHierarchy';
import { SidebarBinRow } from './SidebarBinRow';

type BinTree = ReturnType<typeof useSidebarBinOrder>;

interface SidebarBinsSectionProps {
  tree: BinTree;
  isOpen: boolean;
  setIsOpen: (open: boolean) => void;
  currentTab: string;
  selectedBinId: number | null;
  isClipDragging: boolean;
  draggedClipId?: number | null;
  disabledDropBinId?: number | null;
  pointerDropTargetBinId?: number | null;
  isHoverMuted: boolean;
  hoveredControl: string | null;
  onOpenNewBin: () => void;
  onSelectBin: (id: number) => void;
  onClipDropOnBin?: (clipId: number, binId: number) => void;
  onEditBin?: (bin: Bin) => void;
  onDeleteBin?: (bin: Bin) => void;
  onBinContextMenu?: (x: number, y: number, bin: Bin) => void;
}

export function SidebarBinsSection({
  tree, isOpen, setIsOpen, currentTab, selectedBinId, isClipDragging, draggedClipId,
  disabledDropBinId, pointerDropTargetBinId, isHoverMuted, hoveredControl,
  onOpenNewBin, onSelectBin, onClipDropOnBin, onEditBin, onDeleteBin, onBinContextMenu,
}: SidebarBinsSectionProps) {
  const showTreeGutter = hasBinHierarchy(tree.renderedBins);
  const renderRow = (bin: Bin) => (
    <SidebarBinRow
      key={bin.id}
      bin={bin}
      allBins={tree.renderedBins}
      isCollapsed={tree.collapsedIds.has(bin.id)}
      hasChildren={tree.renderedBins.some((candidate) => candidate.parent_id === bin.id)}
      showTreeGutter={showTreeGutter}
      isBranchDragging={tree.draggedIds.has(bin.id)}
      isHoverMuted={isHoverMuted}
      isClipDragging={isClipDragging}
      isSelected={currentTab === 'bin' && selectedBinId === bin.id}
      isHovered={hoveredControl === `bin:${bin.id}`}
      draggedClipId={draggedClipId}
      disabledDropBinId={disabledDropBinId}
      pointerDropTargetBinId={pointerDropTargetBinId}
      onToggleCollapsed={tree.toggleBinCollapsed}
      onStartBinDrag={tree.startBinDrag}
      consumeBinDragClick={tree.consumeBinDragClick}
      onSelectBin={onSelectBin}
      onClipDropOnBin={onClipDropOnBin}
      onEditBin={onEditBin}
      onDeleteBin={onDeleteBin}
      onBinContextMenu={onBinContextMenu}
    />
  );
  const draggedBranch = tree.renderedVisibleBins.filter((bin) => tree.draggedIds.has(bin.id));
  return (
    <div>
      <div
        data-sidebar-hover-key="section:bins"
        onClick={isClipDragging ? undefined : () => setIsOpen(!isOpen)}
        className={`px-2.5 pb-1 flex items-center justify-between select-none ${isClipDragging ? 'cursor-default' : 'cursor-pointer'}`}
        title={translate('component.sidebar.toggleBins')}
      >
        <span className={`sidebar-section-label text-[11px] font-semibold transition-colors tracking-tight ${hoveredControl === 'section:bins' ? 'is-hovered' : ''}`}>
          {translate('component.sidebar.bins')}
        </span>
        <button
          data-sidebar-hover-key="create-bin"
          onClick={(event) => { event.stopPropagation(); onOpenNewBin(); }}
          disabled={isClipDragging}
          className={`sidebar-add-btn p-0.5 rounded transition-colors ${isClipDragging ? 'cursor-default' : `cursor-pointer ${hoveredControl === 'create-bin' ? 'is-hovered' : ''}`}`}
          title={translate('component.sidebar.newBin')}
        >
          <Plus className="w-3.5 h-3.5" strokeWidth={2} />
        </button>
      </div>
      <div className={`grid transition-[grid-template-rows,opacity] duration-150 ease-in-out ${isOpen ? 'grid-rows-[1fr] opacity-100' : 'grid-rows-[0fr] opacity-0'}`}>
        <nav ref={tree.binListRef} className={`relative min-h-0 space-y-0.5 ${isOpen ? 'overflow-visible' : 'overflow-hidden'}`}>
          {tree.renderedVisibleBins.map((bin) => {
            if (tree.draggedIds.has(bin.id) && bin.id !== tree.draggedBinId) return null;
            if (bin.id !== tree.draggedBinId) return renderRow(bin);
            return (
              <div key={bin.id} className="sidebar-bin-tree-preview-group space-y-0.5 rounded-md">
                {draggedBranch.map(renderRow)}
              </div>
            );
          })}
        </nav>
      </div>
    </div>
  );
}
