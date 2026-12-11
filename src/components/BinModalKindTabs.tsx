import { translate } from '../localization/runtime';
import type { BinModalFormController } from '../hooks/useBinModalForm';

export function BinModalKindTabs({ form }: { form: BinModalFormController }) {
  return (
      <div className="flex justify-center">
        <div className="flex theme-surface p-1 rounded-xl border space-x-1">
          <button
            type="button"
            onClick={() => form.setModalTab('bin')}
            className={`settings-tab ui-control-radius border border-transparent px-4 py-1.5 text-xs font-semibold transition-none ${form.modalTab === 'bin' ? 'is-active' : ''}`}
          >
            {translate('component.binModal.manual')}
          </button>
          <button
            type="button"
            onClick={() => form.setModalTab('smart')}
            className={`settings-tab ui-control-radius border border-transparent px-4 py-1.5 text-xs font-semibold transition-none ${form.modalTab === 'smart' ? 'is-active' : ''}`}
          >
            {translate('component.binModal.smart')}
          </button>
        </div>
      </div>

  );
}
