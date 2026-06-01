import type { FastifyRedis } from '@fastify/redis';

export class RedisCache {
  private redis: FastifyRedis;
  private defaultTtl: number;

  constructor(redis: FastifyRedis, defaultTtlSeconds: number = 3600) {
    this.redis = redis;
    this.defaultTtl = defaultTtlSeconds;
  }

  async get<T>(key: string): Promise<T | null> {
    const value = await this.redis.get(key);
    if (!value) return null;
    try {
      return JSON.parse(value) as T;
    } catch {
      return null;
    }
  }

  async set<T>(key: string, value: T, ttlSeconds?: number): Promise<void> {
    const serialized = JSON.stringify(value);
    const ttl = ttlSeconds ?? this.defaultTtl;
    await this.redis.setex(key, ttl, serialized);
  }

  async del(key: string): Promise<void> {
    await this.redis.del(key);
  }

  async exists(key: string): Promise<boolean> {
    const result = await this.redis.exists(key);
    return result === 1;
  }

  // Increment a counter (useful for rate limiting)
  async incr(key: string, ttlSeconds?: number): Promise<number> {
    const count = await this.redis.incr(key);
    if (count === 1) {
      await this.redis.expire(key, ttlSeconds ?? this.defaultTtl);
    }
    return count;
  }

  // Get multiple keys at once
  async mget<T>(keys: string[]): Promise<(T | null)[]> {
    const values = await this.redis.mget(keys);
    return values.map((v) => {
      if (!v) return null;
      try {
        return JSON.parse(v) as T;
      } catch {
        return null;
      }
    });
  }

  // Set multiple keys at once
  async mset<T>(entries: Record<string, T>, ttlSeconds?: number): Promise<void> {
    const pipeline = this.redis.pipeline();
    for (const [key, value] of Object.entries(entries)) {
      pipeline.setex(key, ttlSeconds ?? this.defaultTtl, JSON.stringify(value));
    }
    await pipeline.exec();
  }
}
