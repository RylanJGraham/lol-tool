# Nexus V2 Setup Guide: API Keys & In-Game Experience

## Part 1: Getting Your API Keys

### 1. RIOT_API_KEY (Required for champion data + player lookup)

**What it does:** Fetches champion/item data from Data Dragon, looks up your match history, and gets player stats.

**How to get it:**

1. Go to **https://developer.riotgames.com/**
2. Log in with your **Riot Games account** (same one you play League with)
3. Click **Dashboard** in the top menu
4. Under **Development API Key**, click **Generate API Key**
5. Copy the key that looks like:
   ```
   RGAPI-abc123de-4567-89f0-abcd-ef1234567890
   ```
   > ⚠️ **Development keys expire every 24 hours.** For a permanent key, you need to apply for a **Production API Key** (free, but requires app description + can take a few days to approve).

6. Paste it in your `.env` file:
   ```
   RIOT_API_KEY=RGAPI-your-key-here
   ```

**Rate limits:**
- Development key: 20 requests / second, 100 requests / 2 minutes
- Production key: 500 requests / 10 seconds, 30,000 requests / 10 minutes

---

### 2. RIOT_REGION (Required — tells the API which server you're on)

**What it does:** Routes API calls to the correct regional server.

**How to find yours:**

| Your Server | Region Code |
|-------------|-------------|
| North America | `na1` |
| Europe West | `euw1` |
| Europe Nordic & East | `eun1` |
| Korea | `kr` |
| Brazil | `br1` |
| Latin America North | `la1` |
| Latin America South | `la2` |
| Oceania | `oc1` |
| Japan | `jp1` |
| Russia | `ru` |
| Turkey | `tr1` |
| Taiwan | `tw2` |
| Southeast Asia | `sg2` |
| Vietnam | `vn2` |
| Thailand | `th2` |
| Philippines | `ph2` |

**To find yours in the League client:**
- Open League → Click your profile (top right)
- Your region is shown next to your summoner name
- OR: look at the login screen — it shows the server name

Paste in `.env`:
```
RIOT_REGION=na1
```

---

### 3. OPENROUTER_KEY (Optional — powers AI draft coach)

**What it does:** Sends your team comp + enemy comp + comfort pool to Google's Gemini model during champ select. It recommends one champion with reasoning.

**How to get it:**

1. Go to **https://openrouter.ai/**
2. Click **Sign Up** (you can use Google/GitHub login)
3. Once logged in, go to **Keys** in the left sidebar
4. Click **Create Key**
5. Name it `nexus-overlay` and copy the key:
   ```
   sk-or-v1-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
   ```
6. You get **$5 free credits** when signing up. Each draft request costs roughly $0.001–$0.002.
7. Paste in `.env`:
   ```
   OPENROUTER_KEY=sk-or-v1-your-key-here
   ```

> If you skip this key, the draft coach simply won't show LLM advice. Everything else works normally.

---

### 4. REDIS (Required for Cloud API caching)

**What it does:** The cloud API caches build data, tier lists, and Elo matrices so they load in <50ms.

**How to install:**

**Windows:**
1. Download from **https://github.com/tporadowski/redis/releases**
2. Extract and run `redis-server.exe`
3. Leave it running in the background

**Mac:**
```bash
brew install redis
brew services start redis
```

**Linux:**
```bash
sudo apt install redis-server
sudo systemctl start redis
```

Default config (no auth needed for local dev):
```
REDIS_HOST=127.0.0.1
REDIS_PORT=6379
REDIS_PASSWORD=
```

---

### Final `.env` File (root of project)

```
RIOT_API_KEY=RGAPI-xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
RIOT_REGION=na1
OPENROUTER_KEY=sk-or-v1-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
```

And `cloud-api/.env`:
```
REDIS_HOST=127.0.0.1
REDIS_PORT=6379
REDIS_PASSWORD=
OPENROUTER_KEY=sk-or-v1-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
PORT=8080
```

---

## Part 2: What You Will See In-Game

### Phase 0: Launcher (Before You Queue)

**What you see:**
- A dark translucent overlay covering your screen
- Large gold text: **"NEXUS"**
- Subtitle: *"Waiting for League of Legends..."*
- Status indicator: `● Connected` or `● Disconnected`
- Hint: *"Press F10 to toggle overlay"*

**What it's doing:**
- Scanning for `League of Legends.exe`
- Watching for the LCU lockfile
- Pre-loading champion/item data from Data Dragon

---

### Phase 1: Champion Select (Draft)

**When it appears:** As soon as you enter champ select (queue pop accepted).

