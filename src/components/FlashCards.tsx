import React from 'react';
import { LlmInsight } from '../types';

interface Props {
  insights: LlmInsight[];
}

const FlashCards: React.FC<Props> = ({ insights }) => {
  return (
    <div className="flash-cards-layer">
      {insights.map((insight) => {
        const age = (Date.now() / 1000) - insight.created_at_wall;
        const ttl = insight.ttl_secs;
        const isFading = age > ttl - 0.5; // Start fade animation before removing

        return (
          <div 
            key={insight.id} 
            className={`flash-card glass-panel ${isFading ? 'is-fading' : ''}`}
            data-urgency={insight.urgency}
          >
            <div className="flash-card-accent" />
            <div className="flash-card-body">
              <div className="flash-card-header">
                <span className="flash-card-icon">{insight.icon}</span>
                <span className="flash-card-title">{insight.title}</span>
                <div className="flash-card-ai-badge">AI INSIGHT</div>
                <span className="flash-card-game-time">{formatGameTime(insight.game_time)}</span>
              </div>
              <p className="flash-card-message">{insight.message}</p>
              <div className="flash-card-progress">
                <div 
                  className="flash-card-progress-bar" 
                  style={{ animationDuration: `${ttl}s` }} 
                />
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
};

function formatGameTime(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const s = Math.floor(seconds % 60);
  return `${m}:${s.toString().padStart(2, '0')}`;
}

export default FlashCards;
