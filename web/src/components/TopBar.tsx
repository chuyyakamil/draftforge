import type { DataMode, SeriesSummary } from '../api/client';
import { BrandGlyph } from './RoleIcon';

export type ActiveTab = 'draft' | 'scouting' | 'workflow';

const TABS: { id: ActiveTab; label: string }[] = [
  { id: 'draft', label: 'Draft' },
  { id: 'scouting', label: 'Opponent scouting' },
  { id: 'workflow', label: 'JetBrains AI workflow' },
];

interface TopBarProps {
  activeTab: ActiveTab;
  onTabChange: (tab: ActiveTab) => void;
  seriesList: SeriesSummary[];
  selectedSeriesId: string;
  onSelectSeries: (id: string) => void;
  dataMode: DataMode;
}

export function TopBar({
  activeTab,
  onTabChange,
  seriesList,
  selectedSeriesId,
  onSelectSeries,
  dataMode,
}: TopBarProps) {
  return (
    <header className="topbar">
      <h1 className="brand">
        <BrandGlyph size={18} />
        DraftForge
      </h1>

      <nav className="nav-tabs" aria-label="Sections">
        {TABS.map((tab) => (
          <button
            key={tab.id}
            type="button"
            className="nav-tab"
            aria-current={activeTab === tab.id ? 'page' : undefined}
            onClick={() => onTabChange(tab.id)}
          >
            {tab.label}
          </button>
        ))}
      </nav>

      <select
        className="series-select"
        aria-label="Series"
        value={selectedSeriesId}
        onChange={(e) => onSelectSeries(e.target.value)}
      >
        {seriesList.map((s) => (
          <option key={s.id} value={s.id}>
            {s.team_a_code} vs {s.team_b_code} {s.games_played > 0 ? `(${s.score_a}-${s.score_b}), ` : ''}
            {s.tournament}
          </option>
        ))}
      </select>

      <span className="data-source">
        {dataMode === 'live_grid' ? 'Data: GRID live' : 'Synthetic demo data'}
      </span>
    </header>
  );
}
