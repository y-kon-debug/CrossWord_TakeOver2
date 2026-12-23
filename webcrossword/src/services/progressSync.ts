/**
 * 参加者の進捗を、端末とサーバで合わせる（docs/server-progress-design.md）。
 *
 * - syncParticipant: ID を入力したとき（ページを開いたとき）に1回、端末とサーバの保存分を合わせる。
 *   サーバにある分は端末に取り込み、端末にしか無い分（サーバ管理にする前の記録や、
 *   送れなかった記録）はサーバに送る。何度行っても同じ結果になる。
 * - startProgressWatcher: その後の変化（新しいパズル・解きかけの盤面）をサーバに送り続ける。
 *   学習データ（単元・語・解答）は learningRepository の createSyncedRepository が送る。
 */
import { useCrosswordStore } from '../store/crosswordStore'
import { useLearningStore } from '../store/learningStore'
import { createLocalStorageRepository, participantPrefix, writeLocalLearning } from '../store/learningRepository'
import { LOCAL_USER_ID, lecturePuzzleIds } from '../types/learning'
import { mergeAttempts, mergeConcepts, mergeLectures, sameJson } from '../utils/mergeProgress'
import {
  fetchServerState,
  pushAttempts,
  pushLearning,
  pushProgress,
  pushPuzzle,
  type ServerProgressEntry,
} from './progressApi'

/** 解きかけの盤面をサーバへ送るまでの待ち時間（入力のたびに送らず、まとめて送る）。 */
const PROGRESS_PUSH_DELAY_MS = 1500

type CrosswordState = ReturnType<typeof useCrosswordStore.getState>

/** パズルごとの「端末で最後に変えた時刻」。どちらの盤面が新しいかを決めるのに使う。 */
const stampsKey = (participantId: string) => `progressUpdatedAt:${participantId}`

function readStamps(participantId: string): Record<string, number> {
  try {
    const raw = localStorage.getItem(stampsKey(participantId))
    return raw ? (JSON.parse(raw) as Record<string, number>) : {}
  } catch {
    return {}
  }
}

function writeStamps(participantId: string, stamps: Record<string, number>): void {
  try {
    localStorage.setItem(stampsKey(participantId), JSON.stringify(stamps))
  } catch {
    // 保存できない環境では、次の同期でサーバの分が優先されるだけ
  }
}

const playerKey = (participantId: string, puzzleId: string) => `${participantId}::${puzzleId}`

/** この参加者の、端末にある盤面・計測値のパズルID。 */
function localProgressIds(state: CrosswordState, participantId: string): Set<string> {
  const prefix = `${participantId}::`
  return new Set(
    [...Object.keys(state.savedProgress), ...Object.keys(state.playMeta)]
      .filter((k) => k.startsWith(prefix))
      .map((k) => k.slice(prefix.length)),
  )
}

function localEntry(state: CrosswordState, participantId: string, puzzleId: string, stamps: Record<string, number>) {
  const k = playerKey(participantId, puzzleId)
  const progress = state.savedProgress[k] ?? null
  return {
    progress,
    meta: state.playMeta[k] ?? null,
    updatedAt: stamps[puzzleId] ?? progress?.lastSavedAt ?? 0,
  }
}

/** サーバの保存分を取り込んでいる間は、その変化をサーバに送り返さない。 */
let applyingServerData = false

export type SyncResult = 'synced' | 'offline'

/**
 * 端末とサーバの保存分を合わせる。サーバに届かなければ 'offline'（端末の保存分だけで続ける）。
 * 学習データは端末の保存場所（learning:参加者ID）に書き込むので、この後で学習データを読み込むこと。
 */
