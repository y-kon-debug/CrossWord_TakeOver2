import { describe, it, expect, beforeEach, vi } from 'vitest';
import { useCrosswordStore } from './crosswordStore';
import { useLearningStore } from './learningStore';
import { buildProgressRecord, clueKey, itemsToRecord } from '../utils/recordPlay';
import type { Cell, CrosswordPuzzle } from '../types/crossword';

// (0,0) で交差する ヨコ「データ」/ タテ「デンワ」の 3x3 パズルを作る。
function makePuzzle(): CrosswordPuzzle {
  const B: Cell = { isBlocked: true };
  const c = (letter: string, number?: number): Cell => ({ isBlocked: false, letter, number });
  const grid: Cell[][] = [
    [c('デ', 1), c('ー'), c('タ')],
    [c('ン'), B, B],
    [c('ワ'), B, B],
  ];
  return {
    id: 'itest',
    title: '統合テスト回',
    size: { width: 3, height: 3 },
    grid,
    language: 'ja',
    clues: {
      across: [
        { number: 1, text: 'ヨコ', answer: 'データ', startPosition: { x: 0, y: 0 }, length: 3, direction: 'across' },
      ],
      down: [
        { number: 2, text: 'タテ', answer: 'デンワ', startPosition: { x: 0, y: 0 }, length: 3, direction: 'down' },
      ],
    },
  };
}

const store = () => useCrosswordStore.getState();

describe('プレイ計測 → 記録の統合', () => {
  beforeEach(() => {
    store().setPuzzle(makePuzzle());
  });

  it('誤答→修正→完成で、ワード単位のミスと完成が記録される', () => {
    // ヨコを正しく埋める
    store().updateCell(0, 0, 'デ');
    store().updateCell(1, 0, 'ー');
    store().updateCell(2, 0, 'タ');
    // タテを一旦まちがえて全埋め（(0,0)は共有済み）
    store().updateCell(0, 1, 'ミ'); // 誤り（正: ン）
    store().updateCell(0, 2, 'ワ');

    // チェック: 未完成。タテがミス1回。
    expect(store().checkCompletion(true)).toBe(false);
    expect(store().wordMistakes[clueKey('down', 2)]).toBe(1);
    expect(store().wordMistakes[clueKey('across', 1)]).toBeUndefined();

    // 修正して完成
    store().updateCell(0, 1, 'ン');
    expect(store().checkCompletion(true)).toBe(true);
    expect(store().isCompleted).toBe(true);

    // 最初の入力時刻が両ワードに記録されている
    expect(store().wordFirstInputAt[clueKey('across', 1)]).toBeGreaterThan(0);
    expect(store().wordFirstInputAt[clueKey('down', 2)]).toBeGreaterThan(0);

    // 記録を組み立てて検証（完成＝全マス入力済みなので両ワードが候補になる）
    const s = store();
    const rec = buildProgressRecord(s.puzzle!, {
      wordMistakes: s.wordMistakes,
      additionalHintUsed: s.additionalHintUsed,
      revealedClues: s.revealedClues,
      wordFirstInputAt: s.wordFirstInputAt,
      completedAt: s.endTime ?? Date.now(),
    });
    const across = rec.items.find((i) => i.clueKey === 'across-1')!.input;
    const down = rec.items.find((i) => i.clueKey === 'down-2')!.input;
    expect(across.mistakeCount).toBe(0);
    expect(down.mistakeCount).toBe(1);
    expect(across.correct && down.correct).toBe(true);
    expect(across.solveTimeMs).toBeGreaterThanOrEqual(0);
  });

  it('答えを表示すると未完成ワードだけ revealed になる', () => {
    // ヨコだけ自力で正解、タテは空のまま
    store().updateCell(0, 0, 'デ');
    store().updateCell(1, 0, 'ー');
    store().updateCell(2, 0, 'タ');

    store().toggleShowAnswers();

    // 完成済みの across は revealed でない、未完成の down は revealed
    expect(store().revealedClues[clueKey('across', 1)]).toBeUndefined();
    expect(store().revealedClues[clueKey('down', 2)]).toBe(true);
  });
});

/** GamePage の記録処理と同じ手順で、いま記録される語を求めて記録済みにする */
function recordNow() {
  const s = store();
  const rec = buildProgressRecord(s.puzzle!, {
    wordMistakes: s.wordMistakes,
    additionalHintUsed: s.additionalHintUsed,
    revealedClues: s.revealedClues,
    answerSeenAt: s.answerSeenAt,
    wordFirstInputAt: s.wordFirstInputAt,
    completedAt: Date.now(),
  });
  const fresh = itemsToRecord(rec.items, s.recordedContent);
  s.markWordsRecorded(fresh.map((it) => [it.clueKey, it.content]));
  return fresh;
}

