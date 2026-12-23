import type { CrosswordPuzzle } from '../types/crossword'
import {
  requestUploadUrls,
  uploadAllFilesToR2,
  R2FileRef,
  R2UploadError,
  CancellationToken
} from './r2Upload'

// API設定
const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || 'http://localhost:12000'
const API_TIMEOUT = 600000 // 10分（クロスワード生成は時間がかかる可能性があるため）

// APIレスポンス型
export interface GenerateCrosswordResponse {
  crossword: CrosswordPuzzle
  session_id: string
}

// セッション開始レスポンス型
export interface SessionResponse {
  session_id: string
  status: string
}

// R2クロスワード生成リクエスト型
export interface R2CrosswordRequest {
  urls: string[]
  r2_files: R2FileRef[]
  lang: string
  // 追加
  difficulty: string
  /** 出題語リスト（コースの単元から生成するとき）。無ければ資料の語から選ぶ。 */
  terms?: TermRequest[]
  participant_id?: string
  puzzle_id?: string
  lecture_id?: string
  recommended_difficulty?: string
}

/**
 * サーバへ渡す出題語（コースの CourseTerm に、この学習者の到達度を付けたもの）。
 * 到達度は、サーバが適応出題（到達度に合わせた語の選び方）をするときに使う。
 */
export interface TermRequest {
  term: string
  reading: string
  level: 'basic' | 'advanced'
  /** この語の判定。まだ出題されていなければ無し */
  zone?: 'known' | 'boundary' | 'unknown'
  mastery?: number
  /** この語に解答した回数 */
  attempts?: number
}

/** コースの単元から生成するときに付ける情報。 */
export interface CourseGenerationRequest {
  terms?: TermRequest[]
  participantId?: string
  /** 画面がこのパズルに付けるID（サーバの生成記録と解答記録を突き合わせるため） */
  puzzleId?: string
  lectureId?: string
  recommendedDifficulty?: string
}

// APIエラー型
export class APIError extends Error {
  public readonly status: number
  public readonly response?: unknown

  constructor(message: string, status: number, response?: unknown) {
    super(message)
    this.name = 'APIError'
    this.status = status
    this.response = response
  }
}

// バリデーション関数
export const validateUrls = (urls: string[]): void => {
  if (urls.length > 20) {
    throw new Error('URLは最大20個まで指定できます')
  }

  urls.forEach((url, index) => {
    if (!url.trim()) {
      throw new Error(`URL ${index + 1} が空です`)
    }

    try {
      const urlObj = new URL(url)
      if (!['http:', 'https:'].includes(urlObj.protocol)) {
        throw new Error(`URL ${index + 1} はhttp://またはhttps://で始まる必要があります`)
      }
    } catch (error) {
      if (error instanceof TypeError) {
        throw new Error(`URL ${index + 1} が無効な形式です: ${url}`)
      }
      throw error
    }
  })
}

export const validateFiles = (files: File[]): void => {
  if (files.length > 20) {
    throw new Error('ファイルは最大20個まで指定できます')
  }

  const MAX_FILE_SIZE = 4 * 1024 * 1024 * 1024 // 4GB

  files.forEach((file, index) => {
    // // PDF形式チェック
    // if (file.type !== 'application/pdf') {
    //   throw new Error(`ファイル ${index + 1} (${file.name}) はPDF形式である必要があります`)
    // }

    // ファイルサイズチェック
    if (file.size > MAX_FILE_SIZE) {
      throw new Error(`ファイル ${index + 1} (${file.name}) のサイズが4GBを超えています`)
    }
  })
}

export const validateInput = (urls: string[], files: File[]): void => {
  if (urls.length === 0 && files.length === 0) {
    throw new Error('URLまたはファイルを最低1つ指定してください')
  }

  validateUrls(urls)
  validateFiles(files)
}

// R2用バリデーション関数（URLsとR2FileRefsの組み合わせ）
export const validateR2Input = (urls: string[], r2Files: R2FileRef[]): void => {
  if (urls.length === 0 && r2Files.length === 0) {
    throw new Error('URLまたはファイルを最低1つ指定してください')
  }

  if (urls.length > 0) {
    validateUrls(urls)
  }

  if (r2Files.length > 20) {
    throw new Error('ファイルは最大20個まで指定できます')
  }
}

