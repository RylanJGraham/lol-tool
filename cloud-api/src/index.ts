import Fastify from 'fastify';
import redis from '@fastify/redis';
import rateLimit from '@fastify/rate-limit';
import axios from 'axios';
import dotenv from 'dotenv';

dotenv.config();

const fastify = Fastify({ logger: true });

// Rate limiting per summoner
await fastify.register(rateLimit, {
  max: 20,
  timeWindow: '1 minute',
  keyGenerator: (req) => (req.headers['x-summoner-id'] as string) || req.ip,
});

// Redis for caching
await fastify.register(redis, {
  host: process.env.REDIS_HOST || '127.0.0.1',
  port: parseInt(process.env.REDIS_PORT || '6379', 10),
  password: process.env.REDIS_PASSWORD || undefined,
});

// ==================== HEALTH ====================
fastify.get('/health', async (_request, reply) => {
  return reply.send({ status: 'ok', version: '2.0.0', timestamp: new Date().toISOString() });
});

// ==================== BUILD DATABASE ====================

interface BuildEntry {
  champion_id: number;
  lane: string;
  item_order: number[];
  runes: {
    primary_path: number;
    secondary_path: number;
    keystones: number[];
    primary_slots: number[];
    secondary_slots: number[];
    stat_shards: number[];
  };
  summoner_spells: number[];
  skill_order: string[];
  win_rate: number;
  pick_rate: number;
  sample_size: number;
  patch: string;
  tier: string;
}

interface CounterEntry {
  champion_id: number;
  counter_id: number;
  lane: string;
  win_rate: number;
  sample_size: number;
  patch: string;
}

// Submit build data (from client telemetry or data aggregation)
fastify.post('/api/v2/builds', async (request, reply) => {
  const build = request.body as BuildEntry;
  const key = `build:${build.patch}:${build.champion_id}:${build.lane}:${build.tier}`;

  await fastify.redis.setex(key, 604800, JSON.stringify(build));
  fastify.log.info(`Stored build for champion ${build.champion_id} ${build.lane}`);

  return { success: true, key };
});

// Get builds for a champion
fastify.get('/api/v2/builds/:champion_id/:lane', async (request, reply) => {
  const params = request.params as { champion_id: string; lane: string };
  const query = request.query as { patch?: string; tier?: string };
  const patch = query.patch || '14.10';
  const tier = query.tier || 'platinum_plus';

  const key = `build:${patch}:${params.champion_id}:${params.lane}:${tier}`;
  const cached = await fastify.redis.get(key);

  if (cached) {
    return { build: JSON.parse(cached), cached: true };
  }

  // Return default build if none cached
  const defaultBuild: BuildEntry = {
    champion_id: parseInt(params.champion_id),
    lane: params.lane,
    item_order: [1055, 3006, 6671, 3031, 3085, 3036, 3026],
    runes: {
      primary_path: 8000,
      secondary_path: 8200,
      keystones: [8005],
      primary_slots: [9101, 9111, 8014],
      secondary_slots: [8446, 8473],
      stat_shards: [5005, 5008, 5002],
    },
    summoner_spells: [4, 7],
    skill_order: ['Q', 'W', 'E', 'Q', 'Q', 'R', 'Q', 'E', 'Q', 'E', 'R', 'E', 'E', 'W', 'W', 'R', 'W', 'W'],
    win_rate: 52.0,
    pick_rate: 15.0,
    sample_size: 10000,
    patch,
    tier,
  };

  await fastify.redis.setex(key, 604800, JSON.stringify(defaultBuild));
  return { build: defaultBuild, cached: false };
});

// ==================== COUNTER PICKS ====================

fastify.post('/api/v2/counters', async (request, reply) => {
  const counter = request.body as CounterEntry;
  const key = `counter:${counter.patch}:${counter.champion_id}:${counter.lane}`;

  let counters: CounterEntry[] = [];
  const existing = await fastify.redis.get(key);
  if (existing) {
    counters = JSON.parse(existing);
  }

  counters.push(counter);
  counters.sort((a, b) => b.win_rate - a.win_rate);
  counters = counters.slice(0, 10);

  await fastify.redis.setex(key, 604800, JSON.stringify(counters));
  return { success: true };
});

fastify.get('/api/v2/counters/:champion_id/:lane', async (request, reply) => {
  const params = request.params as { champion_id: string; lane: string };
  const query = request.query as { patch?: string };
  const patch = query.patch || '14.10';

  const key = `counter:${patch}:${params.champion_id}:${params.lane}`;
  const cached = await fastify.redis.get(key);

  if (cached) {
    return { counters: JSON.parse(cached), cached: true };
  }

  // Generate synthetic counter data
  const defaultCounters: CounterEntry[] = [
    { champion_id: parseInt(params.champion_id), counter_id: 51, lane: params.lane, win_rate: 0.58, sample_size: 2500, patch },
    { champion_id: parseInt(params.champion_id), counter_id: 22, lane: params.lane, win_rate: 0.55, sample_size: 3000, patch },
    { champion_id: parseInt(params.champion_id), counter_id: 236, lane: params.lane, win_rate: 0.53, sample_size: 4200, patch },
  ];

  await fastify.redis.setex(key, 604800, JSON.stringify(defaultCounters));
  return { counters: defaultCounters, cached: false };
});

// ==================== META / TIER LISTS ====================

