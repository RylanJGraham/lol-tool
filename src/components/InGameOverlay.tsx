import React from 'react';
import { GameState, GameAnalysis, TopLaneAnalysis } from '../types';
import { getChampionIconUrl, getItemIconUrl } from '../utils/images';

interface Props {
  state: GameState;
}

const InGameOverlay: React.FC<Props> = ({ state }) => {
  const analysis = state.game_analysis;
  if (!analysis) return null;

  const isTop = analysis.role === 'Top';
  const patch = state.current_patch || '14.10.1';

  return (
    <div className="ingame-container">
      {/* Top Left Widgets */}
      <div className="widget-column left">
        <WinProbability analysis={analysis} />
        <PowerSpikes analysis={analysis} />
        <SummonerSpellTracker analysis={analysis} />
      </div>

      {/* Top Center Widget */}
      <div className="widget-column center">
        <ObjectiveBanner analysis={analysis} />
        {isTop && analysis.top_lane_analysis && (
          <TopLaneDuelBar top={analysis.top_lane_analysis} />
        )}
        {analysis.objective_setup && (
          <ObjectiveSetup setup={analysis.objective_setup} />
        )}
        {isTop && analysis.top_lane_analysis?.all_in_window?.active && (
          <AllInAlert window={analysis.top_lane_analysis.all_in_window} />
        )}
      </div>

      {/* Top Right Widgets */}
      <div className="widget-column right">
        <Threats analysis={analysis} />
        <JungleTracker analysis={analysis} />
        <ItemBreakpointAlerts analysis={analysis} patch={patch} />
      </div>

      {/* Bottom Centered / Floating Widgets */}
      <div className="widget-floating bottom-center">
        {isTop && analysis.top_lane_analysis && (
          <TopLaneWaveBanner top={analysis.top_lane_analysis} />
        )}
      </div>
      
      <div className="widget-floating bottom-left">
        <Recommendations analysis={analysis} />
      </div>
    </div>
  );
};

// --- Subcomponents ---

const WinProbability = ({ analysis }: { analysis: GameAnalysis }) => (
  <div className={`widget glass-panel ${analysis.win_probability > 50 ? 'border-blue' : 'border-red'}`}>
    <span className="widget-title">WIN PROBABILITY</span>
    <span className={`widget-value-large ${analysis.win_probability > 50 ? 'blue' : 'red'}`}>
      {analysis.win_probability.toFixed(1)}%
    </span>
  </div>
);

const PowerSpikes = ({ analysis }: { analysis: GameAnalysis }) => (
  <div className="widget glass-panel">
    <span className="widget-title blue">TEAM SPIKE</span>
    <p>{analysis.my_team_power_spike}</p>
    <span className="widget-title red mt-2">ENEMY SPIKE</span>
    <p>{analysis.enemy_team_power_spike}</p>
  </div>
);