// R2リクエスト構築関数, 追加difficulty: string = 'normal'
export const createR2Request = (
  urls: string[],
  r2Files: R2FileRef[],
  lang: string = 'ja',
  difficulty: string = 'normal',
  course?: CourseGenerationRequest,
): R2CrosswordRequest => {
  const terms = course?.terms
  return {
    urls: urls.map(url => url.trim()),
    r2_files: r2Files,
    lang: lang,
    difficulty: difficulty,
    ...(terms && terms.length > 0 ? { terms } : {}),
    ...(course?.participantId ? { participant_id: course.participantId } : {}),
    ...(course?.puzzleId ? { puzzle_id: course.puzzleId } : {}),
    ...(course?.lectureId ? { lecture_id: course.lectureId } : {}),
    ...(course?.recommendedDifficulty ? { recommended_difficulty: course.recommendedDifficulty } : {}),
  }
}

// 進行状況コールバック型
export interface ProgressCallback {
  (progress: number, stage: string): void
}

// SSE進行状況更新型
export interface ProgressUpdate {
  session_id: string;
  stage: string;
  message: string;
  timestamp: number;
  crossword?: CrosswordPuzzle; // completed時のみ設定
}

// R2リクエストを使用したAPI呼び出し
const sendR2Request = async (
  url: string,
  request: R2CrosswordRequest
): Promise<Response> => {
  const response = await fetch(url, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify(request),
    signal: AbortSignal.timeout(API_TIMEOUT)
  })

  return response
}

// SSE進行状況追跡関数

// R2ベースのクロスワード生成（ファイル→R2アップロード→API呼び出し）
async function startR2CrosswordGeneration(
  urls: string[],
  files: File[],
  lang: string = 'ja',
  // 追加
  difficulty: string = 'normal',
  course: CourseGenerationRequest | undefined,
  onProgress?: ProgressCallback,
  cancellationToken?: CancellationToken
): Promise<SessionResponse> {
  // 入力バリデーション
  validateInput(urls, files)

  console.log('generateCrossword: 生成準備中')
  onProgress?.(0, '生成準備中...')

  let r2Files: R2FileRef[] = []

  // ファイルがある場合はR2にアップロード
  if (files.length > 0) {
    console.log('generateCrossword: R2アップロード開始')

    try {
      // Step 1: アップロードURLを取得
      onProgress?.(2, 'アップロードURLを取得中...')
      const uploadUrlsResponse = await requestUploadUrls(files)

      // Step 2: R2に並列アップロード (0-25%の進行状況)
      onProgress?.(5, 'ファイルをR2にアップロード中...')
      r2Files = await uploadAllFilesToR2(
        files,
        uploadUrlsResponse.upload_urls,
        onProgress,
        cancellationToken
      )

      console.log('generateCrossword: R2アップロード完了')
      onProgress?.(25, 'ファイルアップロード完了、サーバーに送信中...')

    } catch (error) {
      if (error instanceof R2UploadError) {
        throw new APIError(`ファイルアップロードエラー: ${error.message}`, 400)
      }
      throw error
    }
  }

  // Step 3: R2ファイル参照をバックエンドに送信
  const r2Request = createR2Request(urls, r2Files, lang, difficulty, course)

  console.log('generateCrossword: API呼び出し開始')
  onProgress?.(28, 'サーバーで処理開始...')

  const response = await sendR2Request(
    `${API_BASE_URL}/generate-crossword-r2`,
    r2Request
  )

  console.log('generateCrossword: セッションレスポンス受信')

  if (!response.ok) {
    let errorMessage = 'サーバーエラーが発生しました'

    try {
      const errorResponse = await response.json()
      if (errorResponse.error) {
        errorMessage = errorResponse.error
      }
    } catch {
      // JSON解析エラーは無視（デフォルトメッセージを使用）
      console.log('セッション開始: JSON Parse Error')
    }

    throw new APIError(errorMessage, response.status)
  }

  return await response.json()
}