**Layout:**
```
┌─────────────────────────────────────────────────────────────┐
│                    NEXUS DRAFT ANALYZER                     │
│                          47s ⏱                              │
├──────────────────┬────────────────────┬─────────────────────┤
│   YOUR TEAM      │   COMPOSITION      │   ENEMY TEAM        │
│   (Blue)         │   ANALYSIS         │   (Red)             │
│                  │                    │                     │
│  Summoner1       │  AI Coach:         │  Summoner6          │
│  #Ashe ADC       │  "Pick Varus.      │  #Caitlyn ADC       │
│  52% WR          │  They have no      │  48% WR             │
│                  │  engage, you need  │                     │
│  Summoner2       │  range to poke."   │  Summoner7          │
│  #LeeSin JGL     │                    │  #KhaZix JGL        │
│                  ├────────────────────┤                     │
│  Summoner3       │ BUILD: ADC         │  Summoner8          │
│  #Lux MID        │ WR: 52.5%          │  #Zed MID           │
│                  │ Pick: 15.3%        │                     │
│  Summoner4       │ Start: DBlade Potion│ Summoner9          │
│  #Jinx BOT       │ Core: Kraken IE    │  #Malphite TOP      │
│                  │      RFC Runaan    │                     │
│  Summoner5       │ Situational: Mortal│  Summoner10         │
│  #Lulu SUP       │  Reminder GA       │  #Thresh SUP        │
└──────────────────┴────────────────────┴─────────────────────┘
```

**Details:**
- **Timer** turns red when under 10 seconds
- **Your Team** (left, blue): Summoner names, champion IDs, lanes, win rates if cached
- **Enemy Team** (right, red): Same layout
- **Center top:** AI Draft Coach advice (if OpenRouter key is set)
- **Center bottom:** Build preview with item squares labeled "Start", "Core", "Situational"
- Items show as 40×40px boxes with names, color-coded by priority (gold border = rush)

**Keyboard:** `F10` hides/shows the overlay if you want a clear view of bans.

---

### Phase 2: Loading Screen

**When it appears:** After champ select, during the loading screen before the game starts.

**Layout:**
- A black semi-transparent bar (180px tall) across the **top** of your screen
- Title: **"NEXUS PLAYER STATS"**
- 10 compact player cards in a horizontal row

**Each card shows:**
```
┌─────────────────┐
│  SummonerName   │
│    ADC          │
│ ┌──────────┐    │
│ │ Champion │    │
│ │  Icon    │    │
│ └──────────┘    │
│   Gold IV       │
└─────────────────┘
```

- **Left 5 cards** have blue tint (`rgba(74, 144, 217, 0.3)`)
- **Right 5 cards** have red tint (`rgba(217, 74, 74, 0.3)`)
- Champion portrait area shows champion ID placeholder (would load actual icons in production)
- Rank shows if cached from previous games

**Why this matters:** You instantly see who you're against without tabbing to OP.GG.

---

### Phase 3: In-Game (The Main Event)

**When it appears:** As soon as the game starts (minions spawn).

**This is the "steroids" part.** Here's exactly what appears on your screen:

---

#### Top-Left: Win Probability Gauge
```
┌──────────────────┐
│ WIN PROBABILITY  │
│                  │
│     62.3%        │  ← Big number, blue if >50%, red if <50%
│                  │
└──────────────────┘
(200×90px, black semi-transparent background, colored border)
```

**What it means:** Real-time calculation based on:
- Gold difference between teams
- Kill difference
- Dragon/tower/objective control
- Baron/Elder buff status
- Scales toward 50% after 30 minutes (late game normalization)

**Example progression:**
- 5:00 — 55% (you got first blood)
- 12:00 — 38% (enemy got 2 dragons + Rift Herald)
- 22:00 — 72% (your team aced them + Baron)

---

#### Top-Right: Power Spike Comparison
```
┌──────────────────┐
│ POWER SPIKES     │
│                  │
│ Us:    Strong    │  ← Blue text
│ Them:  Moderate  │  ← Red text
└──────────────────┘
```

**What it means:**
- Analyzes each champion's item completion times
- **Very Strong** = 3+ champions hit their item spikes
- **Strong** = 2 champions at power spike
- **Moderate** = 1 champion
- **Weak** = Nobody has completed core items yet

**Use case:** If it says "Us: Strong / Them: Weak" → that's your window to force a fight.

---

#### Top-Center: Jungler Tracker + Objective Priority
```
┌──────────────────────────┐
│    ENEMY JUNGLER         │
│ Predicted: Red Buff      │
│ Gank risk: mid, bot      │  ← Red text if lanes are vulnerable
└──────────────────────────┘
         ↓
┌──────────────────────────┐
│  NEXT: THIRD DRAGON      │  ← Gold banner
└──────────────────────────┘
```

**Jungler Tracker:**
- Predicts enemy jungler's next camp based on game time and last known position
- Early game (0–5 min): Predicts red/blue buff pathing
- Highlights lanes at **gank risk** in red
- Shows **Invade Opportunity** if your team is +2000 gold ahead

