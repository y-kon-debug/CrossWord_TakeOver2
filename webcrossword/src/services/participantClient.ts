/**
 * 参加者IDをサーバに登録し、同じIDが別の人（別の端末）で使われないようにする。
 *
 * ブラウザごとに一度だけランダムな「端末キー」を作って保存し、IDと一緒に送る。
 * サーバは最初にそのIDを使った端末キーを覚えておき、別の端末キーからの同じIDを断る。
 */

const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || 'http://localhost:12000'
const DEVICE_TOKEN_KEY = 'deviceToken'

export type ClaimOutcome =
  /** 使ってよい（新規登録、またはこの端末で登録済み） */
  | 'ok'
  /** 別の端末で使われている（合言葉の無いID） */
  | 'taken'
  /** この端末はまだ登録されていない。合言葉の入力が要る */
  | 'passcode_required'
  /** 合言葉が違う */
  | 'wrong_passcode'
  /** 合言葉の間違いが続いたため、しばらく受け付けない */
  | 'locked'
  /** サーバに届かない・サーバ側の不具合で確かめられない */
  | 'unreachable'

/** ランダムな端末キー（32桁の16進）。http でも使える getRandomValues で作る。 */
function newDeviceToken(): string {
  const bytes = new Uint8Array(16)
  crypto.getRandomValues(bytes)
  return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('')
}

/** この端末の端末キー（無ければ作って保存する）。 */
export function getDeviceToken(): string {
  try {
    const saved = localStorage.getItem(DEVICE_TOKEN_KEY)
    if (saved) return saved
    const token = newDeviceToken()
    localStorage.setItem(DEVICE_TOKEN_KEY, token)
    return token
  } catch {
    // 保存できない環境では、このページを開いている間だけ使うキーにする
    return newDeviceToken()
  }
}

/**
 * 評価実験の出題方式。実験担当者がサーバの conditions.csv で参加者ごとに割り当てる。
 * - adaptive: 学習者の到達度に合わせて出題する（おすすめ難易度も出す）
 * - fixed: 到達度を使わずに出題する
 */
export type StudyCondition = 'adaptive' | 'fixed'

export interface ClaimResult {
  outcome: ClaimOutcome
  /** サーバが返した出題方式（届かなかった・古いサーバなら null） */
  condition: StudyCondition | null
}

/**
 * 参加者IDをこの端末で使ってよいか、サーバに確かめて登録する。出題方式も受け取る。
 * 合言葉のあるIDを新しい端末で使い始めるときは、passcode に合言葉を渡す。
 */
export async function claimParticipant(participantId: string, passcode?: string): Promise<ClaimResult> {
  try {
    const res = await fetch(`${API_BASE_URL}/participants/claim`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        participantId,
        deviceToken: getDeviceToken(),
        ...(passcode ? { passcode } : {}),
      }),
    })
    if (res.ok) {
      let condition: StudyCondition | null = null
      try {
        const body = await res.json()
        if (body?.condition === 'adaptive' || body?.condition === 'fixed') condition = body.condition
      } catch {
        // 本文が読めなくても登録はできている
      }
      return { outcome: 'ok', condition }
    }
    const outcome: ClaimOutcome =
      res.status === 409
        ? 'taken'
        : res.status === 401
          ? 'passcode_required'
          : res.status === 403
            ? 'wrong_passcode'
            : res.status === 429
              ? 'locked'
              : 'unreachable'
    return { outcome, condition: null }
  } catch {
    return { outcome: 'unreachable', condition: null }
  }
}

/** 参加者IDをこの端末で使ってよいか、サーバに確かめて登録する。 */
export async function claimParticipantId(participantId: string): Promise<ClaimOutcome> {
  return (await claimParticipant(participantId)).outcome
}
