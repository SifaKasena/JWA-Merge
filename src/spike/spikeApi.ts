// SPIKE: Step 2 spike wrapper. Will be rewritten in M4.
import { open } from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';

export async function pickAndCache(): Promise<{ pickedUri: string | null; result: Record<string, unknown> | null; error: string | null }> {
  const uri = await open({ multiple: false, directory: false }); // null when cancelled
  if (!uri) return { pickedUri: null, result: null, error: null };

  const result = await invoke('cache_input', { uri }); // JSON only — no file bytes through JS
  return { pickedUri: uri, result: result as Record<string, unknown>, error: null };
}
