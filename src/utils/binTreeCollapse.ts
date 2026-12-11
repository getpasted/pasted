import { scheduleBackupClientStatePersistence } from './backupClientState';
import { parseCollapsedBinIds } from './binTreeCollapseCodec';

export const COLLAPSED_BIN_IDS_KEY = 'pasted_collapsed_bin_ids';

export function readCollapsedBinIds(): Set<number> {
  try {
    return parseCollapsedBinIds(localStorage.getItem(COLLAPSED_BIN_IDS_KEY));
  } catch {
    return new Set();
  }
}

export function saveCollapsedBinIds(ids: ReadonlySet<number>) {
  try {
    localStorage.setItem(COLLAPSED_BIN_IDS_KEY, JSON.stringify([...ids]));
    scheduleBackupClientStatePersistence();
  } catch {
    // Interface state is best-effort.
  }
}
