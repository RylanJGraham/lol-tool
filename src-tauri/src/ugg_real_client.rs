use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};
use uggo_ugg_api::UggApi;
use ugg_types::mappings::{Role, Region, Mode, Build};
use ugg_types::overview::Overview;
use ugg_types::matchups::MatchupData;

struct FetchRequest {
    champ_name: String,
    role: Role,
    reply: oneshot::Sender<Result<(Overview, MatchupData), String>>,
}

pub struct UggRealClient {
    sender: mpsc::Sender<FetchRequest>,
}

impl UggRealClient {
    pub fn new(cache_dir: PathBuf) -> Result<Self, String> {
        let (tx, mut rx) = mpsc::channel::<FetchRequest>(32);

        // Spawn a dedicated OS thread because UggApi is !Send (contains RefCell)
        std::thread::spawn(move || {
            let mut api = match UggApi::new(None, Some(cache_dir)) {
                Ok(a) => a,
                Err(e) => {
                    tracing::error!("Failed to init UGG API in worker thread: {:?}", e);
                    return;
                }
            };

            while let Some(req) = rx.blocking_recv() {
                let champ = api.find_champ(&req.champ_name).clone();
                
                let mut actual_role = req.role;
                let mut stats = api.get_stats(
                    &champ,
                    actual_role,
                    Region::World,
                    Mode::Normal,
                    Build::Recommended,
                );

                if stats.is_err() && req.role == Role::None {
                    for r in [Role::Top, Role::Mid, Role::Jungle, Role::ADCarry, Role::Support] {
                        if let Ok(s) = api.get_stats(&champ, r, Region::World, Mode::Normal, Build::Recommended) {
                            stats = Ok(s);
                            actual_role = r;
                            break;
                        }
                    }
                }

                let matchups = api.get_matchups(
                    &champ,
                    actual_role,
                    Region::World,
                    Mode::Normal,
                );

                let res = match (stats, matchups) {
                    (Ok((overview, _)), Ok((matchups, _))) => Ok((overview, matchups)),
                    (Err(e), _) => Err(format!("Stats error: {:?}", e)),
                    (_, Err(e)) => Err(format!("Matchups error: {:?}", e)),
                };

                let _ = req.reply.send(res);
            }
        });

        Ok(Self { sender: tx })
    }

    pub async fn fetch_champion_data(
        &self,
        champ_name: &str,
        role: Role,
    ) -> Result<(Overview, MatchupData), String> {
        let (tx, rx) = oneshot::channel();
        self.sender
            .send(FetchRequest {
                champ_name: champ_name.to_string(),
                role,
                reply: tx,
            })
            .await
            .map_err(|_| "UGG worker thread died".to_string())?;

        rx.await.map_err(|_| "Failed to receive from UGG worker".to_string())?
    }
}
