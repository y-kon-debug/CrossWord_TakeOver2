/**
 * 評価用の解答ログをサーバへ送る（サーバが CSV に追記する）。
 *
 * 研究データを取りこぼさないよう、送る前にいったん端末の送信待ち箱（localStorage）に
 * 入れ、送信に成功した分だけ箱から消す。サーバが止まっている・通信が切れている間の
 * 記録は箱に残り、次に送信を試みたときにまとめて送られる。
 */

const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || 'http://localhost:12000'
const OUTBOX_KEY = 'attemptLogOutbox'
/** 端末に溜めておく最大件数（これを超えたら古いものから捨てる）。 */
const OUTBOX_MAX = 5000
/** 1回の送信で送る件数（サーバの上限 1000 に合わせる）。 */
const BATCH_SIZE = 1000

/** CSV の1行に対応する記録。 */
export interface AttemptLogRow {
  participantId: string
  /** 端末で記録した時刻（UNIX ミリ秒） */
  clientTimestamp: number
  lectureId: string
  lectureTitle?: string
  puzzleId?: string
  difficulty?: string
  conceptId: string
  term: string
  correct: boolean
  mistakeCount: number
  usedAdditionalHint: boolean
  revealedAnswer: boolean
  solveTimeMs?: number
  /** この解答を反映した後の習熟度（0〜1） */
  mastery?: number
  /** この解答を反映した後の判定 */
  zone?: 'known' | 'boundary' | 'unknown'
}

function readOutbox(): AttemptLogRow[] {
  try {
    const raw = localStorage.getItem(OUTBOX_KEY)
    return raw ? (JSON.parse(raw) as AttemptLogRow[]) : []
  } catch {
    return []
  }
}

function writeOutbox(rows: AttemptLogRow[]): void {
  try {
    if (rows.length === 0) localStorage.removeItem(OUTBOX_KEY)
    else localStorage.setItem(OUTBOX_KEY, JSON.stringify(rows))
  } catch {
    // 保存できない環境（プライベートモード等）では送信だけ試みる
  }
}

/** 送信待ちの件数（画面表示やテスト用）。 */
export function pendingAttemptLogCount(): number {
  return readOutbox().length
}

let flushing: Promise<void> | null = null

/**
 * 送信待ちの記録をサーバへ送る。箱が空になるか、送信に失敗するまで繰り返す。
 * 同時に呼ばれても送信は1本にまとめる。
 */
export function flushAttemptLogs(): Promise<void> {
  if (flushing) return flushing
  flushing = (async () => {
    for (;;) {
      const batch = readOutbox().slice(0, BATCH_SIZE)
      if (batch.length === 0) return

      let res: Response
      try {
        res = await fetch(`${API_BASE_URL}/log/attempts`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ rows: batch }),
        })
      } catch {
        return // 通信できない: 箱に残して次の機会に再送
      }

      if (res.ok) {
        // 送信中に新しい記録が後ろへ追加されていても消さないよう、先頭の送った分だけ消す
        writeOutbox(readOutbox().slice(batch.length))
        continue
      }
      if (res.status === 400) {
        // 内容が不正で、何度送っても受け付けられない記録。詰まらないよう捨てる。
        console.error('[ログ] サーバに拒否された記録を破棄しました', batch.length)
        writeOutbox(readOutbox().slice(batch.length))
        continue
      }
      return // サーバ側の一時的な失敗: 箱に残して次の機会に再送
    }
  })().finally(() => {
    flushing = null
  })
  return flushing
}

/** 記録を送信待ちの箱に入れて、送信を試みる。 */
export function queueAttemptLogs(rows: AttemptLogRow[]): Promise<void> {
  if (rows.length > 0) {
    const box = readOutbox()
    box.push(...rows)
    writeOutbox(box.slice(-OUTBOX_MAX))
  }
  return flushAttemptLogs()
}
