export interface TeamMember {
  summoner_id: string;
  summoner_name: string;
  champion_id: number;
  champion_name: string;
  lane: string;
  team_id: number;
  spell1_id: number;
  spell2_id: number;
  rank?: string;
  win_rate?: number;
  cell_id: number;
  is_locked_in: boolean;
}

export interface BuildRecommendation {
  champion_id: number;
  lane: string;
  starting_items: RecommendedItem[];
  core_items: RecommendedItem[];
  situational_items: RecommendedItem[];
  boots: RecommendedItem[];
  runes: RecommendedRunes;
  summoner_spells: number[];
  skill_order: string[];
  reasoning: string;
  win_rate: number;
  pick_rate: number;
  sample_size: number;
  patch: string;
}

export interface RecommendedItem {
  item_id: number;
  name: string;
  icon_url: string;
  priority: number;
  reason: string;
}

export interface RecommendedRunes {
  primary_path: number;
  secondary_path: number;
  keystones: number[];
  primary_slots: number[];
  secondary_slots: number[];
  stat_shards: number[];
}

export interface GameAnalysis {
  win_probability: number;
  my_team_power_spike: string;
  enemy_team_power_spike: string;
  next_objective_priority: string;
  lane_advantages: Record<string, LaneAdvantage>;
  key_threats: EnemyThreat[];
  recommendations: string[];
  ward_suggestions: WardSuggestion[];
  jungle_tracking: JungleTracking;
  role: string;
  top_lane_analysis?: TopLaneAnalysis;
  matchup_info?: MatchupInfo;
  objective_setup?: ObjectiveSetup;
  item_breakpoints: ItemBreakpointAlert[];
  recall_advice?: RecallAdvice;
  enemy_flash_statuses: EnemyFlashStatus[];
  enemy_tp_statuses: EnemyTPStatus[];
}

export interface MatchupInfo {
  my_champion: number;
  enemy_champion: number;
  difficulty: string;
  early_game: string;
  mid_game: string;
  late_game: string;
  key_abilities: string[];
  all_in_levels: number[];
  respect_levels: number[];
  item_breakpoints: { item_name: string; item_id: number; when_enemy_completes: string; when_you_complete: string }[];
  rune_advice: string;
  summoner_spells: string;
  wave_strategy: string;
  proxy_safe: boolean;
  freeze_ok: boolean;
  level_1_cheese: boolean;
}

export interface ObjectiveSetup {
  next_major_objective: string;
  time_until_spawn: number;
  setup_should_start: boolean;
  move_now: boolean;
  ward_calls: WardCall[];
  priority_rank: number;
  reasoning: string;
  team_action: string;
}

export interface WardCall {
  location: string;
  timing: number;
  ward_type: string;
  reason: string;
  urgency: number;
}

export interface ItemBreakpointAlert {
  summoner_name: string;
  champion_id: number;
  item_name: string;
  item_id: number;
  completed_at: number;
  threat_level: string;
  advice: string;
}

export interface RecallAdvice {
  should_recall: boolean;
  reason: string;
  return_to_lane_by: number;
}

export interface EnemyFlashStatus {
  champion_id: number;
  summoner_name: string;
  available: boolean;
  cooldown_remaining: number;
  total_cooldown: number;
}

export interface EnemyTPStatus {
  champion_id: number;
  summoner_name: string;
  available: boolean;
  cooldown_remaining: number;
  total_cooldown: number;
}

export interface LaneAdvantage {
  lane: string;
  my_champion: number;
  enemy_champion: number;
  gold_diff: number;
  cs_diff: number;
  kill_advantage: number;
  is_winning: boolean;
  advantage_level: string;
}

export interface EnemyThreat {
  champion_id: number;
  threat_level: string;
  reason: string;
  shutdown_gold: number;
}

export interface WardSuggestion {
  x: number;
  y: number;
  priority: number;
  reason: string;
  timer: number;
}

export interface JungleTracking {
  enemy_jungler_id: number;
  last_seen_x: number;
  last_seen_y: number;
  last_seen_time: number;
  predicted_position?: [number, number];
  predicted_camp?: string;
  gank_risk_lanes: string[];
  invade_opportunity: boolean;
}

