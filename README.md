# Nexus V2 - "Professor on Steroids"

A **production-grade League of Legends companion** built with Rust/Tauri. Think *Professor.gg* meets *Porofessor* meets *OP.GG* — all in one zero-detection overlay.

## What Makes This "On Steroids"

| Feature | Professor | Nexus V2 |
|---------|-----------|----------|
| Live overlay | ✅ | ✅ (Canvas 2D, 60 FPS) |
| Build recommendations | ✅ | ✅ + Dynamic adaptation |
| Runes | ✅ | ✅ + Auto-import |
| Team comp analysis | ✅ | ✅ + AI draft coach |
| Post-game stats | ✅ | ✅ + Tilt detection |
| **Win probability** | ❌ | ✅ (Real-time) |
| **Power spike alerts** | ❌ | ✅ |
| **Jungle tracking** | ❌ | ✅ (Predicted pathing) |
| **Ward recommendations** | ❌ | ✅ (Heatmap + timers) |
| **Fog of war prediction** | ❌ | ✅ (ONNX ML model) |
| **Counter pick database** | ❌ | ✅ (Cloud API) |
| **Live game analysis** | ❌ | ✅ (Objective priority, threats) |
| **Tilt/mood detection** | ❌ | ✅ (Recent WR tracking) |
| **AI draft advice** | ❌ | ✅ (OpenRouter LLM) |
| **Local match history** | ❌ | ✅ (SQLite database) |

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                    Tauri Binary (nexus.exe)                  │
│  ┌──────────────────────────────────────────────────────┐   │
│  │              Rust Backend (Tokio Runtime)             │   │
│  │  ┌────────────┐ ┌────────────┐ ┌──────────────────┐  │   │
│  │  │ LCU Client │ │  Riot API  │ │   Game Analyzer  │  │   │
│  │  │ (WebSocket)│ │  (REST)    │ │  (Win prob, etc) │  │   │
│  │  └─────┬──────┘ └─────┬──────┘ └────────┬─────────┘  │   │
│  │  ┌─────┴──────────────┴──────────────────┴─────────┐  │   │
│  │  │              State Manager (Phase Router)        │  │   │
│  │  └─────┬────────────────────┬─────────────┬────────┘  │   │
│  │  ┌─────┴──────┐  ┌──────────┴──────┐  ┌──┴────────┐  │   │
│  │  │Build Engine│  │  ONNX Runtime   │  │  Database │  │   │
│  │  │(Item recs) │  │  (FOW predict)  │  │ (SQLite)  │  │   │
│  │  └────────────┘  └─────────────────┘  └───────────┘  │   │
│  └──────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────┐   │
│  │         React Frontend (Single Canvas, 60 FPS)       │   │
│  │  ┌────────────┐ ┌──────────┐ ┌──────────┐            │   │
│  │  │Champ Select│ │ In-Game  │ │ PostGame │            │   │
│  │  │  Overlay   │ │  Overlay │ │  Overlay │            │   │
│  │  └────────────┘ └──────────┘ └──────────┘            │   │
│  └──────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────┐   │
│  │         DXGI Overlay Window (Windows API)            │   │
│  │     WS_EX_LAYERED | WS_EX_TRANSPARENT (no TOOLWIN)   │   │
│  └──────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
                              │
              ┌───────────────┼───────────────┐
              ▼               ▼               ▼
       ┌──────────┐   ┌──────────┐   ┌──────────────┐
       │Riot Games│   │Cloud API │   │OpenRouter LLM│
       │  (LCU)   │   │(Fastify) │   │ (Gemini)     │
       └──────────┘   └──────────┘   └──────────────┘
