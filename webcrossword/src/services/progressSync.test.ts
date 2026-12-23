import { describe, it, expect, beforeEach, vi } from 'vitest'
import { useCrosswordStore } from '../store/crosswordStore'
import { useLearningStore } from '../store/learningStore'
import { createLocalStorageRepository, participantPrefix } from '../store/learningRepository'
import type { Attempt, Lecture } from '../types/learning'
import type { CrosswordPuzzle, GameProgress } from '../types/crossword'
import { refreshFromElsewhere, startProgressWatcher, syncParticipant } from './progressSync'

/** サーバの代わり（server/src/handlers/progress.rs と同じ振る舞いの最小限） */
function fakeServer() {
  const db = {
    attempts: new Map<string, Attempt>(),
    lectures: [] as Lecture[],
    concepts: [] as unknown[],
    puzzles: {} as Record<string, CrosswordPuzzle>,
    progress: {} as Record<string, { progress: unknown; meta: unknown; updatedAt: number }>,
  }
  const fetchMock = vi.fn(async (url: string, init?: RequestInit) => {
    const path = new URL(url).pathname
    const body = init?.body ? JSON.parse(init.body as string) : undefined
    const ok = (b: unknown) => ({ ok: true, status: 200, json: async () => b })
    if (path.endsWith('/state')) {
      return ok({
        lectures: db.lectures,
        concepts: db.concepts,
        attempts: [...db.attempts.values()].sort((a, b) => a.timestamp - b.timestamp),
        puzzles: db.puzzles,
        progress: db.progress,
      })
    }
    if (path.endsWith('/attempts')) {
      for (const a of body.attempts) if (!db.attempts.has(a.id)) db.attempts.set(a.id, a)
      return ok({})
    }
    if (path.endsWith('/learning')) {
      db.lectures = body.lectures
      db.concepts = body.concepts
      return ok({})
    }
    const puzzle = path.match(/\/puzzles\/([^/]+)$/)
    if (puzzle) {
      db.puzzles[decodeURIComponent(puzzle[1])] = body
      return ok({})
    }
    const progress = path.match(/\/progress\/([^/]+)$/)
    if (progress) {
      const id = decodeURIComponent(progress[1])
      if (!db.progress[id] || body.updatedAt >= db.progress[id].updatedAt) db.progress[id] = body
      return ok({})
    }
    return { ok: false, status: 404, json: async () => ({}) }
  })
  return { db, fetchMock }
}

const attempt = (id: string, ts: number): Attempt => ({
  id,
  userId: 'P01',
  conceptId: 'basicai2026:intro::タンゴ',
  lectureId: 'basicai2026:intro',
  timestamp: ts,
  correct: true,
  mistakeCount: 0,
  usedAdditionalHint: false,
  revealedAnswer: false,
})

const puzzle = (id: string) => ({ id, title: id, grid: [], clues: { across: [], down: [] } }) as unknown as CrosswordPuzzle
const progress = (id: string, at: number) => ({ puzzleId: id, grid: [], lastSavedAt: at }) as unknown as GameProgress

/** 別の端末に替えた状態（端末の保存分を全部消す） */
function newDevice() {
  localStorage.clear()
  useCrosswordStore.setState({ savedPuzzles: {}, savedProgress: {}, playMeta: {} })
}