export interface TopLaneAnalysis {
  wave_state: WaveState;
  wave_advice: string;
  tp_status: TeleportStatus;
  tp_advice: string;
  duel_forecast: DuelForecast;
  gank_risk: GankRisk;
  herald_priority: HeraldPriority;
  split_push: SplitPushAdvice;
  power_spike_alert?: string;
  back_advice: BackAdvice;
  all_in_window: AllInWindow;
  proxy_safe: boolean;
}

export interface WaveState {
  state: string;
  description: string;
  cs_advantage_needed: number;
  timer_to_crash?: number;
}

export interface TeleportStatus {
  available: boolean;
  cooldown_remaining: number;
  should_use: boolean;
  target_lane?: string;
  reasoning: string;
}

export interface DuelForecast {
  win_chance: number;
  my_power: number;
  enemy_power: number;
  advantage_source: string;
  should_fight: boolean;
  enemy_champion_id: number;
}

export interface GankRisk {
  level: string;
  probability: number;
  enemy_jungler_near: boolean;
  scuttle_control: string;
  advice: string;
}

export interface HeraldPriority {
  spawning_soon: boolean;
  time_until_spawn: number;
  should_contest: boolean;
  prep_needed: boolean;
  reasoning: string;
}

export interface SplitPushAdvice {
  should_split: boolean;
  lane: string;
  can_1v1: boolean;
  can_1v2: boolean;
  group_instead_reason?: string;
  inhibitors_available: string[];
}

export interface BackAdvice {
  should_back: boolean;
  gold_to_item: number;
  wave_position_ok: boolean;
  danger_if_back: boolean;
  reasoning: string;
}

export interface AllInWindow {
  active: boolean;
  reason: string;
  expires_in: number;
}

export interface PlayerStats {
  champion_id: number;
  summoner_name: string;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  gold: number;
  level: number;
  items: number[];
  summoner_spells: number[];
  summoner_spell_cooldowns: Record<string, number>;
  ultimate_cooldown: number;
  hp: number;
  hp_max: number;
}

export interface TeamStats {
  total_kills: number;
  total_gold: number;
  total_towers: number;
  dragons: string[];
  barons: number;
  elders: number;
  inhibitors: number;
  rift_heralds: number;
  players: PlayerStats[];
}

export interface LiveGameState {
  game_time: number;
  my_team: TeamStats;
  enemy_team: TeamStats;
  active_objectives: ActiveObjective[];
  next_dragon_type?: string;
}

export interface ActiveObjective {
  objective_type: string;
  team: string;
  time_remaining: number;
}

export interface MatchResult {
  match_id: string;
  win: boolean;
  champion_id: number;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  gold: number;
  damage: number;
  grade: string;
  lp_change: number;
}

export interface PerformanceSummary {
  recent_wr: number;
  total_games: number;
  avg_kda: string;
  tilt_status: string;
  best_champion: string;
  improvement_areas: string[];
}

export interface DraftAnalysis {
  overall_advice: string;
  champion_analysis: Record<string, ChampionDraftAnalysis>;
  team_tags: string[];
  enemy_tags: string[];
}

export interface ChampionDraftAnalysis {
  role: string;
  win_percent: string;
  damage_type: string;
  scaling: string;
  meta_rating: string;
  key_info: string[];
  counters: string[];
}

export interface GameState {
  game_phase: string;
  overlay_phase: string;
  summoner_id?: string;
  summoner_name?: string;
  puuid?: string;
  region?: string;
  my_team: TeamMember[];
  enemy_team: TeamMember[];
  my_champion_id?: number;
  my_lane?: string;
  champ_select_timer: number;
  draft_analysis?: DraftAnalysis;
  live_game?: LiveGameState;
  game_analysis?: GameAnalysis;
  build_recommendation?: BuildRecommendation;
  last_match_result?: MatchResult;
  performance_summary?: PerformanceSummary;
  connection_status: string;
  current_patch: string;
  llm_insights: LlmInsight[];
}

export interface LlmInsight {
  id: string;
  event_type: string;
  title: string;
  message: string;
  urgency: 'info' | 'warning' | 'danger' | 'critical';
  icon: string;
  game_time: number;
  created_at_wall: number;
  ttl_secs: number;
}
