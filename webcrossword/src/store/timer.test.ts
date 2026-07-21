import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { useCrosswordStore } from './crosswordStore';
import type { Cell, CrosswordPuzzle } from '../types/crossword';

// ヨコ「アイ」だけの 1x2 パズル（完成判定のため）。
function makePuzzle(): CrosswordPuzzle {
  const grid: Cell[][] = [
    [
      { isBlocked: false, letter: 'ア', number: 1 },
      { isBlocked: false, letter: 'イ' },
    ],
  ];
  return {
    id: 'timer',
    title: 'タイマー検証',
    size: { width: 2, height: 1 },
    grid,
    language: 'ja',
    clues: {
      across: [
        { number: 1, text: '', answer: 'アイ', startPosition: { x: 0, y: 0 }, length: 2, direction: 'across' },
      ],
      down: [],
    },
  };
}

const store = () => useCrosswordStore.getState();
const BASE = new Date('2026-01-01T00:00:00Z').getTime();

describe('タイマー: 画面を開いている間だけ進む', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(BASE);
    store().setPuzzle(makePuzzle());
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it('start→pause の間だけ加算し、閉じている間は進まない', () => {
    expect(store().accumulatedTime).toBe(0);

    // 画面を開く（計測開始）
    store().startTimer();
    vi.setSystemTime(BASE + 5000); // 5秒プレイ
    store().pauseTimer(); // 画面を離れる
    expect(store().accumulatedTime).toBe(5000);
    expect(store().timerRunningSince).toBeNull();

    // 画面を閉じている間に95秒経過 → 加算されない
    vi.setSystemTime(BASE + 100000);
    expect(store().accumulatedTime).toBe(5000);

    // 再び開く
    store().startTimer();
    vi.setSystemTime(BASE + 103000); // さらに3秒
    store().pauseTimer();
    expect(store().accumulatedTime).toBe(8000); // 5s + 3s のみ
  });

  it('前回の pause が漏れても、画面を閉じていた間は数えない（防御）', () => {
    // 画面を開く
    store().startTimer();
    vi.setSystemTime(BASE + 5000);
    // ここで pauseTimer が呼ばれなかった状況を再現（＝計測が走りっぱなし）
    vi.setSystemTime(BASE + 50000); // 45秒 画面を閉じていた

    // 画面を開き直す → 計測開始点が「今」に取り直される
    store().startTimer();
    vi.setSystemTime(BASE + 53000); // 開いてから3秒
    store().pauseTimer();

    // 閉じていた45秒は加算されず、開いていた3秒のみ
    expect(store().accumulatedTime).toBe(3000);
  });

  it('完成するとタイマーが確定して止まる', () => {
    store().startTimer();
    vi.setSystemTime(BASE + 4000);
    // 正しく全マス入力
    store().updateCell(0, 0, 'ア');
    store().updateCell(1, 0, 'イ');
    const complete = store().checkCompletion(true);
    expect(complete).toBe(true);
    expect(store().timerRunningSince).toBeNull(); // 止まっている
    expect(store().accumulatedTime).toBe(4000); // 完成時点で確定

    // 完成後に時間が経ってももう増えない
    vi.setSystemTime(BASE + 999999);
    store().startTimer(); // 完成後は再開しない
    expect(store().timerRunningSince).toBeNull();
    expect(store().accumulatedTime).toBe(4000);
  });
});
