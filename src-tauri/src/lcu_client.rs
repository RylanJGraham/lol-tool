use tokio_tungstenite::{connect_async, tungstenite::Message};
use futures_util::StreamExt;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;
use tracing::{info, warn, error};

#[derive(Error, Debug)]
pub enum LcuError {
    #[error("Lockfile not found")]
    LockfileNotFound,
    #[error("WebSocket error: {0}")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid lockfile format")]
    InvalidLockfile,
}

pub struct LcuClient {
    ws_url: String,
    auth_header: String,
}

impl LcuClient {
    /// Find League lockfile and parse connection info
    pub async fn discover() -> Result<Self, LcuError> {
        let local_app_data = std::env::var("LOCALAPPDATA")
            .unwrap_or_else(|_| r"C:\Users\Default\AppData\Local".to_string());

        let paths = [
            PathBuf::from(r"C:\Riot Games\League of Legends\lockfile"),
            PathBuf::from(r"D:\Riot Games\League of Legends\lockfile"),
            PathBuf::from(r"E:\Riot Games\League of Legends\lockfile"),
            PathBuf::from(r"C:\ProgramData\Riot Games\League of Legends\lockfile"),
            PathBuf::from(format!(r"{}\Riot Games\League of Legends\lockfile", local_app_data)),
        ];

        for path in paths {
            if path.exists() {
                info!("Found lockfile at: {:?}", path);
                let content = fs::read_to_string(&path)?;
                let parts: Vec<&str> = content.split(':').collect();
                if parts.len() >= 4 {
                    let _process = parts[0];
                    let _pid = parts[1];
                    let port = parts[2];
                    let password = parts[3];
                    let protocol = parts.get(4).unwrap_or(&"https");

                    let ws_protocol = if *protocol == "https" { "wss" } else { "ws" };

                    return Ok(Self {
                        ws_url: format!("{}://127.0.0.1:{}/", ws_protocol, port),
                        auth_header: format!("Basic {}", base64::encode(format!("riot:{}", password))),
                    });
                } else {
                    return Err(LcuError::InvalidLockfile);
                }
            }
        }
        Err(LcuError::LockfileNotFound)
    }

    /// Connect to LCU WebSocket with automatic reconnection
    pub async fn connect_with_backoff(&self) -> impl StreamExt<Item = Result<Value, LcuError>> + '_ {
        let mut backoff = 100u64; // ms
        let max_backoff = 5000u64;

        async_stream::stream! {
            loop {
                info!("Attempting LCU WebSocket connection...");
                match self.connect_once().await {
                    Ok(mut stream) => {
                        backoff = 100; // reset on success
                        info!("LCU WebSocket connected successfully");
                        while let Some(msg) = stream.next().await {
                            match msg {
                                Ok(Message::Text(text)) => {
                                    if let Ok(json) = serde_json::from_str::<Value>(&text) {
                                        yield Ok(json);
                                    }
                                }
                                Ok(Message::Close(frame)) => {
                                    warn!("LCU WebSocket closed: {:?}", frame);
                                    break;
                                }
                                Err(e) => {
                                    error!("LCU WebSocket error: {}", e);
                                    yield Err(LcuError::WebSocket(e));
                                    break;
                                }
                                _ => {}
                            }
                        }
                    }
                    Err(e) => {
                        error!("LCU connection failed: {}", e);
                        yield Err(e);
                    }
                }

                // Exponential backoff before reconnect
                warn!("Reconnecting in {}ms...", backoff);
                tokio::time::sleep(tokio::time::Duration::from_millis(backoff)).await;
                backoff = std::cmp::min(backoff * 2, max_backoff);
            }
        }
    }

    async fn connect_once(&self) -> Result<impl StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>>, LcuError> {
        let mut request = tokio_tungstenite::tungstenite::client::IntoClientRequest::into_client_request(self.ws_url.clone())?;
        request.headers_mut().insert(
            "Authorization",
            self.auth_header.parse().map_err(|_| LcuError::InvalidLockfile)?
        );

        // Accept Riot's self-signed localhost certificate
        let tls_connector = native_tls::TlsConnector::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|_| LcuError::InvalidLockfile)?; // Map to existing error for simplicity
            
        let connector = tokio_tungstenite::Connector::NativeTls(tls_connector);

        let (mut stream, _) = tokio_tungstenite::connect_async_tls_with_config(
            request,
            None,
            false,
            Some(connector),
        ).await?;
        
        // Subscribe to all LCU events using WAMP protocol
        use futures_util::SinkExt;
        stream.send(tokio_tungstenite::tungstenite::Message::Text("[5, \"OnJsonApiEvent\"]".to_string())).await?;
        
        Ok(stream)
    }
}

// Simple base64 encoder for auth header
mod base64 {
    pub fn encode(input: String) -> String {
        let mut result = String::new();
        let bytes = input.as_bytes();
        let base64_chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        
        for chunk in bytes.chunks(3) {
            let mut buf = [0u8; 3];
            for (i, &b) in chunk.iter().enumerate() {
                buf[i] = b;
            }
            
            let b = ((buf[0] as u32) << 16) | ((buf[1] as u32) << 8) | (buf[2] as u32);
            result.push(base64_chars[((b >> 18) & 0x3F) as usize] as char);
            result.push(base64_chars[((b >> 12) & 0x3F) as usize] as char);
            
            if chunk.len() > 1 {
                result.push(base64_chars[((b >> 6) & 0x3F) as usize] as char);
            } else {
                result.push('=');
            }
            
            if chunk.len() > 2 {
                result.push(base64_chars[(b & 0x3F) as usize] as char);
            } else {
                result.push('=');
            }
        }
        
        result
    }
}