// ステージに基づいて進行状況を計算
function mapStageToProgress(stage: string): number {
  switch (stage) {
    case 'initializing':
      return 32
    case 'parsing':
      return 35
    case 'text_extraction':
      return 40
    case 'word_analysis':
      return 45
    case 'word_analysis_tfidf':
      return 48
    case 'word_analysis_filtering':
      return 50
    case 'word_analysis_context':
      return 52
    case 'board_generation':
      return 60
    case 'clue_generation':
      return 80
    case 'completed':
      return 100
    default:
      return 50 // デフォルト値
  }
}

// SSE経由で進行状況を追跡し、最終結果を取得
async function trackProgressAndGetResult(
  sessionId: string,
  onProgress?: ProgressCallback
): Promise<CrosswordPuzzle> {
  return new Promise((resolve, reject) => {
    const eventSource = new EventSource(
      `${API_BASE_URL}/progress?session_id=${encodeURIComponent(sessionId)}`
    )

    console.log('SSE接続開始:', sessionId)

    eventSource.onmessage = (event) => {
      try {
        const update: ProgressUpdate = JSON.parse(event.data)
        console.log('SSE受信:', update)

        // プログレス更新
        const progress = mapStageToProgress(update.stage)
        onProgress?.(progress, update.message)

        // 完了時の処理
        if (update.stage === 'completed' && update.crossword) {
          console.log('クロスワード生成完了')
          eventSource.close()
          resolve(update.crossword)
        } else if (update.stage === 'error') {
          console.log('クロスワード生成エラー:', update.message)
          eventSource.close()
          reject(new APIError(update.message, 500))
        }
      } catch (error) {
        console.warn('SSE メッセージの解析に失敗:', error)
      }
    }

    eventSource.onerror = (error) => {
      console.warn('SSE接続エラー:', error)
      eventSource.close()
      reject(new APIError('SSE接続に失敗しました', 500))
    }

    // タイムアウト設定
    setTimeout(() => {
      eventSource.close()
      reject(new APIError('クロスワード生成がタイムアウトしました', 408))
    }, API_TIMEOUT)
  })
}

// メインのクロスワード生成関数（R2ベース）
export const generateCrossword = async (
  urls: string[],
  files: File[],
  lang: string = 'ja',
  // 追加
  difficulty: string = 'normal',
  onProgress?: ProgressCallback,
  cancellationToken?: CancellationToken,
  course?: CourseGenerationRequest,
): Promise<CrosswordPuzzle> => {
  try {
    // 1. R2アップロード → セッション開始API呼び出し
    const sessionResponse = await startR2CrosswordGeneration(urls, files, lang, difficulty, course, onProgress, cancellationToken)

    console.log('セッション開始完了:', sessionResponse.session_id)
    onProgress?.(30, 'サーバーで処理中...')

    // 2. 即座にSSE接続開始して結果を取得 (30-100%の進行状況)
    return await trackProgressAndGetResult(sessionResponse.session_id, onProgress)

  } catch (error) {
    if (error instanceof APIError) {
      throw error
    }

    if (error instanceof R2UploadError) {
      // R2アップロードエラーをAPIエラーに変換
      throw new APIError(`ファイルアップロード失敗: ${error.message}`, 400)
    }

    if (error instanceof Error) {
      // バリデーションエラーなど
      throw new APIError(error.message, 400)
    }

    // 予期しないエラー
    throw new APIError('予期しないエラーが発生しました', 500, error)
  }
}

// HTTPステータスコードに基づくエラーメッセージ
export const getErrorMessage = (error: APIError): string => {
  switch (error.status) {
    case 0:
      return 'サーバーに接続できません。ネットワーク接続を確認してください。'
    case 400:
      return error.message || '入力内容に問題があります。'
    case 413:
      return 'ファイルサイズまたは数量が制限を超えています。'
    case 422:
      return 'データの形式に問題があります。'
    case 500:
      return 'サーバー内部エラーが発生しました。しばらく時間をおいて再試行してください。'
    case 503:
      return 'サービスが一時的に利用できません。しばらく時間をおいて再試行してください。'
    default:
      return error.message || `サーバーエラー (${error.status})`
  }
}

