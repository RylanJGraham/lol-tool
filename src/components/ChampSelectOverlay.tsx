import React, { useState } from 'react';
import { GameState, TeamMember, RecommendedItem, ChampionDraftAnalysis } from '../types';
import { getChampionIconUrl, getItemIconUrl } from '../utils/images';

interface Props {
  state: GameState;
}

const ChampSelectOverlay: React.FC<Props> = ({ state }) => {
  const [selectedCellId, setSelectedCellId] = useState<number | null>(null);
  const patch = state.current_patch || '14.10.1';

  // Find the selected player (could be on my_team or enemy_team)
  const selectedPlayer = 
    state.my_team.find(p => p.cell_id === selectedCellId) || 
    state.enemy_team.find(p => p.cell_id === selectedCellId);

  const selectedAnalysis = selectedPlayer 
    ? state.draft_analysis?.champion_analysis[selectedPlayer.champion_id.toString()]
    : null;

  return (
    <div className="champ-select-container">
      <div className="champ-select-header">
        <h1>NEXUS DRAFT ANALYZER</h1>
        {state.champ_select_timer > 0 && (
          <div className={`timer ${state.champ_select_timer < 10 ? 'timer-danger' : ''}`}>
            {Math.ceil(state.champ_select_timer)}s
          </div>
        )}
      </div>

      <div className="draft-content">
        {/* MY TEAM COLUMN */}
        <div className="team-column my-team">
          <div className="team-header-row">
            <h2 className="team-title blue">YOUR TEAM</h2>
            <div className="comp-tags">
              {state.draft_analysis?.team_tags?.map((tag, i) => (
                <span key={i} className="badge badge-blue">{tag}</span>
              ))}
            </div>
          </div>
          {state.my_team.map((member, idx) => (
            <PlayerCard 
              key={`ally-${idx}`} 
              member={member} 
              isLeft={true} 
              isSelected={selectedCellId === member.cell_id}
              onClick={() => setSelectedCellId(selectedCellId === member.cell_id ? null : member.cell_id)}
              analysis={state.draft_analysis?.champion_analysis?.[member.champion_id.toString()]} 
            />
          ))}
        </div>

        {/* CENTER ANALYSIS & BUILD RECOMMENDER */}
        <div className="center-analysis">
          {selectedPlayer && selectedAnalysis ? (
            <div className="analysis-panel glass-panel player-detail-panel fade-in">
                <div className="panel-header">
                  <h3>{selectedPlayer.is_self ? 'AI COACH' : 'U.GG STATS'}: {selectedPlayer.champion_name.toUpperCase()}</h3>
                  <button className="back-btn" onClick={() => setSelectedCellId(null)}>
                    &larr; Team Analysis
                  </button>
                </div>

                <div className="player-meta-info">
                  <span className="lane-badge">{selectedPlayer.lane ? selectedPlayer.lane.toUpperCase() : 'ROLE UNASSIGNED'}</span>
                  <span className="wr-badge">WR: {selectedAnalysis.win_percent}</span>
                  {selectedAnalysis.damage_type && selectedAnalysis.damage_type !== "Unknown" && selectedAnalysis.damage_type !== "" && (
                    <span className="dmg-badge">{selectedAnalysis.damage_type}</span>
                  )}
                  {selectedAnalysis.scaling && selectedAnalysis.scaling !== "Unknown" && selectedAnalysis.scaling !== "" && (
                    <span className="scaling-badge">Scaling: {selectedAnalysis.scaling}</span>
                  )}
                </div>

              <div className="coach-advice-section">
                <div className="advice-block key-info-block">
                  <h4>💡 KEY INFO & SYNERGIES</h4>
                  {selectedAnalysis.key_info && selectedAnalysis.key_info.length > 0 ? (
                    <ul>
                      {selectedAnalysis.key_info.map((info, idx) => (
                        <li key={idx}>{info}</li>
                      ))}
                    </ul>
                  ) : (
                    <p>Analyzing key strengths and lane matchups...</p>
                  )}
                </div>

                <div className="advice-block counters-block">
                  <h4>⚠️ WARNINGS & COUNTERS</h4>
                    {selectedAnalysis.counters && selectedAnalysis.counters.length > 0 ? (
                      <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', marginTop: '8px' }}>
                        {selectedAnalysis.counters.map((c, idx) => (
                          <div key={idx} style={{ display: 'flex', alignItems: 'center', gap: '4px', background: 'rgba(0,0,0,0.3)', padding: '4px 8px', borderRadius: '4px' }}>
                            <img src={getChampionIconUrl(parseInt(c))} alt={`Counter ${c}`} style={{ width: '24px', height: '24px', borderRadius: '50%' }} />
                            <span>Avoid</span>
                          </div>
                        ))}
                      </div>
                    ) : (
                    <p>Analyzing enemy counterplay factors...</p>
                  )}
                </div>
              </div>
            </div>
          ) : (
            <div className="analysis-panel glass-panel fade-in">
              <h3>COMPOSITION ANALYSIS</h3>
              {state.draft_analysis ? (
                <p className="draft-advice-text">{state.draft_analysis.overall_advice}</p>
              ) : (
                <div className="loading-pulse" />
              )}
            </div>
          )}

          {state.build_recommendation && (
            <div className="build-panel glass-panel">
              <h3>U.GG PRO BUILD: {state.build_recommendation.lane.toUpperCase()}</h3>
              <p className="build-stats">
                WR: {state.build_recommendation.win_rate.toFixed(1)}% | 
                Pick: {state.build_recommendation.pick_rate.toFixed(1)}% | 
                Matches: {state.build_recommendation.sample_size.toLocaleString()}
              </p>
              
              <div className="build-rows">
                <ItemRow label="Start" items={state.build_recommendation.starting_items} patch={patch} />
                <ItemRow label="Core" items={state.build_recommendation.core_items} patch={patch} />
                <ItemRow label="Situational" items={state.build_recommendation.situational_items.slice(0, 3)} patch={patch} />
              </div>
            </div>
          )}
        </div>

        {/* ENEMY TEAM COLUMN */}
        <div className="team-column enemy-team">
          <div className="team-header-row">
            <h2 className="team-title red">ENEMY TEAM</h2>
            <div className="comp-tags">
              {state.draft_analysis?.enemy_tags?.map((tag, i) => (
                <span key={i} className="badge badge-red">{tag}</span>
              ))}
            </div>
          </div>
          {state.enemy_team.map((member, idx) => (
            <PlayerCard 
              key={`enemy-${idx}`} 
              member={member} 
              isLeft={false} 
              isSelected={selectedCellId === member.cell_id}
              onClick={() => setSelectedCellId(selectedCellId === member.cell_id ? null : member.cell_id)}
              analysis={state.draft_analysis?.champion_analysis?.[member.champion_id.toString()]} 
            />
          ))}
        </div>
      </div>
    </div>
  );
};

