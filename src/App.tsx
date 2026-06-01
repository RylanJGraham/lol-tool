import React, { useEffect, useState } from 'react';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';
import './App.css';

import { GameState } from './types';
import ChampSelectOverlay from './components/ChampSelectOverlay';
import LoadingOverlay from './components/LoadingOverlay';
import InGameOverlay from './components/InGameOverlay';
import FlashCards from './components/FlashCards';
import StatusBar from './components/StatusBar';

const App: React.FC = () => {
  const [gameState, setGameState] = useState<GameState>({
    game_phase: 'None',
    overlay_phase: 'None',
    my_team: [],
    enemy_team: [],
    champ_select_timer: 0,
    connection_status: 'Disconnected',
    current_patch: '14.10',
    llm_insights: [],
  });

  useEffect(() => {
    let unlisten: UnlistenFn | null = null;

    const setupListener = async () => {
      try {
        const unlistenFn = await listen<GameState>('game-state', (event) => {
          setGameState(event.payload);
        });
        unlisten = unlistenFn;
      } catch (err) {
        console.error('[Nexus] Failed to register listener:', err);
      }
    };

    setupListener();

    invoke<GameState>('get_game_state').then((s) => {
      setGameState(s);
    }).catch((err) => {
      console.error(err);
    });

    const interval = setInterval(() => {
      invoke<GameState>('get_game_state').then((s) => setGameState(s)).catch(console.error);
    }, 1000);

    return () => {
      clearInterval(interval);
      if (unlisten) unlisten();
    };
  }, []);

  return (
    <div className="nexus-overlay-root">
      {gameState.overlay_phase === 'ChampSelect' && <ChampSelectOverlay state={gameState} />}
      {gameState.overlay_phase === 'Loading' && <LoadingOverlay state={gameState} />}
      {gameState.overlay_phase === 'InGame' && <InGameOverlay state={gameState} />}
      {(gameState.overlay_phase === 'None' || gameState.overlay_phase === 'default' || gameState.overlay_phase === '') && (
        <div className="launcher-mode">
          <div className="launcher-pulse"></div>
          <h2>Waiting for League of Legends...</h2>
          <p>Mock mode requires standard run (NEXUS_MOCK=1 cargo tauri dev)</p>
        </div>
      )}

      <FlashCards insights={gameState.llm_insights} />
      <StatusBar state={gameState} />
    </div>
  );
};

export default App;
