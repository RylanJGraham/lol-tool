import React from 'react';
import { GameState } from '../types';

interface Props {
  state: GameState;
}

const StatusBar: React.FC<Props> = ({ state }) => {
  return (
    <div className="status-bar">
      <div className="status-left">
        <span className="live-indicator"></span>
        <span className="phase-text">Live: {state.overlay_phase}</span>
        <span className="connection-text">Status: {state.connection_status}</span>
      </div>
      <div className="status-right">
        <span>Nexus v2.0 | React DOM Engine</span>
      </div>
    </div>
  );
};

export default StatusBar;
