/**
 * 参加者IDの入力ゲート。
 *
 * - IDが未入力なら入力画面だけを表示し、アプリ本体は表示しない
 * - IDが決まったら、学習データをその参加者専用の保存場所に切り替えてから本体を表示する
 *   （切り替え前に各画面が既定の保存場所を読み込んでしまうのを防ぐため）
 * - 合言葉のあるIDを新しい端末で使い始めるときは、合言葉を入れてもらう（サーバが確かめる）
 * - 本体を表示する前に、端末とサーバの進捗を合わせる（別の端末で進めた分を取り込み、
 *   端末にしか無い分をサーバに送る。services/progressSync.ts）
 * - 送れずに端末に溜まっている解答ログがあれば、このタイミングで送り直す
 */
import { useEffect, useState, type FormEvent, type ReactNode } from 'react'
import {
  useParticipantStore,
  normalizeParticipantId,
  PARTICIPANT_ID_MAX_LENGTH,
} from '../../store/participantStore'
import { useLearningStore } from '../../store/learningStore'
import { useCrosswordStore } from '../../store/crosswordStore'
import { flushAttemptLogs } from '../../services/logClient'
import { claimParticipant, type ClaimOutcome } from '../../services/participantClient'
import { startLiveRefresh, startProgressWatcher, syncParticipant } from '../../services/progressSync'
import './ParticipantGate.css'

const TAKEN_MESSAGE = (id: string) =>
  `ID「${id}」は別の端末ですでに使われています。配布されたIDをもう一度確かめてください。` +
  '（自分のIDで端末を変えた場合は、実験担当者に連絡してください）'
const UNREGISTERED_DEVICE_MESSAGE = (id: string) =>
  `この端末は ID「${id}」の端末として登録されていません。IDと合言葉を入力してください。`

function claimMessage(outcome: ClaimOutcome, id: string): string {
  switch (outcome) {
    case 'taken':
      return TAKEN_MESSAGE(id)
    case 'passcode_required':
      return `この端末で ID「${id}」を使うのは初めてです。IDカードに書かれた合言葉（数字6桁）を入力してください。`
    case 'wrong_passcode':
      return '合言葉が違います。IDカードをもう一度確かめてください。'
    case 'locked':
      return '合言葉の間違いが続いたため、しばらく入力できません。1時間ほど待つか、実験担当者に連絡してください。'
    default:
      return 'サーバに接続できないため、IDを確かめられません。少し待ってからもう一度お試しください。'
  }
}

function ParticipantForm({ notice }: { notice: string | null }) {
  const setParticipantId = useParticipantStore((s) => s.setParticipantId)
  const [value, setValue] = useState('')
  const [passcode, setPasscode] = useState('')
  // サーバに「合言葉が要る」と言われたら、合言葉の欄を出す
  const [askPasscode, setAskPasscode] = useState(false)
  const [error, setError] = useState<string | null>(notice)
  const [checking, setChecking] = useState(false)

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault()
    if (checking) return
    const id = normalizeParticipantId(value)
    if (!id) {
      setError(`英数字・ハイフン・アンダースコアで、${PARTICIPANT_ID_MAX_LENGTH}文字以内で入力してください`)
      return
    }
    if (askPasscode && !passcode.trim()) {
      setError('合言葉を入力してください。')
      return
    }
    // 同じIDを別の人が使っていないか、サーバに確かめてから使い始める
    setChecking(true)
    const { outcome } = await claimParticipant(id, askPasscode ? passcode.trim() : undefined)
    setChecking(false)
    if (outcome === 'ok') {
      setParticipantId(id)
      return
    }
    if (outcome === 'passcode_required' || outcome === 'wrong_passcode') setAskPasscode(true)
    if (outcome === 'wrong_passcode') setPasscode('')
    setError(claimMessage(outcome, id))
  }

  return (
    <div className="participant-gate">
      <form className="participant-gate__card" onSubmit={onSubmit}>
        <h1>参加者IDを入力</h1>
        <p>
          実験で配布されたID（例: <code>P01</code>）を入力してください。
          <br />
          解答の記録はこのIDで保存されます。<strong>本名は入力しないでください。</strong>
        </p>
        <input
          className="participant-gate__input"
          value={value}
          onChange={(e) => {
            setValue(e.target.value)
            setError(null)
          }}
          placeholder="P01"
          maxLength={PARTICIPANT_ID_MAX_LENGTH}
          autoFocus
          aria-label="参加者ID"
        />
        {askPasscode && (
          <input
            className="participant-gate__input"
            value={passcode}
            onChange={(e) => {
              setPasscode(e.target.value)
              setError(null)
            }}
            placeholder="合言葉（数字6桁）"
            inputMode="numeric"
            autoComplete="off"
            maxLength={12}
            autoFocus
            aria-label="合言葉"
          />
        )}
        {error && <div className="participant-gate__error">{error}</div>}
        <button type="submit" className="participant-gate__submit" disabled={checking}>
          {checking ? '確認中…' : 'はじめる'}
        </button>
      </form>
    </div>
  )
}

export function ParticipantGate({ children }: { children: ReactNode }) {
  const participantId = useParticipantStore((s) => s.participantId)
  const clearParticipantId = useParticipantStore((s) => s.clearParticipantId)
  const switchParticipant = useLearningStore((s) => s.switchParticipant)
  const [readyFor, setReadyFor] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)

  useEffect(() => {
    if (!participantId) return
    let cancelled = false
    void (async () => {
      // 端末に保存済みのIDも、別の端末で使われていないか確かめる
      // （この仕組みを入れる前から使っていたIDも、ここで自動的に登録される）。
      // サーバに届かないときは、記録が止まらないようそのまま使う。
      const { outcome, condition } = await claimParticipant(participantId)
      if (cancelled) return
      useParticipantStore.getState().setCondition(condition)
      if (outcome === 'taken') {
        setNotice(TAKEN_MESSAGE(participantId))
        clearParticipantId()
        return
      }
      if (outcome === 'passcode_required' || outcome === 'wrong_passcode' || outcome === 'locked') {
        // 担当者がこの端末の登録を取り消した場合など
        setNotice(UNREGISTERED_DEVICE_MESSAGE(participantId))
        clearParticipantId()
        return
      }
      // 前の参加者が開いていた盤面を持ち越さない（新しい参加者は自分の保存分だけを見る）
      if (useLearningStore.getState().userId !== participantId) {
        useCrosswordStore.getState().clearCurrentPuzzle()
      }
      // 端末とサーバの進捗を合わせてから読み込む（サーバに届かなければ端末の保存分で続ける）
      if (outcome === 'ok') await syncParticipant(participantId)
      if (cancelled) return
      await switchParticipant(participantId)
      startProgressWatcher()
      startLiveRefresh()
      if (cancelled) return
      setNotice(null)
      setReadyFor(participantId)
      void flushAttemptLogs()
    })()
    return () => {
      cancelled = true
    }
  }, [participantId, switchParticipant, clearParticipantId])

  if (!participantId) return <ParticipantForm notice={notice} />
  if (readyFor !== participantId) return <div className="participant-gate__loading">読み込み中…</div>

  return (
    <>
      <div className="participant-bar">
        <span>
          参加者ID: <strong>{participantId}</strong>
        </span>
        <button type="button" className="participant-bar__change" onClick={clearParticipantId}>
          変更
        </button>
      </div>
      {children}
    </>
  )
}
