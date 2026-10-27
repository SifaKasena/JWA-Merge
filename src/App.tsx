import { useState } from 'react';

function App() {
  const [prepared, setPrepared] = useState<Record<string, unknown> | null>(null);
  const [savedDestination, setSavedDestination] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);

  const handlePick = async () => {
    const { pickAndCache } = await import('./spike/spikeApi');
    try {
      const res = await pickAndCache();
      alert(JSON.stringify(res));
      setPrepared(res.result ?? null);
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
      {saveError && <div style={{ marginLeft: 12, color: '#c00' }}>{saveError}</div>}
      {savedDestination && <div style={{ marginLeft: 12, color: '#090' }}>destination: {savedDestination}</div>}
    </main>
  );
}
export default App;
