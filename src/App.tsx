import { useState } from 'react';
// SPIKE: Step 5 temporary UI

function App() {
  const [prepared, setPrepared] = useState<Record<string, unknown> | null>(null);
  const [savedDestination, setSavedDestination] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [inspectResult, setInspectResult] = useState<Record<string, unknown> | null>(null); // SPIKE
  const [inspectError, setInspectError] = useState<string | null>(null); // SPIKE

  const handlePick = async () => {
    const { pickAndCache, inspectBackup } = await import('./spike/spikeApi');
    try {
      const res = await pickAndCache();
      setPrepared(res.result ?? null);
      setInspectResult(null);
      setInspectError(null);
      // SPIKE: Step 5 — automatically inspect after successful pick-and-cache
      if (res.result && typeof res.result === 'object' && 'cachePath' in res.result) {
        const cachePath = res.result.cachePath as string;
        const displayName = (res.result.displayName as string | undefined) || undefined;
        const inspect = await inspectBackup(cachePath, displayName);
        if (inspect.result) {
          setInspectResult(inspect.result as unknown as Record<string, unknown>);
        } else if (inspect.error) {
          const err = inspect.error as { kind?: string; message?: string };
          setInspectError(`${err.kind || 'Error'}: ${err.message || String(inspect.error)}`);
        }
      }
    } catch (e) {
      alert('error: ' + (e instanceof Error ? e.message : String(e)));
    }
  };

  const handleSaveCopy = async () => {
    if (!prepared || !('cachePath' in prepared)) {
      alert('no cached file available — pick first');
      return;
    }
    const { saveCopy } = await import('./spike/spikeApi');
    try {
      const res = await saveCopy(prepared.cachePath as string);
      alert(`destination: ${res.destination ?? '(cancelled)'}\nresult: ${JSON.stringify(res)}`);
      setSavedDestination(res.destination ?? null);
      if (res.result && typeof res.result === 'object' && 'saveError' in res.result) {
        setSaveError((res.result as Record<string, unknown>).saveError as string | null);
      }
    } catch (e) {
      alert('save error: ' + (e instanceof Error ? e.message : String(e)));
    }
  };

  return (
    <main>
      <h1>JWA-Merge <span style={{ fontSize: '0.6em', color: '#c00', marginLeft: 8 }}>SPIKE</span></h1>
      <button onClick={handlePick}>Pick file (Step 2 spike)</button>
      <button onClick={handleSaveCopy} disabled={prepared === null || !('cachePath' in prepared)}>
        Save copy (Step 3)
      </button>
      {inspectError && (
        <div style={{ marginLeft: 12, color: '#c00' }}>
          {inspectError}
        </div>
      )}
      {inspectResult && (
        <div style={{ marginLeft: 12, border: '1px solid #ccc', padding: 8 }}>
          {/* SPIKE: Step 5 render — file name, device, date, schema, has-media, counts table */}
          <div><strong>File:</strong> {String(inspectResult.fileName || inspectResult.file_name)}</div>
          <div><strong>Device:</strong> {String(inspectResult.deviceName || inspectResult.device_name)}</div>
          <div><strong>Created:</strong> {String(inspectResult.creationDate || inspectResult.creation_date)}</div>
          <div><strong>Schema:</strong> {String(inspectResult.schemaVersion || inspectResult.schema_version)}</div>
          <div><strong>Has media:</strong> {String(inspectResult.hasMedia || inspectResult.has_media)}</div>
          <table style={{ borderCollapse: 'collapse', marginTop: 4 }}>
            <thead><tr><th>Table</th><th>Count</th></tr></thead>
            <tbody>
              {inspectResult.counts && typeof inspectResult.counts === 'object' &&
                ((Object.entries(inspectResult.counts as unknown as Record<string, number>) as [string, number][]).map(([k, v]) => (
                  <tr key={k}><td style={{ padding: '0 4px', borderBottom: '1px solid #ccc' }}>{String(k)}</td><td style={{ padding: '0 4px', borderBottom: '1px solid #ccc' }}>{String(v)}</td></tr>
                )) as any)}
            </tbody>
          </table>
        </div>
      )}
      {saveError && <div style={{ marginLeft: 12, color: '#c00' }}>{saveError}</div>}
      {savedDestination && <div style={{ marginLeft: 12, color: '#090' }}>destination: {savedDestination}</div>}
    </main>
  );
}
export default App;