```

## Modules

### Rust Backend (`src-tauri/src/`)

| Module | Purpose |
|--------|---------|
| `main.rs` | Tauri setup, command handlers, state management |
| `lcu_client.rs` | WebSocket connection to League Client (lockfile discovery, auto-reconnect) |
| `api_client.rs` | Riot Games API client (summoner lookup, match history, live game) |
| `champion_data.rs` | Data Dragon integration (champions, items, runes, spells) |
| `build_engine.rs` | Item/rune/summoner spell recommendation engine |
| `game_analyzer.rs` | Real-time analysis (win probability, power spikes, threats, objectives) |
| `state_manager.rs` | Central state machine routing between game phases |
| `overlay_manager.rs` | Overlay phase control (Launcher → ChampSelect → Loading → InGame → PostGame) |
| `overlay_window.rs` | DXGI Direct2D overlay window (Vanguard-safe window styles) |
| `onnx_model.rs` | CPU-only ONNX inference for fog-of-war prediction |
| `memory_jitter.rs` | Anti-fingerprint memory allocation jitter |
| `database.rs` | SQLite local database for match history & performance tracking |

### React Frontend (`src/`)

| File | Purpose |
|------|---------|
| `App.tsx` | Phase router + 60 FPS canvas renderer |
| `App.css` | Pointer-events: none, transparent background |

**Canvas Renderers (all in `App.tsx`):**
- **Launcher**: Connection status, waiting screen
- **Champ Select**: Team comps, draft advice, build preview, timer
- **Loading**: All 10 player stats compact overlay
- **In-Game**: Win probability, power spikes, jungle tracking, key threats, recommendations, ward suggestions, objective priority
- **Post-Game**: Match result, KDA, LP change, performance stats, tilt status

### Cloud API (`cloud-api/`)

| Endpoint | Purpose |
|----------|---------|
| `POST /api/v2/builds` | Store build data |
| `GET /api/v2/builds/:champion_id/:lane` | Retrieve champion builds |
| `POST /api/v2/counters` | Store counter-pick data |
| `GET /api/v2/counters/:champion_id/:lane` | Get counter picks |
| `GET /api/v2/meta/tierlist/:lane` | Meta tier list per lane |
| `POST /api/v1/match/initialize` | Match init with FOW prior + LLM advice |
| `POST/GET /api/v2/player/:id/stats` | Player stat caching |

## Features in Detail

### 1. Champion Select (Draft Phase)
- **Team comp analysis**: Shows your team vs enemy team with lane assignments
- **Counter pick database**: Cloud-synced counter pick recommendations
- **AI Draft Coach**: OpenRouter LLM (Gemini 1.5 Flash) recommends champions from your comfort pool with reasoning
- **Build preview**: Shows starting items, core build, situational items, runes, and skill order before the game starts
- **Timer**: Countdown with color warning when low on time

### 2. Loading Screen
- **Player stat cards**: All 10 players shown in a compact horizontal row
- **Rank display**: Shows rank/WR for known players
- **Lane indicators**: Clear lane assignments
- **Champion icons**: Champion portrait placeholders

### 3. In-Game Overlay
- **Win Probability**: Real-time calculation based on gold diff, kills, objectives, baron/elder
- **Power Spikes**: "Us: Strong / Them: Weak" indicator based on item completions and champion scaling
- **Jungle Tracker**: Predicted enemy jungler position, gank risk lanes, invade opportunities
- **Key Threats**: Top 3 dangerous enemies with shutdown bounties
- **Recommendations**: Context-aware tips ("Help losing lanes", "Group for Baron", etc.)
- **Ward Suggestions**: Green circles on minimap showing optimal ward spots with priority levels
- **Objective Priority**: "NEXT: Baron Nashor" or "NEXT: Third Dragon"
- **Build Adaptation**: Situational items update based on who's fed on enemy team

### 4. Post-Game Analysis
- **Match result**: Victory/Defeat with LP change
- **Performance grade**: Internal grading based on role expectations
- **Recent stats**: Win rate over last N games, total games, average KDA
- **Tilt detection**: "Stable", "Hot Streak", "Struggling", or "Tilted" based on recent performance vs overall
- **Best champion**: Your highest WR champion
- **Improvement areas**: Focus points for climbing

### 5. Anti-Detection Architecture
- **Single process**: No child processes ever
- **DXGI overlay**: No `WS_EX_TOOLWINDOW`, only `WS_EX_LAYERED | WS_EX_TRANSPARENT`
- **No memory access**: Never touches League process memory
- **No input hooks**: No `SetWindowsHookEx`, `SendInput`, etc.
- **WebSocket only**: Zero polling of LCU REST API
- **Canvas-only frontend**: Zero DOM nodes, single `<canvas>` element
- **Memory jitter**: Random allocations every 30-90 seconds
- **EV signing ready**: Build script includes `signtool` integration

## Prerequisites

### Development
- [Rust](https://rustup.rs/) latest stable
- [Node.js](https://nodejs.org/) >= 18
- [Tauri CLI](https://tauri.app): `cargo install tauri-cli`
- Windows 10/11 (for DXGI overlay)
- ONNX model file: `src-tauri/models/fow_predictor.onnx` (optional, uses default if missing)

### Environment Variables
Create `.env` in project root:
```
RIOT_API_KEY=RGAPI-xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
RIOT_REGION=na1
OPENROUTER_KEY=sk-or-v1-xxxxxxxx
```

### Production
- EV Code Signing Certificate
- Windows SDK (`signtool.exe`)
- Redis server (for cloud API)

## Development

```bash
# Install frontend deps
npm install

