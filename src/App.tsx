function App() {
  const handlePick = async () => {
    // SPIKE: Step 2 temporary button — replaced in M4
    const { pickAndCache } = await import('./spike/spikeApi');
    try {
      const res = await pickAndCache();
      alert(JSON.stringify(res));
    } catch (e) {
      alert('error: ' + (e instanceof Error ? e.message : String(e)));
    }
  };

  return (
    <main>
      <h1>JWA-Merge <span style={{ fontSize: '0.6em', color: '#c00', marginLeft: 8 }}>SPIKE</span></h1>
      <button onClick={handlePick}>Pick file (Step 2 spike)</button>
    </main>
  );
}
export default App;
