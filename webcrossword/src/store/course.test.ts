import { describe, it, expect, beforeEach } from 'vitest';
import { useLearningStore, courseLectureId } from './learningStore';
import { conceptsFromPuzzle, buildProgressRecord } from '../utils/recordPlay';
import type { Cell, CrosswordPuzzle } from '../types/crossword';

const store = () => useLearningStore.getState();

// 3x1 の ヨコ「アイウ」。filled=true で全マスに正答を入力済みの盤面にする。
function makePuzzle(id: string, filled = false): CrosswordPuzzle {
  const c = (letter: string): Cell => ({ isBlocked: false, letter, userInput: filled ? letter : undefined });
  return {
    id,
    title: 'テスト',
    size: { width: 3, height: 1 },
    grid: [[c('ア'), c('イ'), c('ウ')]],
    language: 'ja',
    clues: {
      across: [
        { number: 1, text: 'ヨコ', answer: 'アイウ', startPosition: { x: 0, y: 0 }, length: 3, direction: 'across' },
      ],
      down: [],
    },
  };
}

describe('コース構造', () => {
  beforeEach(async () => {
    await store().reset();
  });

  it('ensureCourse で15回の空スロットができる', async () => {
    await store().ensureCourse();
    const lectures = store().lectures;
    expect(lectures).toHaveLength(15);
    expect(lectures[0]).toMatchObject({ index: 1, id: courseLectureId(1), puzzleId: null });
    expect(lectures[14].index).toBe(15);
    // 冪等: 2回呼んでも増えない
    await store().ensureCourse();
    expect(store().lectures).toHaveLength(15);
  });

  it('assignPuzzleToLecture で回にパズルと概念が紐づく', async () => {
    await store().ensureCourse();
    const puzzle = makePuzzle('gen-123');
    const lecId = courseLectureId(3);
    await store().assignPuzzleToLecture(3, 'gen-123', conceptsFromPuzzle(puzzle, lecId));

    const lec = store().lectures.find((l) => l.index === 3)!;
    expect(lec.puzzleId).toBe('gen-123');
    // 概念が登録され、その回に属する
    const cs = store().concepts.filter((c) => c.lectureId === lecId);
    expect(cs).toHaveLength(1);
    expect(cs[0].term).toBe('アイウ');
    // puzzleId から回を引ける
    expect(store().getLectureByPuzzleId('gen-123')?.index).toBe(3);
  });

  it('割り当て済みの回を完成しても新しい回(第16回)は作られない（回帰）', async () => {
    await store().ensureCourse();
    const puzzle = makePuzzle('gen-1');
    await store().assignPuzzleToLecture(1, 'gen-1', conceptsFromPuzzle(puzzle, courseLectureId(1)));

    // GamePage 完成フローの再現: 回を照合 → 概念/Attempt を記録
    const lecture = store().getLectureByPuzzleId('gen-1');
    expect(lecture?.index).toBe(1); // フォールバックに落ちない

    const record = buildProgressRecord(
      makePuzzle('gen-1', true), // 全マス入力済みの盤面
      {
        wordMistakes: {},
        additionalHintUsed: {},
        revealedClues: {},
        wordFirstInputAt: {},
        completedAt: 1000,
      },
      lecture!.id,
    );
    await store().ensureConcepts(record.concepts);
    for (const it of record.items) await store().recordAttempt(it.input);

    // 第16回は作られず、実績は lec-01 配下に入る
    expect(store().lectures.some((l) => l.index === 16)).toBe(false);
    expect(store().lectures).toHaveLength(15);
    expect(store().attempts.length).toBeGreaterThan(0);
    expect(store().attempts.every((a) => a.lectureId === courseLectureId(1))).toBe(true);
  });

  it('再生成で puzzleId を差し替えても回数は15のまま', async () => {
    await store().ensureCourse();
    await store().assignPuzzleToLecture(3, 'gen-1', conceptsFromPuzzle(makePuzzle('gen-1'), courseLectureId(3)));
    await store().assignPuzzleToLecture(3, 'gen-2', conceptsFromPuzzle(makePuzzle('gen-2'), courseLectureId(3)));
    expect(store().lectures).toHaveLength(15);
    expect(store().lectures.find((l) => l.index === 3)!.puzzleId).toBe('gen-2');
  });
});
