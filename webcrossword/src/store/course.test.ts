import { describe, it, expect, beforeEach } from 'vitest';
import { useLearningStore } from './learningStore';
import { conceptsFromPuzzle, buildProgressRecord } from '../utils/recordPlay';
import type { Cell, CrosswordPuzzle } from '../types/crossword';
import {
  ACTIVE_COURSE,
  findUnitByLectureId,
  findUnitBySlug,
  unitLectureId,
  type CourseDefinition,
} from '../courses';

const store = () => useLearningStore.getState();

// 1行の盤面で、ヨコ1 に answer（既定「アイウ」）。filled=true で全マスに正答を入力済みにする。
function makePuzzle(id: string, filled = false, answer = 'アイウ'): CrosswordPuzzle {
  const c = (letter: string): Cell => ({ isBlocked: false, letter, userInput: filled ? letter : undefined });
  return {
    id,
    title: 'テスト',
    size: { width: answer.length, height: 1 },
    grid: [[...answer].map(c)],
    language: 'ja',
    clues: {
      across: [
        { number: 1, text: 'ヨコ', answer, startPosition: { x: 0, y: 0 }, length: answer.length, direction: 'across' },
      ],
      down: [],
    },
  };
}

const NO_SIGNALS = {
  wordMistakes: {},
  additionalHintUsed: {},
  revealedClues: {},
  wordFirstInputAt: {},
  wordFilledAt: {},
  completedAt: 1000,
};

/** パズルを全問正解で解いたとして記録する（GamePage の流れの再現）。 */
async function solve(puzzleId: string, answer: string) {
  const lecture = store().getLectureByPuzzleId(puzzleId)!;
  const record = buildProgressRecord(makePuzzle(puzzleId, true, answer), NO_SIGNALS, lecture.id);
  await store().ensureConcepts(record.concepts);
  for (const it of record.items) await store().recordAttempt(it.input);
  return record;
}

// 小さなテスト用コース（定義を差し替えても同じ仕組みで動くことを確かめる）
const TEST_COURSE: CourseDefinition = {
  id: 'test',
  title: 'テスト科目',
  language: 'ja',
  units: [
    { slug: 'a', title: '単元A', sourceUrls: ['https://example.com/a'] },
    { slug: 'b', title: '単元B', sourceUrls: ['https://example.com/b'] },
    { slug: 'c', title: '単元C', sourceUrls: ['https://example.com/c'] },
  ],
};
const lecId = (slug: string) => unitLectureId(TEST_COURSE, TEST_COURSE.units.find((u) => u.slug === slug)!);

describe('人工知能基礎のコース定義', () => {
  it('Scrapbox の講義ページ11個を、スケジュール順に単元にする', () => {
    expect(ACTIVE_COURSE.title).toBe('人工知能基礎');
    expect(ACTIVE_COURSE.units).toHaveLength(11);
    expect(ACTIVE_COURSE.units[0].title).toBe('イントロダクション：昨今の生成AIの話題から');
    expect(ACTIVE_COURSE.units[10].title).toBe('証明と質問応答');
  });

  it('単元の資料は BasicAI2026 のページURL', () => {
    const { unit } = findUnitBySlug(ACTIVE_COURSE, 'what-is-ai')!;
    expect(unit.sourceUrls).toEqual([
      'https://scrapbox.io/BasicAI2026/%E4%BA%BA%E5%B7%A5%E7%9F%A5%E8%83%BD%E3%81%A8%E3%81%AF%E4%BD%95%E3%81%8B%EF%BC%9F',
    ]);
  });

  it('slug と記録上のIDは重複しない', () => {
    const slugs = ACTIVE_COURSE.units.map((u) => u.slug);
    expect(new Set(slugs).size).toBe(slugs.length);
    const ids = ACTIVE_COURSE.units.map((u) => unitLectureId(ACTIVE_COURSE, u));
    expect(ids[3]).toBe('basicai2026:search-basics');
    expect(findUnitByLectureId(ACTIVE_COURSE, ids[3])?.index).toBe(4);
    expect(findUnitByLectureId(ACTIVE_COURSE, 'lec-04')).toBeUndefined();
  });
});

