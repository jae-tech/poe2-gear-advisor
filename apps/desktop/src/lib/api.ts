import { invoke } from '@tauri-apps/api/core';
import type { Assessment, AppStatus, SampleInfo } from './types';

export const assessText = (text: string) => invoke<Assessment>('assess_text', { text });
export const getStatus = () => invoke<AppStatus>('get_status');
export const setMockGame = (running: boolean) => invoke<AppStatus>('set_mock_game', { running });
export const setManualReady = (ready: boolean) => invoke<AppStatus>('set_manual_ready', { ready });
export const setAutoRefresh = (enabled: boolean) => invoke<AppStatus>('set_auto_refresh', { enabled });
export const listSamples = () => invoke<SampleInfo[]>('list_samples');
export const copySample = (id: string) => invoke<void>('copy_sample', { id });
export const hideOverlay = () => invoke<void>('hide_overlay');