export async function syncParticipant(participantId: string): Promise<SyncResult> {
  const server = await fetchServerState(participantId)
  if (!server) return 'offline'

  // 学習データ（単元・語・解答）
  const prefix = participantPrefix(participantId)
  const local = createLocalStorageRepository(prefix)
  const [lectures, concepts, attempts] = await Promise.all([
    local.loadLectures(),
    local.loadConcepts(),
    local.loadAttempts(),
  ])
  const merged = {
    lectures: mergeLectures(server.lectures, lectures),
    concepts: mergeConcepts(server.concepts, concepts),
    attempts: mergeAttempts(server.attempts, attempts),
  }
  writeLocalLearning(prefix, merged)

  const pushes: Promise<boolean>[] = []
  const onServer = new Set(server.attempts.map((a) => a.id))
  const newAttempts = attempts.filter((a) => !onServer.has(a.id))
  if (newAttempts.length > 0) pushes.push(pushAttempts(participantId, newAttempts))
  if (!sameJson(merged.lectures, server.lectures) || !sameJson(merged.concepts, server.concepts)) {
    pushes.push(pushLearning(participantId, merged.lectures, merged.concepts))
  }

  // パズル本体と解きかけの盤面
  applyingServerData = true
  try {
    const cs = useCrosswordStore.getState()
    const savedPuzzles = { ...cs.savedPuzzles }
    for (const [id, p] of Object.entries(server.puzzles)) {
      if (p && !savedPuzzles[id]) savedPuzzles[id] = p
    }
    const mine = new Set(merged.lectures.flatMap(lecturePuzzleIds))
    for (const id of mine) {
      if (!server.puzzles[id] && cs.savedPuzzles[id]) pushes.push(pushPuzzle(participantId, cs.savedPuzzles[id]))
    }

    const stamps = readStamps(participantId)
    const savedProgress = { ...cs.savedProgress }
    const playMeta = { ...cs.playMeta }
    const localIds = localProgressIds(cs, participantId)
    for (const id of new Set([...localIds, ...Object.keys(server.progress)])) {
      const k = playerKey(participantId, id)
      const mineEntry = localEntry(cs, participantId, id, stamps)
      const remote = server.progress[id]
      if (remote && remote.updatedAt > mineEntry.updatedAt) {
        // 別の端末で進めた盤面のほうが新しい
        if (remote.progress) savedProgress[k] = remote.progress
        else delete savedProgress[k]
        if (remote.meta) playMeta[k] = remote.meta
        else delete playMeta[k]
        stamps[id] = remote.updatedAt
      } else if (localIds.has(id) && (!remote || mineEntry.updatedAt > remote.updatedAt)) {
        const entry: ServerProgressEntry = { ...mineEntry, updatedAt: mineEntry.updatedAt || Date.now() }
        stamps[id] = entry.updatedAt
        pushes.push(pushProgress(participantId, id, entry))
      }
    }
    useCrosswordStore.setState({ savedPuzzles, savedProgress, playMeta })
    writeStamps(participantId, stamps)
  } finally {
    applyingServerData = false
  }

  const results = await Promise.all(pushes)
  if (results.some((ok) => !ok)) {
    console.warn('[進捗] 一部をサーバに送れませんでした。次に開いたときに送り直します')
  }
  return 'synced'
}

let refreshing = false
let lastPulledAt = 0
/** サーバから取り込む間隔の下限（タブを行き来するたびにサーバに問い合わせないように） */
const PULL_MIN_INTERVAL_MS = 10000

/**
 * 別の端末・タブで記録した分を、この画面に取り込んでダッシュボードなどに反映する。
 * サーバに届かなくても、端末の保存分（別のタブの記録）は読み直す。
 */
export async function refreshFromElsewhere(): Promise<void> {
  const participantId = useLearningStore.getState().userId
  if (!participantId || participantId === LOCAL_USER_ID || refreshing) return
  refreshing = true
  try {
    if (Date.now() - lastPulledAt >= PULL_MIN_INTERVAL_MS) {
      lastPulledAt = Date.now()
      await syncParticipant(participantId)
    }
    if (useLearningStore.getState().userId === participantId) {
      await useLearningStore.getState().reloadFromLocal()
    }
  } finally {
    refreshing = false
  }
}

let refreshStarted = false

/**
 * 画面に戻ってきたとき（タブやアプリを切り替えて戻る・通信が戻る）にサーバから取り込み、
 * 同じブラウザの別のタブで記録したときはすぐに読み直す（1回だけ始める）。
 */
