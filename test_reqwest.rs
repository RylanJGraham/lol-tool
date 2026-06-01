
use serde_json::json;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().unwrap();
    let api_key = "YOUR_OPENROUTER_API_KEY";
    
    let request = json!({
        "model": "google/gemini-3.5-flash",
        "messages": [
            { "role": "system", "content": "You are a Challenger League of Legends coach reviewing a live draft. Output ONLY valid JSON matching this exact schema: {\"overall_advice\": \"...\"}" },
            { "role": "user", "content": "Analyze the draft." }
        ],
        "max_tokens": 4000,
        "max_completion_tokens": 4000,
        "temperature": 0.65,
        "response_format": { "type": "json_object" }
    });

    match client.post("https://openrouter.ai/api/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .header("HTTP-Referer", "https://nexus-overlay.gg")
        .header("X-Title", "Nexus Overlay")
        .json(&request)
        .send().await {
            Ok(resp) => {
                println!("Status: {}", resp.status());
                println!("Body: {}", resp.text().await.unwrap());
            },
            Err(e) => println!("Reqwest error: {}", e)
        }
}
