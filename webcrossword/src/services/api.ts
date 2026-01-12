import type { CrosswordPuzzle } from '../types/crossword'

// API設定
const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || 'http://localhost:12000'
const API_TIMEOUT = 300000 // 5分（クロスワード生成は時間がかかる可能性があるため）

// APIレスポンス型
export interface GenerateCrosswordResponse {
  crossword: CrosswordPuzzle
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
    // PDF形式チェック
    if (file.type !== 'application/pdf') {
      throw new Error(`ファイル ${index + 1} (${file.name}) はPDF形式である必要があります`)
    }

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

// メインのクロスワード生成API関数
export const generateCrossword = async (
  urls: string[],
  files: File[],
  onProgress?: ProgressCallback
): Promise<CrosswordPuzzle> => {
  try {
    // 入力バリデーション
    validateInput(urls, files)

    // 進行状況: 準備完了
    onProgress?.(0, '生成準備中...')

    // FormData作成
    const formData = createFormData(urls, files)

    // API呼び出し
    const response = await fetchWithProgress(
      `${API_BASE_URL}/generate-crossword`,
      formData,
      onProgress
    )

    // アップロード完了後の進行状況更新
    onProgress?.(35, 'テキスト抽出中...')

    // レスポンス処理
    if (!response.ok) {
      let errorMessage = 'サーバーエラーが発生しました'

      try {
        const errorResponse = await response.json()
        if (errorResponse.error) {
          errorMessage = errorResponse.error
        }
      } catch {
        // JSON解析エラーは無視（デフォルトメッセージを使用）
      }

      throw new APIError(errorMessage, response.status)
    }

    // レスポンスのJSON解析
    const data: GenerateCrosswordResponse = await response.json()

    // 進行状況: 完了
    onProgress?.(100, '生成完了!')

    if (!data.crossword) {
      throw new APIError('レスポンスが無効です', response.status, data)
    }

    return data.crossword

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

// リトライ機能付きの生成関数
export const generateCrosswordWithRetry = async (
  urls: string[],
  files: File[],
  onProgress?: ProgressCallback,
  maxRetries: number = 2
): Promise<CrosswordPuzzle> => {
  let lastError: APIError | null = null

  for (let attempt = 1; attempt <= maxRetries + 1; attempt++) {
    try {
      if (attempt > 1) {
        onProgress?.(0, `再試行中 (${attempt - 1}/${maxRetries})...`)
        // 指数バックオフ（1秒、2秒、4秒...）
        await new Promise(resolve => setTimeout(resolve, Math.pow(2, attempt - 2) * 1000))
      }

      return await generateCrossword(urls, files, onProgress)

    } catch (error) {
      if (error instanceof APIError) {
        lastError = error

        // リトライしないエラー（クライアントエラー）
        if (error.status >= 400 && error.status < 500 && error.status !== 408) {
          throw error
        }

        // 最後の試行でもエラーの場合
        if (attempt === maxRetries + 1) {
          throw error
        }
      } else {
        throw error
      }
    }
  }

  throw lastError || new APIError('予期しないエラーが発生しました', 500)
}