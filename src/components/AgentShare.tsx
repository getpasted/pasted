import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from 'react';
import { FileOutput } from 'lucide-react';
import { translate } from '../localization/runtime';
import { safeInvoke as invoke } from '../utils/tauri';
import { MenuItem } from './AnchoredMenu';
import { AppDialog } from './AppDialog';
import { AppDialogBody, AppDialogButton, AppDialogFooter, AppDialogHeader, AppDialogHeading } from './AppDialogLayout';

type Scope = { clipIds: number[] } | { binId: number };
type Preview = { clips: string[]; digest: string };
const ShareContext = createContext<((scope: Scope) => void) | null>(null);

export function AgentShareProvider({ children }: { children: ReactNode }) {
  const [scope, setScope] = useState<Scope | null>(null);
  return <ShareContext.Provider value={setScope}>
    {children}
    {scope && <ShareDialog scope={scope} onClose={() => setScope(null)} />}
  </ShareContext.Provider>;
}

export function AgentShareItem({ scope, onClose }: { scope: Scope; onClose: () => void }) {
  const share = useContext(ShareContext);
  if (!share) return null;
  return <MenuItem onClick={() => { onClose(); share(scope); }} className="gap-2 px-2.5 py-1.5">
    <FileOutput className="theme-status-info-text h-3.5 w-3.5 shrink-0" />
    <span>{translate('agentShare.action')}</span>
  </MenuItem>;
}

function shareError(error: unknown) {
  switch (error) {
    case 'agent_share_limit': return translate('agentShare.limit');
    case 'agent_share_changed': return translate('agentShare.changed');
    case 'agent_share_path': return translate('agentShare.path');
    default: return translate('agentShare.unavailable');
  }
}

function ShareDialog({ scope, onClose }: { scope: Scope; onClose: () => void }) {
  const [preview, setPreview] = useState<Preview>();
  const [error, setError] = useState('');
  const [saving, setSaving] = useState(false);
  const pending = useRef(false);
  useEffect(() => {
    let active = true;
    invoke<Preview>('preview_agent_share', { scope })
      .then(result => { if (active) setPreview(result); })
      .catch(reason => { if (active) setError(shareError(reason)); });
    return () => { active = false; };
  }, [scope]);

  async function save() {
    if (!preview || pending.current) return;
    pending.current = true;
    setSaving(true);
    setError('');
    try {
      const saved = await invoke<boolean>('save_agent_share', { scope, digest: preview.digest });
      if (saved) onClose();
    } catch (reason) {
      if (reason !== 'agent_share_path') setPreview(undefined);
      setError(shareError(reason));
    } finally {
      pending.current = false;
      setSaving(false);
    }
  }

  return <AppDialog isOpen onClose={() => { if (!pending.current) onClose(); }}
    labelledBy="agent-share-title" panelClassName="theme-panel w-full max-w-lg overflow-hidden border">
    {({ requestClose }) => <>
      <AppDialogHeader onClose={requestClose}>
        <AppDialogHeading id="agent-share-title" title={translate('agentShare.title')}
          description={translate('agentShare.description')} icon={<FileOutput />} tone="info" />
      </AppDialogHeader>
      <AppDialogBody className="space-y-3">
        {!preview && !error && <p role="status">{translate('agentShare.loading')}</p>}
        {preview && <ol className="max-h-[44vh] space-y-2 overflow-y-auto">
          {preview.clips.map((text, index) => <li key={index} dir="auto"
            className="theme-input whitespace-pre-wrap break-words rounded-lg border p-3 text-sm">{text}</li>)}
        </ol>}
        {error && <p role="alert" className="theme-danger-text text-sm">{error}</p>}
      </AppDialogBody>
      <AppDialogFooter>
        <AppDialogButton disabled={saving} onClick={requestClose}>{translate('common.cancel')}</AppDialogButton>
        <AppDialogButton variant="primary" disabled={saving || !preview} onClick={save}>
          {translate('agentShare.save')}
        </AppDialogButton>
      </AppDialogFooter>
    </>}
  </AppDialog>;
}
