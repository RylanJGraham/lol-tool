use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum OverlayPhase {
    None,
    Launcher,
    ChampSelect,
    Loading,
    InGame,
    PostGame,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OverlayConfig {
    pub phase: OverlayPhase,
    pub visible: bool,
    pub opacity: f64,
    pub position: OverlayPosition,
    pub scale: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OverlayPosition {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            phase: OverlayPhase::None,
            visible: true,
            opacity: 1.0,
            position: OverlayPosition {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
            },
            scale: 1.0,
        }
    }
}

pub struct OverlayManager {
    current_phase: Arc<RwLock<OverlayPhase>>,
    config: Arc<RwLock<OverlayConfig>>,
    overlay_active: AtomicBool,
    hotkey_enabled: AtomicBool,
}

impl OverlayManager {
    pub fn new() -> Self {
        Self {
            current_phase: Arc::new(RwLock::new(OverlayPhase::None)),
            config: Arc::new(RwLock::new(OverlayConfig::default())),
            overlay_active: AtomicBool::new(true),
            hotkey_enabled: AtomicBool::new(true),
        }
    }

    pub async fn set_phase(&self, phase: OverlayPhase) {
        let mut current = self.current_phase.write().await;
        if *current != phase {
            info!("Overlay phase transition: {:?} -> {:?}", *current, phase);
            *current = phase.clone();

            // Update config based on phase
            let mut config = self.config.write().await;
            config.phase = phase;

            // Adjust overlay settings per phase
            match config.phase {
                OverlayPhase::ChampSelect => {
                    config.opacity = 1.0;
                    config.position = OverlayPosition {
                        x: 0,
                        y: 0,
                        width: 1920,
                        height: 1080,
                    };
                }
                OverlayPhase::Loading => {
                    config.opacity = 0.95;
                    config.position = OverlayPosition {
                        x: 0,
                        y: 0,
                        width: 1920,
                        height: 200,
                    };
                }
                OverlayPhase::InGame => {
                    config.opacity = 0.85;
                    config.position = OverlayPosition {
                        x: 0,
                        y: 0,
                        width: 1920,
                        height: 1080,
                    };
                }
                OverlayPhase::PostGame => {
                    config.opacity = 1.0;
                    config.position = OverlayPosition {
                        x: 0,
                        y: 0,
                        width: 1920,
                        height: 1080,
                    };
                }
                _ => {}
            }
        }
    }

    pub async fn get_phase(&self) -> OverlayPhase {
        self.current_phase.read().await.clone()
    }

    pub async fn get_config(&self) -> OverlayConfig {
        self.config.read().await.clone()
    }

    pub async fn update_config(&self, new_config: OverlayConfig) {
        let mut config = self.config.write().await;
        *config = new_config;
    }

    pub fn toggle_overlay(&self) -> bool {
        let new_state = !self.overlay_active.load(Ordering::SeqCst);
        self.overlay_active.store(new_state, Ordering::SeqCst);
        info!("Overlay toggled: {}", new_state);
        new_state
    }

    pub fn is_overlay_active(&self) -> bool {
        self.overlay_active.load(Ordering::SeqCst)
    }

    pub fn set_hotkey_enabled(&self, enabled: bool) {
        self.hotkey_enabled.store(enabled, Ordering::SeqCst);
    }

    pub fn is_hotkey_enabled(&self) -> bool {
        self.hotkey_enabled.load(Ordering::SeqCst)
    }

    /// Determine overlay phase from LCU gameflow phase
    pub fn phase_from_gameflow(gameflow_phase: &str) -> OverlayPhase {
        match gameflow_phase {
            "Lobby" | "Matchmaking" | "ReadyCheck" | "ChampSelect" => OverlayPhase::ChampSelect,
            "GameStart" | "InProgress" => OverlayPhase::InGame,
            "WaitingForStats" | "PreEndOfGame" | "EndOfGame" => OverlayPhase::PostGame,
            "None" | "GameflowPhase" => OverlayPhase::Launcher,
            _ => OverlayPhase::None,
        }
    }

    /// Determine if we're in loading screen based on LCU event
    pub fn is_loading_screen(event: &serde_json::Value) -> bool {
        event.get("uri")
            .and_then(|v| v.as_str())
            .map(|uri| uri.contains("gameflow") && uri.contains("loading"))
            .unwrap_or(false)
    }
}
