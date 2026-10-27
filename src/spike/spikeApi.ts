// SPIKE: Step 2 spike wrapper. Will be rewritten in M4.
import { open } from '@tauri-apps/plugin-dialog';
import { save } from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';

export async function pickAndCache(): Promise<{ pickedUri: string | null; result: Record<string, unknown> | null; error: string | null }> {
  const uri = await open({ multiple: false, directory: false }); // null when cancelled
  if (!uri) return { pickedUri: null, result: null, error: null };

  const result = await invoke('cache_input', { uri }); // JSON only — no file bytes through JS
  return { pickedUri: uri, result: result as Record<string, unknown>, error: null };
}

// SPIKE: Step 3 — saveCopy wrapper. Will be rewritten in M4.
// SPIKE: Step 5 — TypeScript types + inspectBackup wrapper.
export interface BackupSummary {
  fileName: string;
  deviceName: string;
  creationDate: string;
  schemaVersion: number;
  hasMedia: boolean;
  counts: Record<string, number>;
}

export interface InspectResponse extends BackupSummary {}

export interface JwlErrorPayload {
  kind: string;
  message: string;
}

export async function inspectBackup(
  cachePath: string,
  displayName?: string,
): Promise<{ result: InspectResponse | null; error: JwlErrorPayload | string | null }> {
  try {
    const res = await invoke('inspect_backup_cmd', { cache_path: cachePath, display_name: displayName || null }) as InspectResponse;
    return { result: res, error: null };
  } catch (e: unknown) {
    if (typeof e === 'object' && e !== null && 'kind' in e && 'message' in e) {
      return { result: null, error: e as JwlErrorPayload };
    }
    return { result: null, error: typeof e === 'string' ? e : JSON.stringify(e) };
  }
}

export async function saveCopy(cachePath: string): Promise<{ destination: string | null; result: Record<string, unknown> | null; error: string | null }> {
  const dest = await save({ defaultPath: 'jwa-merge-test.jwlibrary' }); // NO filters; returns string (or null on cancel)
  if (dest === null) return { destination: null, result: null, error: null };
  const result = await invoke('save_output', { tempPath: cachePath, destination: dest });
  return { destination: dest, result: result as Record<string, unknown>, error: null };
}