describe('コース構造', () => {
  beforeEach(async () => {
    await store().reset();
  });

  it('ensureCourse で定義どおりの単元ができる（冪等）', async () => {
    await store().ensureCourse(TEST_COURSE);
    const lectures = store().lectures;
    expect(lectures.map((l) => [l.id, l.index, l.title, l.puzzleId])).toEqual([
      ['test:a', 1, '単元A', null],
      ['test:b', 2, '単元B', null],
      ['test:c', 3, '単元C', null],
    ]);
    await store().ensureCourse(TEST_COURSE);
    expect(store().lectures).toHaveLength(3);
  });

  it('既定では人工知能基礎の11単元ができる', async () => {
    await store().ensureCourse();
    expect(store().lectures).toHaveLength(11);
    expect(store().lectures[0].id).toBe('basicai2026:intro');
  });

  it('定義のタイトルや順番が変わったら合わせ、割り当て済みのパズルは残す', async () => {
    await store().ensureCourse(TEST_COURSE);
    await store().addPuzzleToLecture(lecId('b'), 'gen-1', conceptsFromPuzzle(makePuzzle('gen-1'), lecId('b')), TEST_COURSE);

    const renamed: CourseDefinition = {
      ...TEST_COURSE,
      units: [
        { ...TEST_COURSE.units[1], title: '単元B（改）' },
        TEST_COURSE.units[0],
        TEST_COURSE.units[2],
      ],
    };
    await store().ensureCourse(renamed);
    const b = store().lectures.find((l) => l.id === lecId('b'))!;
    expect(b).toMatchObject({ index: 1, title: '単元B（改）', puzzleId: 'gen-1' });
  });

  it('コース外の記録（自由生成・以前の形式）は消さない', async () => {
    await store().seed([{ id: 'lec-01', index: 1, title: '第1回', puzzleId: 'old' }], []);
    await store().ensureCourse(TEST_COURSE);
    expect(store().lectures.map((l) => l.id)).toEqual(['test:a', 'test:b', 'test:c', 'lec-01']);
  });

  it('addPuzzleToLecture で単元にパズルと概念が紐づく', async () => {
    const id = lecId('c');
    await store().addPuzzleToLecture(id, 'gen-123', conceptsFromPuzzle(makePuzzle('gen-123'), id), TEST_COURSE);

    const lec = store().lectures.find((l) => l.id === id)!;
    expect(lec.puzzleId).toBe('gen-123');
    const cs = store().concepts.filter((c) => c.lectureId === id);
    expect(cs).toHaveLength(1);
    expect(cs[0].term).toBe('アイウ');
    expect(store().getLectureByPuzzleId('gen-123')?.id).toBe(id);
  });

  it('コースに無い単元には割り当てない', async () => {
    await expect(
      store().addPuzzleToLecture('test:zzz', 'gen-1', [], TEST_COURSE),
    ).rejects.toThrow();
  });

  it('割り当て済みの単元を完成しても新しい単元は作られない（回帰）', async () => {
    const id = lecId('a');
    await store().addPuzzleToLecture(id, 'gen-1', conceptsFromPuzzle(makePuzzle('gen-1'), id), TEST_COURSE);

    // GamePage 完成フローの再現: 単元を照合 → 概念/Attempt を記録
    expect(store().getLectureByPuzzleId('gen-1')?.id).toBe(id); // フォールバックに落ちない
    await solve('gen-1', 'アイウ');

    expect(store().lectures).toHaveLength(3);
    expect(store().attempts.length).toBeGreaterThan(0);
    expect(store().attempts.every((a) => a.lectureId === id)).toBe(true);
  });
});

describe('作り直し（パズルの追加）', () => {
  beforeEach(async () => {
    await store().reset();
  });
  const id = lecId('b');
  const add = (puzzleId: string, answer: string) =>
    store().addPuzzleToLecture(id, puzzleId, conceptsFromPuzzle(makePuzzle(puzzleId, false, answer), id), TEST_COURSE);

  it('以前のパズルは単元に残り、いちばん新しいものが最新になる', async () => {
    await add('gen-1', 'アイウ');
    await add('gen-2', 'カキク');
    const lec = store().lectures.find((l) => l.id === id)!;
    expect(lec.puzzleId).toBe('gen-2');
    expect(lec.puzzleIds).toEqual(['gen-1', 'gen-2']);
    expect(store().lectures).toHaveLength(3);
    // 以前のパズルを解き直しても、同じ単元の記録になる
    expect(store().getLectureByPuzzleId('gen-1')?.id).toBe(id);
  });

  it('同じパズルを二度追加しても重複しない', async () => {
    await add('gen-1', 'アイウ');
    await add('gen-1', 'アイウ');
    expect(store().lectures.find((l) => l.id === id)!.puzzleIds).toEqual(['gen-1']);
  });

  it('作り直しで同じ位置に別の語が来ても、前の語の記録を引き継がない（回帰）', async () => {
    await add('gen-1', 'アイウ');
    await solve('gen-1', 'アイウ');
    await add('gen-2', 'カキク'); // 同じ「ヨコ1」に別の語

    const terms = store().concepts.filter((c) => c.lectureId === id).map((c) => c.term);
    expect(terms.sort()).toEqual(['アイウ', 'カキク']);
    const byTerm = (t: string) => store().concepts.find((c) => c.term === t)!.id;
    expect(store().masteryByConcept[byTerm('アイウ')]?.attemptCount).toBe(1);
    expect(store().masteryByConcept[byTerm('カキク')]).toBeUndefined(); // まだ解いていない
  });

  it('同じ語が別のパズルに出たら、到達度は1つの概念に積み上がる（復習）', async () => {
    await add('gen-1', 'アイウ');
    await solve('gen-1', 'アイウ');
    await add('gen-2', 'アイウ');
    await solve('gen-2', 'アイウ');

    expect(store().concepts.filter((c) => c.lectureId === id)).toHaveLength(1);
    const conceptId = store().concepts.find((c) => c.term === 'アイウ')!.id;
    expect(store().masteryByConcept[conceptId]?.attemptCount).toBe(2);
  });
});