const PlayerCard: React.FC<{ 
  member: TeamMember; 
  isLeft: boolean; 
  isSelected: boolean;
  onClick: () => void;
  analysis?: ChampionDraftAnalysis;
}> = ({ member, isLeft, isSelected, onClick, analysis }) => {
  const isHoveredOnly = !member.is_locked_in;
  const isAwaiting = member.champion_id === 0;

  // Visual classes
  const cardClasses = [
    'player-card',
    'glass-panel',
    isLeft ? 'align-left' : 'align-right',
    isHoveredOnly ? 'is-hovering-pick' : 'is-locked-pick',
    isSelected ? 'is-selected' : '',
    isAwaiting ? 'is-awaiting' : ''
  ].filter(Boolean).join(' ');

  const roleDisplay = analysis ? analysis.role : (isAwaiting ? 'Picking...' : (member.lane || 'Role Unassigned'));
  const champNameDisplay = isAwaiting ? 'Awaiting Selection' : (member.champion_name || 'Champion');

  return (
    <div className={cardClasses} onClick={onClick} style={{ cursor: 'pointer' }}>
      <div className="icon-container">
        <img 
          src={getChampionIconUrl(member.champion_id)} 
          alt={champNameDisplay} 
          className={`champ-icon-large ${isHoveredOnly ? 'translucent-icon' : ''}`} 
        />
        {analysis?.meta_rating && (
          <span className="tier-badge">
            {analysis.meta_rating}
          </span>
        )}
        {member.champion_id !== 0 && (
          <span className={`status-badge ${isHoveredOnly ? 'hover-badge' : 'lock-badge'}`}>
            {isHoveredOnly ? 'HOVER' : 'LOCKED'}
          </span>
        )}
      </div>
      <div className="player-info">
        <div className="player-name-row">
          <span className="player-name">
            {champNameDisplay.toUpperCase()}
          </span>
          <span className="role-tag">{roleDisplay}</span>
        </div>
        <div className="player-details">
          {isAwaiting 
            ? 'Awaiting Champion Pick'
            : analysis 
              ? (
                <>
                  <div>
                    WR: {analysis.win_percent} 
                    {analysis.damage_type && analysis.damage_type !== "Unknown" && analysis.damage_type !== "" && (
                      <span> | {analysis.damage_type}</span>
                    )}
                  </div>
                    {analysis.counters && analysis.counters.length > 0 && (
                      <div className="card-counters" style={{ display: 'flex', alignItems: 'center', gap: '4px' }}>
                        <span style={{ fontSize: '0.8rem', opacity: 0.8 }}>Avoid:</span> 
                        <div className="counter-list" style={{ display: 'flex', gap: '4px' }}>
                          {analysis.counters.slice(0, 3).map(id => (
                            <img 
                              key={id} 
                              src={getChampionIconUrl(parseInt(id))} 
                              alt="Counter" 
                              style={{ width: '20px', height: '20px', borderRadius: '50%' }} 
                            />
                          ))}
                        </div>
                      </div>
                    )}
                </>
              )
              : 'AI Analyzing...'}
        </div>
      </div>
    </div>
  );
};

const ItemRow: React.FC<{ label: string, items: RecommendedItem[], patch: string }> = ({ label, items, patch }) => {
  return (
    <div className="item-row">
      <span className="item-row-label">{label}</span>
      <div className="item-list">
        {items.map((item, idx) => (
          <img 
            key={idx} 
            src={getItemIconUrl(item.item_id, patch)} 
            alt={item.name} 
            className="item-icon-small" 
            title={item.name}
          />
        ))}
      </div>
    </div>
  );
};

export default ChampSelectOverlay;