# Run in dev mode
cargo tauri dev

# Debug with logging
RUST_LOG=debug cargo tauri dev
```

## Production Build

```bash
# Build release binary
cargo tauri build --release

# Sign with EV certificate
.\scripts\sign.bat

# Verify signature
signtool verify /pa /v .\src-tauri\target\release\nexus.exe
```

## Cloud API Setup

```bash
cd cloud-api
npm install
cp .env.example .env
# Edit .env with your keys

npm run dev    # Development
npm start      # Production
```

## Testing

```powershell
# Run full test suite (Administrator required)
.\scripts\test_runner.ps1

# Manual Practice Tool validation:
# 1. Launch Practice Tool
# 2. Start Nexus overlay
# 3. Test each phase (champ select, loading, in-game, post-game)
# 4. Check Vanguard logs after 60+ minutes
```

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `F10` | Toggle overlay visibility |

## Project Structure

```
nexus-v2/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs              # Entry point + Tauri commands
│   │   ├── lcu_client.rs        # LCU WebSocket client
│   │   ├── api_client.rs        # Riot API + Data Dragon
│   │   ├── champion_data.rs     # Champion/item/rune database
│   │   ├── build_engine.rs      # Build recommendation engine
│   │   ├── game_analyzer.rs     # Real-time game analysis
│   │   ├── state_manager.rs     # Game phase state machine
│   │   ├── overlay_manager.rs   # Overlay phase controller
│   │   ├── overlay_window.rs    # DXGI D2D overlay window
│   │   ├── onnx_model.rs        # ONNX CPU inference
│   │   ├── memory_jitter.rs     # Anti-fingerprint allocator
│   │   └── database.rs          # SQLite match history
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/
│   ├── App.tsx                  # Canvas renderer (all phases)
│   ├── App.css
│   ├── main.tsx
│   └── index.html
├── cloud-api/
│   ├── src/
│   │   ├── index.ts             # Fastify server
│   │   └── redis_cache.ts       # Redis wrapper
│   ├── package.json
│   └── .env.example
├── scripts/
│   ├── test_runner.ps1          # Vanguard detection tests
│   └── sign.bat                 # EV signing script
└── README.md
```

## Safety & Compliance

This tool operates entirely via:
- **LCU WebSocket** (same API the official client uses)
- **Riot Games API** (public developer API)
- **Passive overlay rendering** (no input interception)

It does NOT:
- Read/write League process memory
- Inject DLLs or code
- Simulate mouse/keyboard input
- Use kernel drivers
- Poll the LCU REST API aggressively

For distribution, submit your signed binary to [Riot's 3rd-party tool whitelist](https://support-riotgames.com/hc/en-us/requests/new?ticket_form_id=694150).

## License

MIT - For educational and competitive improvement purposes.
