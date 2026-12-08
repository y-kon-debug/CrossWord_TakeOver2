import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import {
  queueAttemptLogs,
  flushAttemptLogs,
  pendingAttemptLogCount,
  type AttemptLogRow,
} from './logClient'

const row = (term: string): AttemptLogRow => ({
  participantId: 'P01',
  clientTimestamp: 1000,
  lectureId: 'lec-01',
  conceptId: `lec-01::${term}`,
  term,
  correct: true,
  mistakeCount: 0,
  usedAdditionalHint: false,
  revealedAnswer: false,
})

describe('解答ログの送信', () => {
  beforeEach(() => {
    localStorage.clear()
  })
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('送信に成功したら送信待ちから消える', async () => {
    const fetchMock = vi.fn().mockResolvedValue({ ok: true, status: 200 })
    vi.stubGlobal('fetch', fetchMock)

    await queueAttemptLogs([row('アイ'), row('ウエ')])

    expect(fetchMock).toHaveBeenCalledTimes(1)
    const body = JSON.parse(fetchMock.mock.calls[0][1].body)
    expect(body.rows.map((r: AttemptLogRow) => r.term)).toEqual(['アイ', 'ウエ'])
    expect(pendingAttemptLogCount()).toBe(0)
  })

  it('通信できないときは端末に残り、次の送信でまとめて送られる', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')))
    await queueAttemptLogs([row('アイ')])
    expect(pendingAttemptLogCount()).toBe(1)

    const fetchMock = vi.fn().mockResolvedValue({ ok: true, status: 200 })
    vi.stubGlobal('fetch', fetchMock)
    await queueAttemptLogs([row('ウエ')])

    const body = JSON.parse(fetchMock.mock.calls[0][1].body)
    expect(body.rows.map((r: AttemptLogRow) => r.term)).toEqual(['アイ', 'ウエ'])
    expect(pendingAttemptLogCount()).toBe(0)
  })

  it('サーバの一時的な失敗(500)では捨てずに残す', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: false, status: 500 }))
    await queueAttemptLogs([row('アイ')])
    expect(pendingAttemptLogCount()).toBe(1)
  })

  it('不正として拒否(400)された記録は詰まらないよう捨てる', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {})
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: false, status: 400 }))
    await queueAttemptLogs([row('アイ')])
    expect(pendingAttemptLogCount()).toBe(0)
  })

  it('送るものが無ければ通信しない', async () => {
    const fetchMock = vi.fn()
    vi.stubGlobal('fetch', fetchMock)
    await flushAttemptLogs()
    expect(fetchMock).not.toHaveBeenCalled()
  })
})