/** 盤面に「答えを表示」した結果を書き込む（実画面で答えを見て入力した状態の再現） */
function fillAll() {
  store().updateCell(0, 0, 'デ');
  store().updateCell(1, 0, 'ー');
  store().updateCell(2, 0, 'タ');
  store().updateCell(0, 1, 'ン');
  store().updateCell(0, 2, 'ワ');
}

/** 保存済みの盤面からパズル画面を開き直す（GamePage と同じ setPuzzle→loadProgress） */
function reopen() {
  store().setPuzzle(makePuzzle());
  store().loadProgress('itest');
}

describe('開き直しても記録が正しく続く', () => {
  beforeEach(() => {
    useLearningStore.setState({ userId: 'P01' });
    useCrosswordStore.setState({ playMeta: {}, savedProgress: {} });
    store().setPuzzle(makePuzzle());
  });

  it('答えを見た語は、開き直しても「答えを見た」のまま。同じ答えは再記録しない', () => {
    store().toggleShowAnswers(); // 何も埋めずに答えを表示 → 両方 revealed
    fillAll();
    const first = recordNow();
    expect(first).toHaveLength(2);
    expect(first.every((it) => it.input.revealedAnswer)).toBe(true);
    store().saveProgress();

    reopen();
    // 盤面は復元され、「答えを見た」も残っている
    expect(store().puzzle!.grid[0][2].userInput).toBe('タ');
    expect(store().revealedClues[clueKey('across', 1)]).toBe(true);
    // 同じ内容なので何も記録しない（以前はここで「自力で正解」が再記録されていた）
    expect(recordNow()).toHaveLength(0);
  });

  it('答えを表示したら、空いている語もその場で1回だけ記録する（書き写しても数えない）', () => {
    store().updateCell(0, 0, 'デ');
    store().updateCell(1, 0, 'ー');
    store().updateCell(2, 0, 'タ'); // ヨコは自力で正解
    store().toggleShowAnswers(); // タテは空いたまま答えを見る
    const atReveal = recordNow();
    expect(atReveal.map((it) => [it.clueKey, it.input.revealedAnswer])).toEqual([
      [clueKey('across', 1), false],
      [clueKey('down', 2), true],
    ]);
    // 答えを書き写しても、もう1回とは数えない
    store().updateCell(0, 1, 'ン');
    store().updateCell(0, 2, 'ワ');
    expect(recordNow()).toHaveLength(0);
  });

  it('ミス回数も開き直しで消えない。内容を直したときだけ記録する', () => {
    store().updateCell(0, 0, 'デ');
    store().updateCell(1, 0, 'ー');
    store().updateCell(2, 0, 'ネ'); // 誤り
    store().checkCompletion(true);
    expect(recordNow().map((it) => it.input.correct)).toEqual([false]);
    store().saveProgress();

    reopen();
    expect(store().wordMistakes[clueKey('across', 1)]).toBe(1);
    expect(recordNow()).toHaveLength(0);

    store().updateCell(2, 0, 'タ'); // 修正
    const fixed = recordNow();
    expect(fixed).toHaveLength(1);
    expect(fixed[0].input.correct).toBe(true);
    expect(fixed[0].input.mistakeCount).toBe(1);
  });

  it('リセットすると「答えを見た」印は消えるが、見た時刻と追加ヒントは残り、ミスと記録済みは白紙になる', () => {
    const before = Date.now();
    store().toggleShowAnswers();
    store().markAdditionalHintUsed('across', 1);
    useCrosswordStore.setState({ wordMistakes: { [clueKey('down', 2)]: 2 } });
    fillAll();
    recordNow();

    store().resetGame();
    expect(store().revealedClues).toEqual({});
    expect(store().answerSeenAt[clueKey('down', 2)]).toBeGreaterThanOrEqual(before);
    expect(store().additionalHintUsed[clueKey('across', 1)]).toBe(true);
    expect(store().wordMistakes).toEqual({});
    expect(store().recordedContent).toEqual({});

    // 解き直すと「答えを見た」ではなく、見た時刻つきの解き直しとして記録される
    fillAll();
    const again = recordNow();
    expect(again).toHaveLength(2);
    expect(again.every((it) => !it.input.revealedAnswer)).toBe(true);
    expect(again.every((it) => (it.input.answerSeenAt ?? 0) >= before)).toBe(true);
  });

  it('時刻の無い古い「答えを見た」印は、リセットしたときに今見たものとして扱う', () => {
    useCrosswordStore.setState({ revealedClues: { [clueKey('down', 2)]: true }, answerSeenAt: {} });
    const before = Date.now();
    store().resetGame();
    expect(store().answerSeenAt[clueKey('down', 2)]).toBeGreaterThanOrEqual(before);
    expect(store().answerSeenAt[clueKey('across', 1)]).toBeUndefined();
  });

  it('保存した盤面と計測値は参加者ごとに分かれる', () => {
    store().toggleShowAnswers();
    fillAll();
    recordNow();
    store().saveProgress();

    // 別の参加者が同じパズルを開く → 白紙・計測値なし
    useLearningStore.setState({ userId: 'P02' });
    store().clearCurrentPuzzle();
    reopen();
    expect(store().puzzle!.grid[0][0].userInput).toBeUndefined();
    expect(store().revealedClues).toEqual({});
    expect(store().recordedContent).toEqual({});

    // 元の参加者に戻れば自分の盤面と計測値が戻る
    useLearningStore.setState({ userId: 'P01' });
    reopen();
    expect(store().puzzle!.grid[0][0].userInput).toBe('デ');
    expect(store().revealedClues[clueKey('across', 1)]).toBe(true);
  });
});