fastify.get('/api/v2/meta/tierlist/:lane', async (request, reply) => {
  const params = request.params as { lane: string };
  const query = request.query as { patch?: string; tier?: string };
  const patch = query.patch || '14.10';
  const tier = query.tier || 'platinum_plus';

  const key = `meta:tierlist:${patch}:${params.lane}:${tier}`;
  const cached = await fastify.redis.get(key);

  if (cached) {
    return { tierlist: JSON.parse(cached), cached: true };
  }

  // Synthetic tier list
  const tierlist = [
    { champion_id: 238, tier: 'S+', win_rate: 54.2, pick_rate: 18.5, ban_rate: 32.1 },
    { champion_id: 64, tier: 'S', win_rate: 52.8, pick_rate: 22.3, ban_rate: 15.4 },
    { champion_id: 99, tier: 'A+', win_rate: 51.5, pick_rate: 12.1, ban_rate: 5.2 },
    { champion_id: 22, tier: 'A', win_rate: 50.8, pick_rate: 15.6, ban_rate: 3.1 },
    { champion_id: 51, tier: 'A', win_rate: 50.2, pick_rate: 14.2, ban_rate: 2.8 },
  ];

  await fastify.redis.setex(key, 259200, JSON.stringify(tierlist));
  return { tierlist, cached: false };
});

// ==================== PLAYER STATS ====================

fastify.get('/api/v2/player/:summoner_id/stats', async (request, reply) => {
  const params = request.params as { summoner_id: string };
  const key = `player:${params.summoner_id}:stats`;

  const cached = await fastify.redis.get(key);
  if (cached) {
    return { stats: JSON.parse(cached), cached: true };
  }

  return { stats: null, cached: false };
});

fastify.post('/api/v2/player/:summoner_id/stats', async (request, reply) => {
  const params = request.params as { summoner_id: string };
  const stats = request.body;
  const key = `player:${params.summoner_id}:stats`;

  await fastify.redis.setex(key, 86400, JSON.stringify(stats));
  return { success: true };
});

// ==================== MATCH INITIALIZE (from original) ====================

fastify.post('/api/v1/match/initialize', async (request, reply) => {
  const body = request.body as {
    summoner_id: string;
    elo: string;
    champ_select_timer: number;
    my_team?: string[];
    enemy_team?: string[];
    comfort_pool?: string[];
  };

  const { summoner_id, elo, champ_select_timer, my_team, enemy_team, comfort_pool } = body;

  if (!summoner_id || !elo) {
    return reply.status(400).send({ error: 'Missing summoner_id or elo' });
  }

  let fowPrior: number[][] | null = null;
  const cached = await fastify.redis.get(`elo:${elo}:fow_prior`);
  if (cached) {
    try {
      fowPrior = JSON.parse(cached);
      fastify.log.info(`Cache hit for elo:${elo}:fow_prior`);
    } catch {
      fastify.log.warn('Failed to parse cached FOW prior, regenerating');
    }
  }

  if (!fowPrior) {
    fowPrior = generateDefaultMatrix(elo);
    await fastify.redis.setex(`elo:${elo}:fow_prior`, 604800, JSON.stringify(fowPrior));
    fastify.log.info(`Generated and cached FOW prior for elo:${elo}`);
  }

  let llmAdvice: string | null = null;
  if (champ_select_timer > 45 && my_team && enemy_team && comfort_pool) {
    llmAdvice = await getLLMDraftAdvice({ my_team, enemy_team, comfort_pool });
  }

  return {
    summoner_id,
    elo,
    fow_prior: fowPrior,
    llm_draft_advice: llmAdvice,
    timestamp: new Date().toISOString(),
  };
});

// ==================== LLM DRAFT ADVICE ====================

async function getLLMDraftAdvice(data: {
  my_team: string[];
  enemy_team: string[];
  comfort_pool: string[];
}): Promise<string | null> {
  const apiKey = process.env.OPENROUTER_KEY;
  if (!apiKey) {
    fastify.log.warn('OPENROUTER_KEY not set, skipping LLM advice');
    return null;
  }

  try {
    const response = await axios.post(
      'https://openrouter.ai/api/v1/chat/completions',
      {
        model: 'google/gemini-1.5-flash',
        messages: [
          {
            role: 'user',
            content: `You are a Challenger-tier League of Legends draft coach. Given my team: ${data.my_team.join(', ')}, enemy team: ${data.enemy_team.join(', ')}, my comfort pool: ${data.comfort_pool.join(', ')}. Recommend ONE champion from my comfort pool and explain why in 2 sentences.`,
          },
        ],
        max_tokens: 150,
        temperature: 0.3,
      },
      {
        headers: {
          Authorization: `Bearer ${apiKey}`,
          'Content-Type': 'application/json',
        },
        timeout: 25000,
      }
    );

    const content = response.data?.choices?.[0]?.message?.content;
    if (typeof content === 'string') {
      return content;
    }
    return null;
  } catch (error) {
    if (axios.isAxiosError(error)) {
      fastify.log.error(`LLM timeout or error: ${error.message}`);
    } else {
      fastify.log.error('LLM unknown error:', error);
    }
    return null;
  }
}

function generateDefaultMatrix(elo: string): number[][] {
  const baseProb = elo.toLowerCase().startsWith('challenger')
    ? 0.65
    : elo.toLowerCase().startsWith('diamond')
    ? 0.6
    : elo.toLowerCase().startsWith('platinum')
    ? 0.55
    : elo.toLowerCase().startsWith('gold')
    ? 0.5
    : 0.45;

  return Array(10)
    .fill(null)
    .map(() => Array(10).fill(baseProb));
}

// Start server
const PORT = parseInt(process.env.PORT || '8080', 10);
fastify.listen({ port: PORT, host: '0.0.0.0' }, (err) => {
  if (err) {
    fastify.log.error(err);
    process.exit(1);
  }
  console.log(`Nexus Cloud API v2.0 ready on :${PORT}`);
});
