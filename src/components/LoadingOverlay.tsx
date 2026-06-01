import React from 'react';
import { GameState } from '../types';
import { getChampionIconUrl } from '../utils/images';

interface Props {
  state: GameState;
}

const LoadingOverlay: React.FC<Props> = ({ state }) => {
  const allPlayers = [...state.my_team, ...state.enemy_team];

  return (
    <div className="loading-container">
      <div className="loading-header glass-panel">
        <h1>NEXUS PLAYER STATS</h1>
      </div>
      
      <div className="loading-players">
        {allPlayers.map((player, idx) => {
          const isMyTeam = idx < 5;
          return (
            <div key={idx} className={`loading-card glass-panel ${isMyTeam ? 'ally-card' : 'enemy-card'}`}>
              <img src={getChampionIconUrl(player.champion_id)} alt="Champ" className="champ-icon-xl" />
              <div className="player-meta">
                <span className="name">{player.summoner_name.substring(0, 12)}</span>
                <span className="lane">{player.lane.toUpperCase()}</span>
                {player.rank && <span className="rank">{player.rank}</span>}
                {player.win_rate && <span className="wr">WR: {player.win_rate.toFixed(0)}%</span>}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};

export default LoadingOverlay;
