import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import { claimParticipant, claimParticipantId, getDeviceToken } from './participantClient'

describe('参加者IDの登録', () => {
  beforeEach(() => {
    localStorage.clear()
  })
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('端末キーは一度作ったら同じものを使い続ける', () => {
    const a = getDeviceToken()
    expect(a).toMatch(/^[0-9a-f]{32}$/)
    expect(getDeviceToken()).toBe(a)
  })

  it('IDと端末キーを送り、結果を ok / taken / unreachable に分ける', async () => {
    const fetchMock = vi.fn().mockResolvedValue({ ok: true, status: 200 })
    vi.stubGlobal('fetch', fetchMock)
    expect(await claimParticipantId('P01')).toBe('ok')
    const body = JSON.parse(fetchMock.mock.calls[0][1].body)
    expect(body).toEqual({ participantId: 'P01', deviceToken: getDeviceToken() })

    vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: false, status: 409 }))
    expect(await claimParticipantId('P01')).toBe('taken')

    vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: false, status: 500 }))
    expect(await claimParticipantId('P01')).toBe('unreachable')

    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('network')))
    expect(await claimParticipantId('P01')).toBe('unreachable')
  })

  it('サーバが返した出題方式を受け取る（無い・読めないときは null）', async () => {
    const reply = (body: unknown) =>
      vi.fn().mockResolvedValue({ ok: true, status: 200, json: () => Promise.resolve(body) })
    vi.stubGlobal('fetch', reply({ status: 'ok', condition: 'fixed' }))
    expect(await claimParticipant('P01')).toEqual({ outcome: 'ok', condition: 'fixed' })
    vi.stubGlobal('fetch', reply({ status: 'ok', condition: 'adaptive' }))
    expect((await claimParticipant('P01')).condition).toBe('adaptive')
    vi.stubGlobal('fetch', reply({ status: 'ok' }))
    expect(await claimParticipant('P01')).toEqual({ outcome: 'ok', condition: null })
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: true, status: 200 }))
    expect(await claimParticipant('P01')).toEqual({ outcome: 'ok', condition: null })
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: false, status: 409 }))
    expect(await claimParticipant('P01')).toEqual({ outcome: 'taken', condition: null })
  })

  it('合言葉が要る・違う・締め出し中を見分け、合言葉を送る', async () => {
    const status = (code: number) => vi.fn().mockResolvedValue({ ok: false, status: code })
    vi.stubGlobal('fetch', status(401))
    expect((await claimParticipant('P01')).outcome).toBe('passcode_required')
    vi.stubGlobal('fetch', status(403))
    expect((await claimParticipant('P01', '000000')).outcome).toBe('wrong_passcode')
    vi.stubGlobal('fetch', status(429))
    expect((await claimParticipant('P01', '000000')).outcome).toBe('locked')
    const ok = vi.fn().mockResolvedValue({ ok: true, status: 200, json: () => Promise.resolve({ status: 'registered' }) })
    vi.stubGlobal('fetch', ok)
    expect((await claimParticipant('P01', '123456')).outcome).toBe('ok')
    expect(JSON.parse(ok.mock.calls[0][1].body)).toMatchObject({ participantId: 'P01', passcode: '123456' })
  })
})