export function startLiveRefresh(): void {
  if (refreshStarted || typeof window === 'undefined') return
  refreshStarted = true
  // ID を入れたときに同期したばかりなので、しばらくはサーバに問い合わせない
  lastPulledAt = Date.now()
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') void refreshFromElsewhere()
  })
  window.addEventListener('online', () => {
    lastPulledAt = 0
    void refreshFromElsewhere()
  })
  window.addEventListener('storage', (e) => {
    const participantId = useLearningStore.getState().userId
    if (e.key && participantId !== LOCAL_USER_ID && e.key.startsWith(`${participantPrefix(participantId)}:`)) {
      void useLearningStore.getState().reloadFromLocal()
    }
  })
}

let watching = false
const progressTimers = new Map<string, ReturnType<typeof setTimeout>>()

const pageHidden = () => typeof document !== 'undefined' && document.visibilityState === 'hidden'

function scheduleProgressPush(participantId: string, puzzleId: string) {
  const key = playerKey(participantId, puzzleId)
  const old = progressTimers.get(key)
  if (old) clearTimeout(old)
  progressTimers.delete(key)
  if (pageHidden()) {
    // タブを閉じる・別のアプリに切り替える途中の保存は、待たずにすぐ送る（keepalive で届く）
    void pushProgress(participantId, puzzleId, localEntry(useCrosswordStore.getState(), participantId, puzzleId, readStamps(participantId)))
    return
  }
  progressTimers.set(
    key,
    setTimeout(() => {
      progressTimers.delete(key)
      const entry = localEntry(useCrosswordStore.getState(), participantId, puzzleId, readStamps(participantId))
      void pushProgress(participantId, puzzleId, entry)
    }, PROGRESS_PUSH_DELAY_MS),
  )
}

/** 送る待ち時間中の盤面を、すぐに送る（タブを閉じる・別のアプリに切り替えるとき）。 */
function flushProgressPushes() {
  const participantId = useLearningStore.getState().userId
  for (const [key, timer] of progressTimers) {
    clearTimeout(timer)
    progressTimers.delete(key)
    const prefix = `${participantId}::`
    if (!key.startsWith(prefix)) continue
    const puzzleId = key.slice(prefix.length)
    void pushProgress(participantId, puzzleId, localEntry(useCrosswordStore.getState(), participantId, puzzleId, readStamps(participantId)))
  }
}

/** 新しいパズル・解きかけの盤面の変化を、いまの参加者の分としてサーバに送り続ける（1回だけ始める）。 */
export function startProgressWatcher(): void {
  if (watching) return
  watching = true
  // 送る待ち時間中の盤面は、ページが隠れたらすぐ送る（その後の保存は scheduleProgressPush がすぐ送る）
  if (typeof window !== 'undefined') {
    window.addEventListener('pagehide', flushProgressPushes)
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'hidden') flushProgressPushes()
    })
  }
  useCrosswordStore.subscribe((state, before) => {
    if (applyingServerData) return
    const participantId = useLearningStore.getState().userId
    if (!participantId || participantId === LOCAL_USER_ID) return

    if (state.savedPuzzles !== before.savedPuzzles) {
      for (const [id, p] of Object.entries(state.savedPuzzles)) {
        if (!before.savedPuzzles[id]) void pushPuzzle(participantId, p)
      }
    }

    if (state.savedProgress !== before.savedProgress || state.playMeta !== before.playMeta) {
      const changed: string[] = []
      for (const id of new Set([...localProgressIds(state, participantId), ...localProgressIds(before, participantId)])) {
        const k = playerKey(participantId, id)
        if (state.savedProgress[k] !== before.savedProgress[k] || state.playMeta[k] !== before.playMeta[k]) {
          changed.push(id)
        }
      }
      if (changed.length > 0) {
        const stamps = readStamps(participantId)
        const now = Date.now()
        for (const id of changed) stamps[id] = now
        writeStamps(participantId, stamps)
        for (const id of changed) scheduleProgressPush(participantId, id)
      }
    }
  })
}
