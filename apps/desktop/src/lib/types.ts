// Hand-written mirror of the poe2-core DTOs (serde camelCase).
// Planned: generate these from Rust (Specta) once the IPC surface settles.

export type Confidence = 'low' | 'medium' | 'high';
export type Grade = 'a' | 'b' | 'c' | 'd';
export type SuggestedAction = 'sellOrKeepReview' | 'hold' | 'vendorCandidate';

export interface Mod {
  canonicalStatId: string | null;
  values: number[];
  text: string;
  kind: string;
  parseConfidence: Confidence;
  tier: number | null;
}

export interface Item {
  locale: 'en' | 'ko';
  /** The copied text, as the game wrote it. */
  rawText: string;
  requiresBow?: boolean;
  itemClass: string | null;
  rarity: string;
  name: string | null;
  baseType: string;
  slot: string | null;
  itemLevel: number | null;
  mods: Mod[];
  unknownLines: string[];
  identified: boolean;
  corrupted: boolean;
}

export interface PerMod {
  canonicalStatId: string | null;
  text: string;
  supported: boolean;
  weight: number;
  effective: boolean;
  quality: number | null;
  tier: number | null;
}

export interface ArchetypeScore {
  archetypeId: string;
  labelKo: string;
  score: number;
  effectiveModCount: number;
}

export interface ItemValueResult {
  grade: Grade | null;
  score: number | null;
  bestArchetype: string | null;
  supportedModCount: number;
  effectiveModCount: number | null;
  perMod: PerMod[];
  relevantArchetypes: ArchetypeScore[];
  synergies: string[];
  conflicts: string[];
  suggestedAction: SuggestedAction;
  confidence: Confidence;
  reasons: string[];
  unknowns: string[];
  ruleVersion: string;
  marketNote: string;
}

export type VerdictKind = 'equip' | 'equipCaution' | 'sell' | 'salvage' | 'keep' | 'hold';

export interface Verdict {
  kind: VerdictKind;
  labelKo: string;
  slot: string | null;
  salvageMethod: 'salvageBench' | 'disenchant' | null;
  confidence: Confidence;
  reasons: string[];
}

export interface StatDelta {
  canonicalStatId: string;
  /** Empty in history saved before it existed. */
  labelKo: string;
  before: number;
  after: number;
  delta: number;
}

export interface TargetWarning {
  canonicalStatId: string;
  message: string;
}

export interface ComparisonResult {
  /** Set when both weapons print their damage and attack speed. */
  dps?: { before: number; after: number } | null;
  slot: string;
  compatible: boolean;
  rawDelta: StatDelta[];
  targetWarnings: TargetWarning[];
  score: number | null;
  reasons: string[];
  unsupported: string[];
  unscored: string[];
}

export interface WearCheck {
  status: 'ok' | 'blocked' | 'unsure';
  reasons: string[];
}

export interface CharacterSettings {
  name: string | null;
  str: number | null;
  dex: number | null;
  int: number | null;
  gameFolder: string | null;
}

export interface LogCharacter {
  name: string;
  class: string;
  level: number;
  ups: number;
  party: boolean;
}

export interface CharacterView {
  settings: CharacterSettings;
  candidates: LogCharacter[];
  logFound: boolean;
  current: LogCharacter | null;
}

export interface Assessment {
  wear: WearCheck | null;
  /** Who it was judged for. Missing in older history. */
  basis?: string | null;
  item: Item;
  result: ItemValueResult;
  comparisons: ComparisonResult[];
  verdict: Verdict;
}

export interface BuildProfile {
  id: string;
  name: string;
  archetype: string | null;
  weights: Record<string, number>;
  thresholds: Record<string, number>;
  equipment: Record<string, Item>;
}

export interface ArchetypeInfo {
  id: string;
  labelKo: string;
}

export interface StatInfo {
  id: string;
  exampleKo: string;
}

export interface AppStatus {
  overlayState: 'disabled' | 'ready' | 'visible';
  gameMode: 'mock' | 'real';
  gameRunning: boolean;
  hotkey: string;
  hotkeyRegistered: boolean;
  autoRefresh: boolean;
  processNames: string[];
  launcherUrl: string | null;
  tradeUrl: string | null;
}

export interface SampleInfo {
  id: string;
  label: string;
}

export type LlmProvider = 'disabled' | 'ollama' | 'openAiCompatible';

export interface LlmConfig {
  provider: LlmProvider;
  endpoint: string;
  modelId: string;
  maxOutputTokens: number;
  timeoutSecs: number;
  language: string;
}

export interface LlmEvent {
  requestId: number;
  kind: 'started' | 'delta' | 'completed' | 'cancelled' | 'error';
  text: string | null;
  tokens: number | null;
  message: string | null;
}

export type TradeHost = 'global' | 'koKakao' | 'koDaum';

export interface MarketConfig {
  enabled: boolean;
  host: TradeHost;
  league: string;
  maxListings: number;
}

export interface CurrencyStat {
  currency: string;
  count: number;
  min: number;
  median: number;
  max: number;
}

export interface MarketSummary {
  kind: string;
  league: string;
  host: string;
  lookedUpAt: number;
  totalMatches: number;
  sampleCount: number;
  unpricedSkipped: number;
  byCurrency: CurrencyStat[];
  searchedMods: string[];
  skippedMods: string[];
  caution: string | null;
  fromCache: boolean;
}

export interface HistoryEntry {
  at: number;
  assessment: Assessment;
}
