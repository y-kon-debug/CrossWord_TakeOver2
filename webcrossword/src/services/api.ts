import type { CrosswordPuzzle } from '../types/crossword'

// API設定
const API_BASE_URL = (import.meta as any).env.VITE_API_BASE_URL || 'http://localhost:12000'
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

// APIエラー型
export class APIError extends Error {
  public readonly status: number
  public readonly response?: any

  constructor(message: string, status: number, response?: any) {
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

// FormData構築関数
export const createFormData = (urls: string[], files: File[]): FormData => {
  const formData = new FormData()

  // URLを追加
  urls.forEach((url, index) => {
    formData.append(`urls[${index}]`, url.trim())
  })

  // ファイルを追加
  files.forEach((file, index) => {
    formData.append(`files[${index}]`, file)
  })

  return formData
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

// XMLHttpRequestを使用したアップロード（進行状況追跡付き）
const fetchWithProgress = (
  url: string,
  formData: FormData,
  onProgress?: ProgressCallback
): Promise<Response> => {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()

    // タイムアウト設定
    xhr.timeout = API_TIMEOUT

    // 進行状況の監視
    if (onProgress) {
      xhr.upload.onprogress = (event) => {
        if (event.lengthComputable) {
          const progress = Math.round((event.loaded / event.total) * 30) // アップロードは0-30%
          onProgress(progress, 'ファイルアップロード中...')
        }
      }
    }

    // レスポンス処理
    xhr.onload = () => {
      const response = new Response(xhr.response, {
        status: xhr.status,
        statusText: xhr.statusText,
        headers: new Headers({
          'content-type': xhr.getResponseHeader('content-type') || ''
        })
      })
      resolve(response)
    }

    // エラー処理
    xhr.onerror = () => {
      reject(new APIError('ネットワークエラーが発生しました', 0))
    }

    xhr.ontimeout = () => {
      reject(new APIError('リクエストがタイムアウトしました', 0))
    }

    // リクエスト送信
    xhr.open('POST', url)
    xhr.send(formData)
  })
}

// SSE進行状況追跡関数

// メインのクロスワード生成API関数
// セッション開始（軽量なレスポンスを即座に取得）
async function startCrosswordGeneration(
  urls: string[],
  files: File[],
  onProgress?: ProgressCallback
): Promise<SessionResponse> {
  // 入力バリデーション
  validateInput(urls, files)

  console.log('generateCrossword: 生成準備中')
  onProgress?.(0, '生成準備中...')

  // FormData作成
  const formData = createFormData(urls, files)

  console.log(...formData.entries());

  console.log('generateCrossword: API呼び出し開始')
  // API呼び出し（セッション開始）
  const response = await fetchWithProgress(
    `${API_BASE_URL}/generate-crossword`,
    formData,
    onProgress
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

// メインのクロスワード生成関数
export const generateCrossword = async (
  urls: string[],
  files: File[],
  onProgress?: ProgressCallback
): Promise<CrosswordPuzzle> => {
  try {
    // 1. セッション開始API呼び出し
    const sessionResponse = await startCrosswordGeneration(urls, files, onProgress)

    console.log('セッション開始完了:', sessionResponse.session_id)
    onProgress?.(35, 'サーバーで処理中...')

    // 2. 即座にSSE接続開始して結果を取得
    return await trackProgressAndGetResult(sessionResponse.session_id, onProgress)

  } catch (error) {
    if (error instanceof APIError) {
      throw error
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

