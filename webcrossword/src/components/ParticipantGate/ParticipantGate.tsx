/**
 * 参加者IDの入力ゲート。
 *
 * - IDが未入力なら入力画面だけを表示し、アプリ本体は表示しない
 * - IDが決まったら、学習データをその参加者専用の保存場所に切り替えてから本体を表示する
 *   （切り替え前に各画面が既定の保存場所を読み込んでしまうのを防ぐため）
 * - 送れずに端末に溜まっている解答ログがあれば、このタイミングで送り直す
 */
import { useEffect, useState, type FormEvent, type ReactNode } from 'react'
import {
  useParticipantStore,
  normalizeParticipantId,
  PARTICIPANT_ID_MAX_LENGTH,
} from '../../store/participantStore'
import { useLearningStore } from '../../store/learningStore'
import { flushAttemptLogs } from '../../services/logClient'
import './ParticipantGate.css'

function ParticipantForm() {
  const setParticipantId = useParticipantStore((s) => s.setParticipantId)
  const [value, setValue] = useState('')
  const [error, setError] = useState<string | null>(null)

  const onSubmit = (e: FormEvent) => {
    e.preventDefault()
    const id = normalizeParticipantId(value)
    if (!id) {
      setError(`英数字・ハイフン・アンダースコアで、${PARTICIPANT_ID_MAX_LENGTH}文字以内で入力してください`)
      return
    }
    setParticipantId(id)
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
        {error && <div className="participant-gate__error">{error}</div>}
        <button type="submit" className="participant-gate__submit">
          はじめる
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

  useEffect(() => {
    if (!participantId) return
    let cancelled = false
    void switchParticipant(participantId).then(() => {
      if (!cancelled) setReadyFor(participantId)
      void flushAttemptLogs()
    })
    return () => {
      cancelled = true
    }
  }, [participantId, switchParticipant])

  if (!participantId) return <ParticipantForm />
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
