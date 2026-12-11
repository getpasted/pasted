import React from 'react';
import { Folder } from 'lucide-react';

import { useBinModalForm } from '../hooks/useBinModalForm';
import { translate } from '../localization/runtime';
import type { Bin } from '../types';
import { detectDesktopPlatform } from '../utils/platform';
import { AppDialog } from './AppDialog';
import {
  AppDialogBody,
  AppDialogButton,
  AppDialogFooter,
  AppDialogHeader,
  AppDialogHeading,
  SaveButtonContent,
} from './AppDialogLayout';
import { BinModalBehaviorFields } from './BinModalBehaviorFields';
import { BinModalIdentityFields } from './BinModalIdentityFields';
import { BinModalKindTabs } from './BinModalKindTabs';
import { BinModalParentField } from './BinModalParentField';
import { BinModalSmartRules } from './BinModalSmartRules';
import { buildBinModalTargets } from './binModalTargets';
import type { SmartBinFeatures } from './binModalModel';
import { useContentTypes } from './ContentTypeProvider';

interface BinModalProps {
  isOpen: boolean;
  editingBin?: Bin | null;
  bins: Bin[];
  features: SmartBinFeatures;
  fileFormats: string[];
  sources: string[];
  onClose: () => void;
  onRefreshBins: () => void;
}

export const BinModal: React.FC<BinModalProps> = ({
  isOpen,
  editingBin,
  bins,
  features,
  fileFormats,
  sources,
  onClose,
  onRefreshBins,
}) => {
  const {
    definitions: contentTypes,
    groups: contentTypeGroups,
  } = useContentTypes();
  const form = useBinModalForm({
    isOpen,
    editingBin,
    bins,
    features,
    fileFormats,
    contentTypes,
    onClose,
    onRefreshBins,
  });
  const { targetLabels, targetSectionsFor } = buildBinModalTargets({
    contentTypes,
    contentTypeGroups,
    features,
    fileFormats,
    sources,
    installedApps: form.installedApps,
  });
  const desktopPlatform = detectDesktopPlatform();

  if (!isOpen) return null;

  return (
    <AppDialog
      isOpen={isOpen}
      onClose={onClose}
      labelledBy="bin-modal-title"
      isDirty={form.isDirty}
      panelClassName="bin-modal-card theme-panel w-full max-w-2xl max-h-[90vh] border overflow-hidden flex flex-col font-sans"
    >
      {({ requestClose }) => <>
        <AppDialogHeader onClose={requestClose}>
          <AppDialogHeading
            id="bin-modal-title"
            title={editingBin
              ? translate('component.binModal.editBin')
              : translate('component.binModal.newBin')}
            description={translate('component.binModal.chooseHowClipsEnterThisBinAndWhatHappensNext')}
            icon={<Folder />}
          />
        </AppDialogHeader>
        <form onSubmit={form.submit} className="flex min-h-0 flex-1 flex-col">
          <AppDialogBody className="space-y-4 text-xs">
            <BinModalKindTabs form={form} />
            <BinModalIdentityFields form={form} desktopPlatform={desktopPlatform} />
            <BinModalParentField form={form} editingBin={editingBin} />
            <BinModalBehaviorFields form={form} features={features} />
            {form.modalTab === 'smart' && (
              <BinModalSmartRules
                form={form}
                targetLabels={targetLabels}
                targetSectionsFor={targetSectionsFor}
              />
            )}
          </AppDialogBody>
          <AppDialogFooter>
            <AppDialogButton onClick={requestClose}>
              {translate('common.cancel')}
            </AppDialogButton>
            <AppDialogButton type="submit" variant="primary">
              <SaveButtonContent />
            </AppDialogButton>
          </AppDialogFooter>
        </form>
      </>}
    </AppDialog>
  );
};
