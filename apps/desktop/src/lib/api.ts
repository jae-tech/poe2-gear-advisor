import { invoke } from '@tauri-apps/api/core';
import type {
  Assessment,
  AppStatus,
  ArchetypeInfo,
  BuildProfile,
  CharacterSettings,
  CharacterView,
  HistoryEntry,
  LlmConfig,
  MarketConfig,
  MarketSummary,
  SampleInfo,
  StatInfo
} from './types';

export const assessText = (text: string) => invoke<Assessment>('assess_text', { text });
export const getStatus = () => invoke<AppStatus>('get_status');
export const setMockGame = (running: boolean) => invoke<AppStatus>('set_mock_game', { running });
export const setManualReady = (ready: boolean) => invoke<AppStatus>('set_manual_ready', { ready });
export const setAutoRefresh = (enabled: boolean) => invoke<AppStatus>('set_auto_refresh', { enabled });
export const listSamples = () => invoke<SampleInfo[]>('list_samples');
export const copySample = (id: string) => invoke<void>('copy_sample', { id });
export const hideOverlay = () => invoke<void>('hide_overlay');

export const getProfile = () => invoke<BuildProfile>('get_profile');
export const listArchetypes = () => invoke<ArchetypeInfo[]>('list_archetypes');
export const listStats = () => invoke<StatInfo[]>('list_stats');
export const archetypeWeights = (id: string) =>
  invoke<Record<string, number>>('archetype_weights', { id });
export const saveProfileSettings = (
  archetype: string | null,
  weights: Record<string, number>,
  thresholds: Record<string, number>
) => invoke<BuildProfile>('save_profile_settings', { archetype, weights, thresholds });
export const setEquipment = (slot: string, text: string) =>
  invoke<BuildProfile>('set_equipment', { slot, text });
export const clearEquipment = (slot: string) => invoke<BuildProfile>('clear_equipment', { slot });
export const saveLauncherSettings = (
  mode: 'mock' | 'real',
  processNames: string,
  launcherUrl: string | null,
  tradeUrl: string | null
) => invoke<AppStatus>('save_launcher_settings', { mode, processNames, launcherUrl, tradeUrl });
export const openPortal = (confirmPc: boolean) => invoke<void>('open_portal', { confirmPc });
export const openOfficialPage = () => invoke<void>('open_official_page');
export const findGameProcesses = () => invoke<string[]>('find_game_processes');
export const getLlmConfig = () => invoke<LlmConfig>('get_llm_config');
export const saveLlmConfig = (config: LlmConfig) => invoke<LlmConfig>('save_llm_config', { config });
export const testLlmConnection = (config: LlmConfig) =>
  invoke<string[]>('test_llm_connection', { config });
export const llmExplain = () => invoke<number>('llm_explain');
export const llmCancel = () => invoke<void>('llm_cancel');
export const copyTradeChecklist = () => invoke<string>('copy_trade_checklist');
export const openTradeSite = () => invoke<void>('open_trade_site');

export const getMarketConfig = () => invoke<MarketConfig>('get_market_config');
export const saveMarketConfig = (config: MarketConfig) =>
  invoke<MarketConfig>('save_market_config', { config });
export const marketLookup = () => invoke<MarketSummary>('market_lookup');
export const getCharacter = () => invoke<CharacterView>('get_character');
export const saveCharacter = (settings: CharacterSettings) =>
  invoke<CharacterView>('save_character', { settings });
export const gameProcessRunning = () => invoke<boolean>('game_process_running');
export const showPortal = () => invoke<void>('show_portal');
export const cancelStart = () => invoke<void>('cancel_start');
export const getHistory = () => invoke<HistoryEntry[]>('get_history');
export const clearHistory = () => invoke<void>('clear_history');
