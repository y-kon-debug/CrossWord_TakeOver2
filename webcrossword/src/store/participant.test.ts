import { describe, it, expect, beforeEach } from 'vitest'
import { normalizeParticipantId } from './participantStore'
import { useLearningStore } from './learningStore'

describe('normalizeParticipantId', () => {
  it('前後の空白を除き大文字に統一する', () => {
    expect(normalizeParticipantId('  p01 ')).toBe('P01')
    expect(normalizeParticipantId('lab_a-3')).toBe('LAB_A-3')
  })

  it('空・長すぎ・使えない文字は null', () => {
    expect(normalizeParticipantId('')).toBeNull()
    expect(normalizeParticipantId('   ')).toBeNull()
    expect(normalizeParticipantId('A'.repeat(33))).toBeNull()
    expect(normalizeParticipantId('山田')).toBeNull()
    expect(normalizeParticipantId('P 01')).toBeNull()
    expect(normalizeParticipantId('P01,x')).toBeNull()
  })
})

describe('参加者ごとに学習データを分ける', () => {
  const store = () => useLearningStore.getState()
  const attempt = {
    conceptId: 'lec-01::across-1',
    lectureId: 'lec-01',
    correct: true,
    mistakeCount: 0,
    usedAdditionalHint: false,
    revealedAnswer: false,
  }

  beforeEach(() => {
    localStorage.clear()
  })

  it('記録には参加者IDが入り、別の参加者には見えない', async () => {
    await store().switchParticipant('P01')
    await store().recordAttempt(attempt)
    expect(store().attempts).toHaveLength(1)
    expect(store().attempts[0].userId).toBe('P01')

    await store().switchParticipant('P02')
    expect(store().attempts).toHaveLength(0)

    // P01 に戻れば元の記録が読み込まれる
    await store().switchParticipant('P01')
    expect(store().attempts).toHaveLength(1)
  })
})