const SummonerSpellTracker = ({ analysis }: { analysis: GameAnalysis }) => {
  if (analysis.enemy_flash_statuses.length === 0) return null;
  return (
    <div className="widget glass-panel">
      <span className="widget-title gold">ENEMY FLASHES</span>
      <div className="spell-list">
        {analysis.enemy_flash_statuses.map(status => (
          <div key={status.champion_id} className="spell-row">
            <img src={getChampionIconUrl(status.champion_id)} className="champ-icon-small" alt="champ" />
            <span className={`spell-status ${status.available ? 'blue' : 'red'}`}>
              {status.available ? 'UP' : `${Math.ceil(status.cooldown_remaining)}s`}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
};

const ObjectiveBanner = ({ analysis }: { analysis: GameAnalysis }) => (
  <div className="widget glass-panel center-banner">
    <span className="widget-title gold">NEXT OBJECTIVE: {analysis.next_objective_priority.toUpperCase()}</span>
  </div>
);

const TopLaneDuelBar = ({ top }: { top: TopLaneAnalysis }) => {
  const duel = top.duel_forecast;
  const myPct = duel.win_chance;
  return (
    <div className="duel-bar-container">
      <div className="duel-bar">
        <div className="duel-my-power" style={{ width: `${myPct}%` }} />
        <div className="duel-enemy-power" style={{ width: `${100 - myPct}%` }} />
      </div>
      <span className="duel-text">DUEL: {myPct.toFixed(0)}% WIN CHANCE</span>
      <span className="duel-subtext">Advantage: {duel.advantage_source}</span>
    </div>
  );
};

const ObjectiveSetup = ({ setup }: { setup: GameAnalysis['objective_setup'] }) => {
  if (!setup) return null;
  return (
    <div className="widget glass-panel border-gold">
      <span className="widget-title gold">SETUP: {setup.next_major_objective}</span>
      <p>Spawns in: {Math.ceil(setup.time_until_spawn)}s</p>
      <p className={setup.move_now ? 'red font-bold' : 'blue'}>Action: {setup.team_action}</p>
      <ul className="ward-list">
        {setup.ward_calls.map((ward, i) => (
          <li key={i}>• Ward {ward.location} ({ward.ward_type})</li>
        ))}
      </ul>
    </div>
  );
};

const AllInAlert = ({ window }: { window: TopLaneAnalysis['all_in_window'] }) => (
  <div className="all-in-alert pulse">
    ALL-IN WINDOW: {window.reason} ({Math.ceil(window.expires_in)}s)
  </div>
);

const Threats = ({ analysis }: { analysis: GameAnalysis }) => {
  if (analysis.key_threats.length === 0) return null;
  return (
    <div className="widget glass-panel">
      <span className="widget-title red">KEY THREATS</span>
      <div className="threat-list">
        {analysis.key_threats.slice(0, 3).map((threat) => (
          <div key={threat.champion_id} className="threat-row">
            <img src={getChampionIconUrl(threat.champion_id)} className="champ-icon-medium" alt="champ" />
            <div className="threat-info">
              <span className="threat-level">{threat.threat_level}</span>
              <span className="threat-reason">{threat.reason}</span>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
};

const JungleTracker = ({ analysis }: { analysis: GameAnalysis }) => {
  const tracker = analysis.jungle_tracking;
  if (tracker.enemy_jungler_id <= 0) return null;
  return (
    <div className="widget glass-panel border-red">
      <div className="jungle-header">
        <img src={getChampionIconUrl(tracker.enemy_jungler_id)} className="champ-icon-medium" alt="jg" />
        <span className="widget-title red">ENEMY JUNGLER</span>
      </div>
      {tracker.predicted_camp && <p>Predicted: {tracker.predicted_camp}</p>}
      {tracker.gank_risk_lanes.length > 0 && <p className="red font-bold">Gank Risk: {tracker.gank_risk_lanes.join(', ')}</p>}
      {tracker.invade_opportunity && <p className="blue font-bold">INVADE OPPORTUNITY</p>}
    </div>
  );
};

const ItemBreakpointAlerts = ({ analysis, patch }: { analysis: GameAnalysis, patch: string }) => {
  if (analysis.item_breakpoints.length === 0) return null;
  return (
    <>
      {analysis.item_breakpoints.map((bp, i) => (
        <div key={i} className="widget glass-panel border-red breakpoint-alert">
          <div className="bp-icons">
            <img src={getChampionIconUrl(bp.champion_id)} className="champ-icon-medium" alt="champ" />
            <img src={getItemIconUrl(bp.item_id, patch)} className="champ-icon-medium" alt="item" />
          </div>
          <div className="bp-info">
            <span className="bp-title">SPIKE: {bp.item_name}</span>
            <span className="bp-advice">{bp.advice}</span>
          </div>
        </div>
      ))}
    </>
  );
};

const TopLaneWaveBanner = ({ top }: { top: TopLaneAnalysis }) => {
  const wave = top.wave_state;
  return (
    <div className="widget glass-panel border-blue text-center wave-banner">
      <span className="widget-title blue">WAVE: {wave.state.toUpperCase()}</span>
      <p>{top.wave_advice}</p>
      {wave.timer_to_crash && <p className="red font-bold mt-1">CRASH IN: {Math.ceil(wave.timer_to_crash)}s</p>}
    </div>
  );
};

const Recommendations = ({ analysis }: { analysis: GameAnalysis }) => {
  if (analysis.recommendations.length === 0) return null;
  return (
    <div className="widget glass-panel macro-advice">
      <span className="widget-title gold">MACRO ADVICE</span>
      <ul className="rec-list">
        {analysis.recommendations.map((rec, i) => (
          <li key={i}>• {rec}</li>
        ))}
      </ul>
    </div>
  );
};

export default InGameOverlay;
