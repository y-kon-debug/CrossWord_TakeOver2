/**
 * 参加者ID（評価実験で学習者を識別するためのID）。
 *
 * 本名ではなく `P01` のような実験用IDを入れてもらう想定。
 * 端末に保存し、以後の解答記録（ログ・学習データ）はこのIDに紐づく。
 */
import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import type { StudyCondition } from '../services/participantClient'

export const PARTICIPANT_ID_MAX_LENGTH = 32

/**
 * 入力を参加者IDとして正規化する。使えない場合は null。
 * - 前後の空白を除き、大文字に統一（p01 と P01 が別人扱いになるのを防ぐ）
 * - 英数字と - _ のみ、1〜32文字
 */
export function normalizeParticipantId(raw: string): string | null {
  const id = raw.trim().toUpperCase()
  if (id.length === 0 || id.length > PARTICIPANT_ID_MAX_LENGTH) return null
  if (!/^[A-Z0-9_-]+$/.test(id)) return null
  return id
}

interface ParticipantStore {
  participantId: string | null
  /**
   * 評価実験の出題方式（サーバから受け取る。端末には保存しない）。
   * null はまだ分からない（サーバに届かない）状態で、その間はおすすめ難易度を出さない。
   */
  condition: StudyCondition | null
  setParticipantId: (id: string) => void
  setCondition: (condition: StudyCondition | null) => void
  clearParticipantId: () => void
}

export const useParticipantStore = create<ParticipantStore>()(
  persist(
    (set) => ({
      participantId: null,
      condition: null,
      setParticipantId: (id) => set({ participantId: id }),
      setCondition: (condition) => set({ condition }),
      clearParticipantId: () => set({ participantId: null, condition: null }),
    }),
    // 出題方式は実験担当者が途中で変えることがあるので保存せず、毎回サーバに確かめる
    { name: 'participant', partialize: (s) => ({ participantId: s.participantId }) },
  ),
)
