import { Funnel } from 'lucide-react';
import type { Bin } from '../types';
import { translate } from '../localization/runtime';

export function SidebarBinCount({ bin, isHovered, isDragging }: {
  bin: Bin;
  isHovered: boolean;
  isDragging: boolean;
}) {
  return (
    <div className={`flex items-center space-x-1.5 ${isHovered && !isDragging ? 'hidden' : ''}`}>
      {bin.smart_rule && (bin.clip_count ?? 0) > 0 ? (
        <span title={translate('component.sidebar.smartBinCountMatches', { count: bin.clip_count ?? 0 })} className="sidebar-badge text-[11px] px-1.5 py-0.5 rounded-md font-mono flex items-center space-x-1">
          <Funnel className="theme-smart-bin-text w-3 h-3 shrink-0" /><span>{bin.clip_count}</span>
        </span>
      ) : !!bin.clip_count && bin.clip_count > 0 && (
        <span className="sidebar-badge text-[11px] px-1.5 py-0.5 rounded-md font-mono">{bin.clip_count}</span>
      )}
    </div>
  );
}
