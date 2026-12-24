import { useCallback, useEffect, useMemo, useState } from 'react';
import {
  evaluateDraft,
  fetchChampions,
  fetchDossier,
  fetchHealth,
  fetchPreset,
  fetchSeries,
  simulateStep,
  type Champion,
  type DataMode,
  type DraftEvaluation,
  type DraftState,
  type SeriesDossier,
  type SeriesSummary,
} from './api/client';
import { DraftRoom } from './components/DraftRoom';
import { ScoutingDossier } from './components/ScoutingDossier';
import { TopBar, type ActiveTab } from './components/TopBar';
import { WorkflowStory } from './components/WorkflowStory';

export function App() {
  const [activeTab, setActiveTab] = useState<ActiveTab>('draft');
  const [dataMode, setDataMode] = useState<DataMode>('fixture_demo');
  const [gridEndpoint, setGridEndpoint] = useState('');
  const [champions, setChampions] = useState<Champion[]>([]);
  const [seriesList, setSeriesList] = useState<SeriesSummary[]>([]);
  const [selectedSeriesId, setSelectedSeriesId] = useState('');
  const [dossier, setDossier] = useState<SeriesDossier | null>(null);

  const [draftState, setDraftState] = useState<DraftState | null>(null);
  const [evaluation, setEvaluation] = useState<DraftEvaluation | null>(null);
  const [history, setHistory] = useState<DraftState[]>([]);

  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const champMap = useMemo(() => {
    const m = new Map<string, Champion>();
    for (const c of champions) {
      m.set(c.id, c);
    }
    return m;
  }, [champions]);

  const loadSeriesContext = useCallback(async (seriesId: string, preset = 'game4-squeeze') => {
    setBusy(true);
    setError(null);
    try {
      const [dos, pre] = await Promise.all([
        fetchDossier(seriesId),
        fetchPreset(seriesId, preset),
      ]);
      setDossier(dos);
      setDraftState(pre.state);
      setEvaluation(pre.evaluation);
      setHistory([]);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load series context');
    } finally {
      setBusy(false);
    }
  }, []);

  useEffect(() => {
    let active = true;
    (async () => {
      try {
        const [health, champs, ser] = await Promise.all([
          fetchHealth(),
          fetchChampions(),
          fetchSeries(),
        ]);
        if (!active) return;
        setDataMode(health.mode);
        setGridEndpoint(health.grid_endpoint);
        setChampions(champs);
        setSeriesList(ser.series);

        if (ser.series.length > 0) {
          const initialId = ser.series[0].id;
          setSelectedSeriesId(initialId);
          await loadSeriesContext(initialId, 'game4-squeeze');
        }
      } catch (err) {
        if (active) {
          setError(err instanceof Error ? err.message : 'Unable to reach DraftForge API');
        }
      } finally {
        if (active) setLoading(false);
      }
    })();
    return () => {
      active = false;
    };
  }, [loadSeriesContext]);

  const handleSelectSeries = async (id: string) => {
    setSelectedSeriesId(id);
    await loadSeriesContext(id, 'game4-squeeze');
  };

  const handleSelectPreset = async (preset: string) => {
    if (!selectedSeriesId) return;
    setBusy(true);
    setError(null);
    try {
      const pre = await fetchPreset(selectedSeriesId, preset);
      setDraftState(pre.state);
      setEvaluation(pre.evaluation);
      setHistory([]);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load preset');
    } finally {
      setBusy(false);
    }
  };

  const handleApplyChampion = async (championId: string) => {
    if (!draftState) return;
    setBusy(true);
    setError(null);
    try {
      const res = await simulateStep(draftState, championId, false);
      setHistory((prev) => [...prev, draftState]);
      setDraftState(res.state);
      setEvaluation(res.evaluation);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Invalid draft action');
    } finally {
      setBusy(false);
    }
  };

  const handleAutoStep = async () => {
    if (!draftState) return;
    setBusy(true);
    setError(null);
    try {
      const res = await simulateStep(draftState, undefined, true);
      setHistory((prev) => [...prev, draftState]);
      setDraftState(res.state);
      setEvaluation(res.evaluation);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Auto-step failed');
    } finally {
      setBusy(false);
    }
  };

  const handleSimToEnd = async () => {
    if (!draftState || !evaluation || evaluation.is_complete) return;
    setBusy(true);
    setError(null);
    try {
      let curState = draftState;
      let curEval = evaluation;
      const trail: DraftState[] = [];
      let guard = 0;
      while (!curEval.is_complete && guard < 20) {
        trail.push(curState);
        const res = await simulateStep(curState, undefined, true);
        curState = res.state;
        curEval = res.evaluation;
        guard += 1;
      }
      setHistory((prev) => [...prev, ...trail]);
      setDraftState(curState);
      setEvaluation(curEval);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Simulation failed');
    } finally {
      setBusy(false);
    }
  };

  const handleUndo = async () => {
    if (history.length === 0) return;
    const prev = history[history.length - 1];
    setBusy(true);
    setError(null);
    try {
      const evalRes = await evaluateDraft(prev);
      setHistory((h) => h.slice(0, -1));
      setDraftState(prev);
      setEvaluation(evalRes);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Undo failed');
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="app-shell">
      <TopBar
        activeTab={activeTab}
        onTabChange={setActiveTab}
        seriesList={seriesList}
        selectedSeriesId={selectedSeriesId}
        onSelectSeries={handleSelectSeries}
        dataMode={dataMode}
        championCount={champions.length}
      />

      <main className="main-content">
        {loading ? (
          <div className="panel" style={{ padding: 36, textAlign: 'center', color: 'var(--text-secondary)' }}>
            Initializing DraftForge Quantitative Engine…
          </div>
        ) : !dossier || !draftState || !evaluation ? (
          <div className="error-toast" role="alert">
            <span>{error ?? 'No series data loaded. Verify draftforge-server is running on port 8790.'}</span>
          </div>
        ) : activeTab === 'draft' ? (
          <DraftRoom
            dossier={dossier}
            champions={champions}
            champMap={champMap}
            draftState={draftState}
            evaluation={evaluation}
            busy={busy}
            error={error}
            canUndo={history.length > 0}
            onDismissError={() => setError(null)}
            onSelectPreset={handleSelectPreset}
            onApplyChampion={handleApplyChampion}
            onAutoStep={handleAutoStep}
            onSimToEnd={handleSimToEnd}
            onUndo={handleUndo}
          />
        ) : activeTab === 'scouting' ? (
          <ScoutingDossier dossier={dossier} champMap={champMap} />
        ) : (
          <WorkflowStory
            dataMode={dataMode}
            gridEndpoint={gridEndpoint}
            seriesCount={seriesList.length}
            championCount={champions.length}
          />
        )}
      </main>
    </div>
  );
}
