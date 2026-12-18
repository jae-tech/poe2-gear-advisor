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

export interface Assessment {
  item: Item;
  result: ItemValueResult;
}

export interface AppStatus {
  overlayState: 'disabled' | 'ready' | 'visible';
  gameMode: 'mock' | 'real';
  gameRunning: boolean;
  hotkey: string;
  hotkeyRegistered: boolean;
  autoRefresh: boolean;
}

export interface SampleInfo {
  id: string;
  label: string;
}