**Objective Priority:**
- 0–5 min: `"Farm and establish vision"`
- 5–15 min: `"First Dragon / Rift Herald"`
- 15–20 min: `"Baron setup / Third Dragon"`
- 20+ min: `"Baron Nashor"`
- 35+ min: `"Elder Dragon / Baron / Siege"`

---

#### Bottom-Left: Recommendations Panel
```
┌─────────────────────────────────┐
│  RECOMMENDATIONS                │
│  • Help losing lanes: top, mid  │
│  • Group up - enemy fed player  │
│  • Contest next Dragon          │
│  • Focus on farming             │
└─────────────────────────────────┘
```

**These adapt based on live game state:**
- If you're behind on dragons → `"Contest next one"`
- If a lane is losing heavily → `"Help losing lanes: [lane names]"`
- If enemy has 5+ kills on one player → `"Group up - enemy has strong fed player"`
- If early game (<10 min) → `"Focus on farming. Don't force fights."`
- If late game (>40 min) → `"Don't get caught out alone."`
- If your ADC has good CS → `"Play around your ADC"`

---

#### Bottom-Right: Key Threats Panel
```
┌─────────────────────────────────┐
│  KEY THREATS                    │
│  ⚠ 5.2 KDA with 8 kills        │  ← Orange
│  ⚠ High gold income - scaling  │  ← Yellow
│  ⚠ 3.1 KDA - strong performance│  ← Yellow
└─────────────────────────────────┘
```

**Threat levels:**
- **Critical (red):** KDA ≥ 5.0 with 5+ kills → shutdown priority
- **High (orange):** KDA ≥ 3.0 or 4+ kills
- **Medium (yellow):** Gold efficiency > 400/min

**Shutdown gold** is calculated and shown: e.g., `Shutdown enemy champion (750 gold bounty)`

---

#### Minimap Area: Ward Suggestions
```
                   ┌─────────────┐
                   │  Minimap    │
                   │             │
                   │    🟢       │  ← Green dot: "Dragon pit vision"
                   │       🟢    │  ← Green dot: "Baron pit vision"
                   │             │
                   │  🟢         │  ← Green dot: "Jungle entrance"
                   └─────────────┘
```

**What the green dots mean:**
- Small green circles (8px radius) on the minimap
- Each has a `W` label
- High-priority wards shown brighter
- Timer indicates when ward will expire (~90s)
- **After 5 min:** Dragon pit ward appears
- **After 20 min:** Baron pit ward appears
- **Always:** River control + jungle entrance wards

---

#### Global Status Bar (Top of Screen)
```
┌──────────────────────────────────────────────────────────────┐
│ ● Connected          Nexus Overlay    Patch 14.10 | F10 Toggle│
└──────────────────────────────────────────────────────────────┘
```

Always visible in all phases. Shows LCU connection status and current patch.

---

### Phase 4: Post-Game

**When it appears:** After the Nexus explodes and you return to client.

**Layout:**
```
┌─────────────────────────────────────────────────────────────┐
│                    MATCH SUMMARY                            │
│                                                             │
│                      VICTORY                                │
│                     12 / 3 / 8                              │
│              245 CS | 14200 Gold | Grade: A+                │
│                        +18 LP                               │
├─────────────────────────────────────────────────────────────┤
│  PERFORMANCE STATS        │  FOCUS AREAS                     │
│  Recent WR: 58.3%         │  • Ward more in river            │
│  Total Games: 47          │  • Group before objectives       │
│  Avg KDA: 3.2             │                                  │
│  Status: Stable           │                                  │
│  Best Champion: Ashe      │                                  │
└─────────────────────────────────────────────────────────────┘
```

**What each stat means:**
- **Recent WR:** Your win rate over the last 10 games
- **Total Games:** Games tracked in local SQLite database
- **Avg KDA:** Average (K+A)/D across all tracked games
- **Status:**
  - `Hot Streak` — recent WR > 70%
  - `Stable` — recent WR within 10% of overall WR
  - `Struggling` — recent WR < 40% but overall > 45%
  - `Tilted` — recent WR < 20% (take a break!)
- **Best Champion:** Your highest win rate champion (min 5 games)
- **Focus Areas:** Dynamically generated improvement tips

---

## Quick Start Checklist

```bash
# 1. Get your keys (see Part 1 above)
# 2. Start Redis
redis-server

# 3. Start Cloud API (new terminal)
cd cloud-api
npm install
npm run dev

# 4. Start Overlay (new terminal)
cd ..
npm install
cargo tauri dev

# 5. Open League of Legends and queue up
# 6. Press F10 anytime to toggle the overlay
```

**What you should experience:**
1. Launcher overlay appears with "Waiting for League..."
2. As soon as you accept a queue → Champ Select overlay with team comps + build preview
3. After locking in → Loading screen overlay with all 10 players
4. Game starts → In-game overlay with win probability, jungler tracker, recommendations, threats, ward dots
5. Game ends → Post-game overlay with match summary + performance stats
