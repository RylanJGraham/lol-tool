use rand::{Rng, SeedableRng};
use std::time::Duration;
use tokio::time;
use tracing::{debug, info};

/// Start background task that allocates and deallocates random-sized buffers
/// to avoid static memory fingerprinting by anti-cheat heuristics.
pub async fn start_memory_jitter() {
    info!("Memory jitter task started");

    let mut rng = rand::rngs::StdRng::from_entropy();
    let mut held_allocations: Vec<Vec<u8>> = Vec::new();

    loop {
        // Random interval between 30-90 seconds
        let interval_secs = rng.gen_range(30..90);
        time::sleep(Duration::from_secs(interval_secs)).await;

        // Random allocation size (100KB - 2MB)
        let size = rng.gen_range(100 * 1024..2 * 1024 * 1024);

        // Allocate buffer and write semi-random data to ensure pages are committed
        let mut buffer = vec![0u8; size];
        for chunk in buffer.chunks_exact_mut(4096) {
            let val = rng.gen::<u8>();
            chunk[0] = val;
        }

        held_allocations.push(buffer);
        debug!("Allocated {} bytes, total held: {}", size, held_allocations.len());

        // Randomly release some older allocations (20-50% chance per cycle)
        if !held_allocations.is_empty() && rng.gen_bool(0.35) {
            let release_count = rng.gen_range(1..=held_allocations.len().min(3));
            for _ in 0..release_count {
                held_allocations.remove(rng.gen_range(0..held_allocations.len()));
            }
            debug!("Released {} buffers, remaining: {}", release_count, held_allocations.len());
        }

        // Cap total held allocations to prevent unbounded growth
        if held_allocations.len() > 20 {
            let drain = held_allocations.len() - 20;
            held_allocations.drain(0..drain);
            debug!("Drained {} old buffers to cap memory usage", drain);
        }

        // Hold for 100-500ms then optionally sleep before next cycle
        let hold_ms = rng.gen_range(100..500);
        time::sleep(Duration::from_millis(hold_ms)).await;
    }
}
