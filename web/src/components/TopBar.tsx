import type { DataMode, SeriesSummary } from '../api/client';
import { BoltIcon, BrandGlyph, CpuIcon, RadarIcon } from './RoleIcon';

export type ActiveTab = 'draft' | 'scouting' | 'workflow';

interface TopBarProps {
  activeTab: ActiveTab;
  onTabChange: (tab: ActiveTab) => void;
  seriesList: SeriesSummary[];
  selectedSeriesId: string;
  onSelectSeries: (id: string) => void;
  dataMode: DataMode;
  championCount: number;
}

export function TopBar({
  activeTab,
  onTabChange,
  seriesList,
  selectedSeriesId,
  onSelectSeries,
  dataMode,
  championCount,
}: TopBarProps) {
  return (
    <header className="topbar">
      <div className="topbar-left">
        <div className="brand">
          <div className="brand-mark">
            <BrandGlyph size={18} />
          </div>
          <div>
            <div className="brand-title">
              <span>DRAFTFORGE</span>
              <span className="brand-badge">Bo5 FEARLESS</span>
            </div>
            <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>
              Quantitative Draft &amp; Macro Scouting · {championCount} Champions
            </div>
          </div>
        </div>

        <select
          className="series-select"
          aria-label="Select Bo5 Series"
          value={selectedSeriesId}
          onChange={(e) => onSelectSeries(e.target.value)}
        >
          {seriesList.map((s) => (
            <option key={s.id} value={s.id}>
              {s.team_a_code} vs {s.team_b_code} ({s.score_a}–{s.score_b}) · {s.tournament}
            </option>
          ))}
        </select>
      </div>

      <nav className="nav-tabs" aria-label="Primary sections">
        <button
          type="button"
          className={`nav-tab ${activeTab === 'draft' ? 'active' : ''}`}
          onClick={() => onTabChange('draft')}
        >
          <BoltIcon size={13} />
          Fearless Draft Room
        </button>
        <button
          type="button"
          className={`nav-tab ${activeTab === 'scouting' ? 'active' : ''}`}
          onClick={() => onTabChange('scouting')}
        >
          <RadarIcon size={13} />
          Opponent Scouting
        </button>
        <button
          type="button"
          className={`nav-tab ${activeTab === 'workflow' ? 'active' : ''}`}
          onClick={() => onTabChange('workflow')}
        >
          <CpuIcon size={13} />
          JetBrains AI Workflow
        </button>
      </nav>

      <div className={`mode-pill ${dataMode === 'live_grid' ? 'live' : 'fixture'}`}>
        <span className="status-dot" />
        {dataMode === 'live_grid' ? 'GRID LIVE GRAPHQL' : 'FIXTURE DEMO · GRID READY'}
      </div>
    </header>
  );
}
