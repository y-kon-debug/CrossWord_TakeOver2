/**
 * 参加者の進捗をサーバと読み書きする（server/src/handlers/progress.rs）。
 *
 * どの要求にも、この端末の端末キーを付ける。サーバは、その参加者IDの端末として登録済みの
 * 端末キーのときだけ受け付ける。サーバに届かないときは失敗を返すだけで、画面は端末の保存分で動き続ける。
 */
import type { Attempt, Concept, Lecture } from '../types/learning'
import type { CrosswordPuzzle, GameProgress } from '../types/crossword'
import type { PlayMeta } from '../store/crosswordStore'
import { getDeviceToken } from './participantClient'

const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || 'http://localhost:12000'
/** サーバが1回で受け付ける解答の件数 */
export const ATTEMPTS_PER_REQUEST = 1000
/** 応答を待つ最長時間（サーバに届かないときに画面が止まらないように） */
const TIMEOUT_MS = 10000
/** これより小さい送信は keepalive にする（タブを閉じる直前の送信も届くように。ブラウザの上限は64KB） */
const KEEPALIVE_MAX_BYTES = 60000

/** 語ごとの計測値（crosswordStore の PlayMeta）。サーバは中身を見ずに保存する。 */
export type PlayMetaJson = PlayMeta

export interface ServerProgressEntry {
  progress: GameProgress | null
  meta: PlayMetaJson | null
  updatedAt: number
}

export interface ServerState {
  lectures: Lecture[]
  concepts: Concept[]
  attempts: Attempt[]
  puzzles: Record<string, CrosswordPuzzle>
  progress: Record<string, ServerProgressEntry>
}

const base = (participantId: string) => `${API_BASE_URL}/participants/${encodeURIComponent(participantId)}`

async function request(url: string, method: string, body?: unknown): Promise<Response | null> {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), TIMEOUT_MS)
  const json = body !== undefined ? JSON.stringify(body) : undefined
  try {
    const res = await fetch(url, {
      method,
      headers: {
        'X-Device-Token': getDeviceToken(),
        ...(json !== undefined ? { 'Content-Type': 'application/json' } : {}),
      },
      ...(json !== undefined ? { body: json, keepalive: json.length < KEEPALIVE_MAX_BYTES } : {}),
      signal: controller.signal,
    })
    return res
  } catch {
    return null
  } finally {
    clearTimeout(timer)
  }
}

/** サーバの保存分をまとめて読む。届かない・断られたときは null。 */
export async function fetchServerState(participantId: string): Promise<ServerState | null> {
  const res = await request(`${base(participantId)}/state`, 'GET')
  if (!res?.ok) return null
  try {
    const s = await res.json()
    return {
      lectures: Array.isArray(s.lectures) ? s.lectures : [],
      concepts: Array.isArray(s.concepts) ? s.concepts : [],
      attempts: Array.isArray(s.attempts) ? s.attempts : [],
      puzzles: s.puzzles && typeof s.puzzles === 'object' ? s.puzzles : {},
      progress: s.progress && typeof s.progress === 'object' ? s.progress : {},
    }
  } catch {
    return null
  }
}

/** 解答を送る（同じIDの解答はサーバが無視する）。全部送れたら true。 */
export async function pushAttempts(participantId: string, attempts: Attempt[]): Promise<boolean> {
  for (let i = 0; i < attempts.length; i += ATTEMPTS_PER_REQUEST) {
    const res = await request(`${base(participantId)}/attempts`, 'POST', {
      attempts: attempts.slice(i, i + ATTEMPTS_PER_REQUEST),
    })
    if (!res?.ok) return false
  }
  return true
}

export async function pushLearning(participantId: string, lectures: Lecture[], concepts: Concept[]): Promise<boolean> {
  const res = await request(`${base(participantId)}/learning`, 'PUT', { lectures, concepts })
  return !!res?.ok
}

export async function pushPuzzle(participantId: string, puzzle: CrosswordPuzzle): Promise<boolean> {
  const res = await request(`${base(participantId)}/puzzles/${encodeURIComponent(puzzle.id)}`, 'PUT', puzzle)
  return !!res?.ok
}

export async function pushProgress(
  participantId: string,
  puzzleId: string,
  entry: ServerProgressEntry,
): Promise<boolean> {
  const res = await request(`${base(participantId)}/progress/${encodeURIComponent(puzzleId)}`, 'PUT', entry)
  return !!res?.ok
}
