import type { Bin } from '../types';
import { translate } from '../localization/runtime';
import { availableBinParents, binDepth, binPath } from '../utils/binHierarchy';
import type { BinModalFormController } from '../hooks/useBinModalForm';
import { MenuSelect } from './MenuSelect';

export function BinModalParentField({ form, editingBin }: {
  form: BinModalFormController;
  editingBin?: Bin | null;
}) {
  const label = translate('component.binModal.parentBin');
  const options = availableBinParents(form.bins, editingBin).map((bin) => ({
    value: String(bin.id),
    label: binPath(bin, form.bins),
    depth: binDepth(bin, form.bins),
  }));
  return (
    <div className="flex items-center gap-3">
      <span className="w-20 text-end font-semibold shrink-0 theme-text-muted">{label}</span>
      <MenuSelect
        value={form.parentId === null ? 'none' : String(form.parentId)}
        onChange={(value) => form.setParentId(value === 'none' ? null : Number(value))}
        label={label}
        className="theme-input flex-1"
        options={[{ value: 'none', label: translate('component.binModal.noParent') }, ...options]}
      />
    </div>
  );
}
