use uggo_ugg_api::UggApi;

#[tokio::main]
async fn main() {
    let api_result = UggApi::new(None, Some(std::path::PathBuf::from("C:/Users/rylan/.gemini/antigravity/ugg_cache")));
    let mut api = match api_result {
        Ok(a) => a,
        Err(e) => {
            println!("Failed to create API: {:?}", e);
            return;
        }
    };
    println!("API created. Attempting to fetch data for Ahri...");
    
    let champ = api.find_champ("Ahri");
    println!("Found champ: {:?}", champ.name);
    
    let stats = api.get_stats(
        champ,
        ugg_types::mappings::Role::Mid,
        ugg_types::mappings::Region::World,
        ugg_types::mappings::Mode::Normal,
        ugg_types::mappings::Build::Recommended,
    );
    
    match stats {
        Ok((overview, _role)) => {
            let winrate = (overview.matches() as f64 - (overview.matches() - overview.abilities().wins) as f64) / overview.matches() as f64; 
            // Wait, overview.abilities() has wins? But I can just do `overview.matches()` and wait, `overview` has `Default(OverviewData)` which has `wins`! 
            // We can match on `overview` to get wins!
            println!("Got stats overview! Matches: {}", overview.matches());
        }
        Err(e) => println!("Error fetching stats: {:?}", e),
    }
}