describe('チェックを押さずに全マスを埋めたとき', () => {
  beforeEach(() => {
    store().setPuzzle(makePuzzle());
  });

  it('全マス正しく埋まったら完成になる（自動チェックが無効でも）', () => {
    expect(store().settings.autoCheckAnswers).toBe(false);
    const fill: Array<[number, number, string]> = [[0, 0, 'デ'], [1, 0, 'ー'], [2, 0, 'タ'], [0, 1, 'ン']];
    for (const [x, y, ch] of fill) store().updateCell(x, y, ch);
    expect(store().isCompleted).toBe(false);
    store().updateCell(0, 2, 'ワ');
    expect(store().isCompleted).toBe(true);
    expect(store().incorrectCells).toEqual([]);
  });

  it('間違ったマスがあるうちは完成にせず、赤い印も付けない', () => {
    const fill: Array<[number, number, string]> = [[0, 0, 'デ'], [1, 0, 'ー'], [2, 0, 'ム'], [0, 1, 'ン'], [0, 2, 'ワ']];
    for (const [x, y, ch] of fill) store().updateCell(x, y, ch);
    expect(store().isCompleted).toBe(false);
    expect(store().incorrectCells).toEqual([]);
  });
});

describe('語ごとの解答時間', () => {
  beforeEach(() => {
    // 前のテストで「答えを表示」した計測値を持ち越さない
    useCrosswordStore.setState({ playMeta: {}, savedProgress: {} });
    store().setPuzzle(makePuzzle());
  });

  it('全マスが埋まった時刻を記録し、書き直して埋め直したら更新する', () => {
    vi.useFakeTimers();
    try {
      vi.setSystemTime(1000);
      store().updateCell(0, 0, 'デ');
      vi.setSystemTime(2000);
      store().updateCell(1, 0, 'ー');
      expect(store().wordFilledAt[clueKey('across', 1)]).toBeUndefined();
      vi.setSystemTime(4000);
      store().updateCell(2, 0, 'ネ');
      expect(store().wordFilledAt[clueKey('across', 1)]).toBe(4000);
      // タテの語はまだ埋まっていない
      expect(store().wordFilledAt[clueKey('down', 2)]).toBeUndefined();

      // 他の語を解いてから戻って直した → 直した時刻まで
      vi.setSystemTime(9000);
      store().updateCell(2, 0, 'タ');
      expect(store().wordFilledAt[clueKey('across', 1)]).toBe(9000);

      // 記録はずっと後でも、時間は埋まった時刻まで
      const s = store();
      const rec = buildProgressRecord(s.puzzle!, {
        wordMistakes: s.wordMistakes,
        additionalHintUsed: s.additionalHintUsed,
        revealedClues: s.revealedClues,
        wordFirstInputAt: s.wordFirstInputAt,
        wordFilledAt: s.wordFilledAt,
        completedAt: 60000,
      });
      expect(rec.items.find((i) => i.clueKey === clueKey('across', 1))!.input.solveTimeMs).toBe(8000);
    } finally {
      vi.useRealTimers();
    }
  });
});