describe('端末とサーバの進捗の同期', () => {
  beforeEach(() => {
    newDevice()
  })

  it('端末にしか無い記録をサーバに送り、別の端末ではサーバから取り込む', async () => {
    const { db, fetchMock } = fakeServer()
    vi.stubGlobal('fetch', fetchMock)

    // 端末A: サーバ管理にする前の記録がある
    const repo = createLocalStorageRepository(participantPrefix('P01'))
    await repo.appendAttempt(attempt('a1', 1))
    await repo.saveLectures([{ id: 'basicai2026:intro', index: 1, title: 'intro', puzzleId: 'z1', puzzleIds: ['z1'] }])
    useCrosswordStore.setState({
      savedPuzzles: { z1: puzzle('z1'), other: puzzle('other') },
      savedProgress: { 'P01::z1': progress('z1', 100), 'P02::other': progress('other', 100) },
    })
    expect(await syncParticipant('P01')).toBe('synced')
    expect([...db.attempts.keys()]).toEqual(['a1'])
    expect(db.lectures[0].puzzleIds).toEqual(['z1'])
    expect(Object.keys(db.puzzles)).toEqual(['z1']) // 自分の単元のパズルだけ
    expect(Object.keys(db.progress)).toEqual(['z1']) // 自分の盤面だけ
    expect(db.progress.z1.updatedAt).toBe(100)

    // 端末B: 何も無い端末でも、同じIDならサーバから続きが読める
    newDevice()
    expect(await syncParticipant('P01')).toBe('synced')
    const loaded = createLocalStorageRepository(participantPrefix('P01'))
    expect((await loaded.loadAttempts()).map((a) => a.id)).toEqual(['a1'])
    expect((await loaded.loadLectures())[0].puzzleIds).toEqual(['z1'])
    expect(useCrosswordStore.getState().savedPuzzles.z1).toBeDefined()
    expect(useCrosswordStore.getState().savedProgress['P01::z1']?.lastSavedAt).toBe(100)
  })

  it('解きかけの盤面は新しいほうを使う', async () => {
    const { db, fetchMock } = fakeServer()
    vi.stubGlobal('fetch', fetchMock)
    db.progress.z1 = { progress: progress('z1', 500), meta: null, updatedAt: 500 }
    db.progress.z2 = { progress: progress('z2', 100), meta: null, updatedAt: 100 }
    useCrosswordStore.setState({
      savedProgress: { 'P01::z1': progress('z1', 200), 'P01::z2': progress('z2', 300) },
    })
    await syncParticipant('P01')
    // z1 はサーバ（別の端末）のほうが新しい → 取り込む。z2 は端末のほうが新しい → 送る
    expect(useCrosswordStore.getState().savedProgress['P01::z1']?.lastSavedAt).toBe(500)
    expect(db.progress.z2.updatedAt).toBe(300)
  })

  it('サーバに届かなければ端末の保存分のまま続ける', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('offline')))
    const repo = createLocalStorageRepository(participantPrefix('P01'))
    await repo.appendAttempt(attempt('a1', 1))
    expect(await syncParticipant('P01')).toBe('offline')
    expect((await repo.loadAttempts()).length).toBe(1)
  })

  it('プレイ中の新しいパズルと盤面の変化をサーバに送る', async () => {
    vi.useFakeTimers()
    const { db, fetchMock } = fakeServer()
    vi.stubGlobal('fetch', fetchMock)
    useLearningStore.setState({ userId: 'P01' })
    startProgressWatcher()

    useCrosswordStore.setState({ savedPuzzles: { z5: puzzle('z5') } })
    useCrosswordStore.setState({ savedProgress: { 'P01::z5': progress('z5', 10) } })
    await vi.advanceTimersByTimeAsync(2000)
    expect(db.puzzles.z5).toBeDefined()
    expect(db.progress.z5.progress).toMatchObject({ lastSavedAt: 10 })

    // リセット（盤面を消す）も送る
    useCrosswordStore.setState({ savedProgress: {} })
    await vi.advanceTimersByTimeAsync(2000)
    expect(db.progress.z5.progress).toBeNull()
    vi.useRealTimers()
  })
})

describe('別の端末・タブで記録した分を画面に取り込む', () => {
  beforeEach(() => {
    newDevice()
  })

  it('別の端末がサーバに送った解答を取り込み、到達度にも反映する', async () => {
    const { db, fetchMock } = fakeServer()
    vi.stubGlobal('fetch', fetchMock)
    await useLearningStore.getState().switchParticipant('P01')
    expect(useLearningStore.getState().attempts).toHaveLength(0)

    db.attempts.set('other-device', attempt('other-device', 5))
    await refreshFromElsewhere()
    const ls = useLearningStore.getState()
    expect(ls.attempts.map((a) => a.id)).toEqual(['other-device'])
    expect(ls.masteryByConcept['basicai2026:intro::タンゴ']).toBeDefined()
  })

  it('別のタブが端末に書いた解答を読み直す。記録中でまだ書かれていない分は消さない', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('offline')))
    await useLearningStore.getState().switchParticipant('P01')
    useLearningStore.setState({ attempts: [attempt('in-memory', 1)] })
    await createLocalStorageRepository(participantPrefix('P01')).appendAttempt(attempt('other-tab', 2))

    await useLearningStore.getState().reloadFromLocal()
    expect(useLearningStore.getState().attempts.map((a) => a.id)).toEqual(['in-memory', 'other-tab'])
    // 合わせた結果は端末にも書き戻す
    const saved = await createLocalStorageRepository(participantPrefix('P01')).loadAttempts()
    expect(saved.map((a) => a.id)).toEqual(['in-memory', 'other-tab'])
  })
})
