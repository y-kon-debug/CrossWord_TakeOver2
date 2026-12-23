/**
 * 端末の保存分とサーバの保存分を合わせる（純粋関数）。
 *
 * - 解答: どちらかにあれば残す（IDで重複を除く。一次データなので消さない）
 * - 単元: 両方の単元を合わせ、作ったパズルの一覧も両方を合わせる
 * - 語: どちらかにあれば残す
 * - 解きかけの盤面: 新しく保存したほうを使う
 */
import type { Attempt, Concept, Lecture } from '../types/learning'
import { lecturePuzzleIds } from '../types/learning'

export function mergeAttempts(server: Attempt[], local: Attempt[]): Attempt[] {
  const byId = new Map<string, Attempt>()
  for (const a of server) byId.set(a.id, a)
  for (const a of local) if (!byId.has(a.id)) byId.set(a.id, a)
  return [...byId.values()].sort((a, b) => a.timestamp - b.timestamp)
}

export function mergeLectures(server: Lecture[], local: Lecture[]): Lecture[] {
  const order: string[] = []
  const byId = new Map<string, Lecture>()
  for (const l of [...local, ...server]) {
    const cur = byId.get(l.id)
    if (!cur) {
      order.push(l.id)
      byId.set(l.id, { ...l, puzzleIds: lecturePuzzleIds(l) })
      continue
    }
    // 単元の番号・タイトルは端末（コース定義に合わせ済み）を優先し、パズルは両方を合わせる
    const ids = lecturePuzzleIds(cur)
    for (const id of lecturePuzzleIds(l)) if (!ids.includes(id)) ids.push(id)
    byId.set(l.id, { ...cur, puzzleIds: ids, puzzleId: ids.length > 0 ? ids[ids.length - 1] : null })
  }
  return order.map((id) => byId.get(id)!)
}

export function mergeConcepts(server: Concept[], local: Concept[]): Concept[] {
  const byId = new Map<string, Concept>()
  for (const c of server) byId.set(c.id, c)
  for (const c of local) byId.set(c.id, c)
  return [...byId.values()]
}

/** 2つの一覧が同じ中身か（サーバに送り直す必要があるかの判断用）。 */
export function sameJson(a: unknown, b: unknown): boolean {
  return JSON.stringify(a) === JSON.stringify(b)
}
