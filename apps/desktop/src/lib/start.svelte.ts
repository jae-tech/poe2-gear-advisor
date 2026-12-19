// The state of the game start. It lives here, not in the home screen, so it is
// still there after visiting the settings.
import { openPortal } from '$lib/api';

export const start = $state({
  /** 0 sign-in, 1 trusted PC, 2 starter. -1 when nothing is in progress. */
  step: -1,
  problem: null as string | null,
  /** A start is under way, so the button must not start another. */
  busy: false
});

const stepOf: Record<string, number> = { working: 0, 'pc-check': 1, starting: 2 };

export function resetStart() {
  start.step = -1;
  start.problem = null;
  start.busy = false;
}

export function onPortalStatus(status: string) {
  if (status in stepOf) {
    start.step = stepOf[status];
    start.problem = null;
    start.busy = true;
  } else if (status === 'needs-player') {
    start.problem = '직접 확인이 필요합니다. 열린 창에서 진행해 주세요.';
  } else if (status === 'check-launcher') {
    start.problem = '게임이 아직 켜지지 않았습니다. 런처 창을 확인해 주세요.';
    start.busy = false;
  } else if (status === 'idle' && start.busy) {
    start.problem = '10분 동안 게임이 켜지지 않아 멈췄습니다. 다시 시작해 주세요.';
    start.busy = false;
  } else {
    // 'running' and 'cancelled'.
    resetStart();
  }
}

export async function beginStart() {
  start.step = 0;
  start.problem = null;
  start.busy = true;
  try {
    await openPortal(localStorage.getItem('portal-confirm-pc') === '1');
  } catch (e) {
    resetStart();
    start.problem = String(e);
  }
}
