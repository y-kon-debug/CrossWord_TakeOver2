import type { ProgressCallback } from './api'

// API設定
const API_BASE_URL = (import.meta as any).env.VITE_API_BASE_URL || 'http://localhost:12000'
const MAX_RETRY_ATTEMPTS = 3
const INITIAL_RETRY_DELAY = 1000 // 1秒

// レスポンス型定義
export interface UploadUrlsResponse {
  session_id: string
  upload_urls: UploadUrl[]
}

export interface UploadUrl {
  file_id: string
  upload_url: string
  download_url: string
}

export interface FileUploadInfo {
  filename: string
  content_type: string
  size: number
}

export interface R2FileRef {
  file_id: string
  download_url: string
  original_filename: string
  size: number
  content_type: string
}

// エラー型定義
export class R2UploadError extends Error {
  public readonly code: string
  public readonly file?: File
  public readonly retryable: boolean

  constructor(message: string, code: string, file?: File, retryable = false) {
    super(message)
    this.name = 'R2UploadError'
    this.code = code
    this.file = file
    this.retryable = retryable
  }
}

// キャンセレーション用のトークン
export class CancellationToken {
  private _isCancelled = false

  cancel(): void {
    this._isCancelled = true
  }

  get isCancelled(): boolean {
    return this._isCancelled
  }
}

/**
 * バックエンドから presigned upload URLs を取得
 */
export async function requestUploadUrls(files: File[]): Promise<UploadUrlsResponse> {
  const fileInfos: FileUploadInfo[] = files.map(file => ({
    filename: file.name,
    content_type: file.type || 'application/octet-stream',
    size: file.size
  }))

  const response = await fetch(`${API_BASE_URL}/generate-upload-urls`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({ files: fileInfos })
  })

  if (!response.ok) {
    let errorMessage = 'アップロードURL生成に失敗しました'
    try {
      const errorData = await response.json()
      if (errorData.error) {
        errorMessage = errorData.error
      }
    } catch {
      // JSON解析失敗時はデフォルトメッセージを使用
    }
    throw new R2UploadError(errorMessage, 'UPLOAD_URL_GENERATION_FAILED')
  }

  return await response.json()
}

/**
 * 単一ファイルを R2 にアップロード（リトライロジック付き）
 */
export async function uploadFileToR2(
  file: File,
  uploadUrl: string,
  onProgress?: ProgressCallback,
  cancellationToken?: CancellationToken,
  attemptNumber = 1
): Promise<void> {
  if (cancellationToken?.isCancelled) {
    throw new R2UploadError('アップロードがキャンセルされました', 'CANCELLED', file)
  }

  try {
    await performSingleUpload(file, uploadUrl, onProgress, cancellationToken)
  } catch (error) {
    // リトライ可能なエラーかチェック
    const isRetryable = isRetryableError(error)

    if (isRetryable && attemptNumber < MAX_RETRY_ATTEMPTS && !cancellationToken?.isCancelled) {
      // 指数バックオフでリトライ
      const delay = INITIAL_RETRY_DELAY * Math.pow(2, attemptNumber - 1)
      console.warn(`ファイル ${file.name} のアップロード失敗（試行 ${attemptNumber}/${MAX_RETRY_ATTEMPTS}）、${delay}ms 後にリトライします:`, error)

      await sleep(delay)
      return uploadFileToR2(file, uploadUrl, onProgress, cancellationToken, attemptNumber + 1)
    }

    // リトライ不可能またはリトライ回数超過
    throw new R2UploadError(
      `ファイル ${file.name} のアップロードに失敗しました: ${error instanceof Error ? error.message : String(error)}`,
      'UPLOAD_FAILED',
      file,
      isRetryable
    )
  }
}

/**
 * 実際のアップロード処理
 */
async function performSingleUpload(
  file: File,
  uploadUrl: string,
  onProgress?: ProgressCallback,
  cancellationToken?: CancellationToken
): Promise<void> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()

    // プログレストラッキング
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable && onProgress) {
        const progress = Math.round((event.loaded / event.total) * 100)
        onProgress(progress, `${file.name} アップロード中...`)
      }
    }

    // 完了時
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        resolve()
      } else {
        reject(new Error(`HTTP ${xhr.status}: ${xhr.statusText}`))
      }
    }

    // エラー時
    xhr.onerror = () => {
      reject(new Error('ネットワークエラーが発生しました'))
    }

    // タイムアウト時
    xhr.ontimeout = () => {
      reject(new Error('アップロードがタイムアウトしました'))
    }

    // キャンセレーション
    if (cancellationToken) {
      const checkCancellation = () => {
        if (cancellationToken.isCancelled) {
          xhr.abort()
          reject(new Error('アップロードがキャンセルされました'))
        }
      }

      // 定期的にキャンセル状態をチェック
      const intervalId = setInterval(checkCancellation, 100)

      xhr.onloadend = () => {
        clearInterval(intervalId)
      }
    }

    // タイムアウト設定（大きなファイル用に30分）
    xhr.timeout = 30 * 60 * 1000

    // リクエスト開始
    xhr.open('PUT', uploadUrl)
    xhr.setRequestHeader('Content-Type', file.type || 'application/octet-stream')
    // xhr.setRequestHeader('Content-Length', file.size.toString())
    // xhr.setRequestHeader('x-amz-acl', 'private')
    xhr.send(file)
  })
}

/**
 * 複数ファイルを並列でR2にアップロード
 */
export async function uploadAllFilesToR2(
  files: File[],
  uploadUrls: UploadUrl[],
  onProgress?: ProgressCallback,
  cancellationToken?: CancellationToken
): Promise<R2FileRef[]> {
  if (files.length !== uploadUrls.length) {
    throw new R2UploadError(
      'ファイル数とアップロードURL数が一致しません',
      'MISMATCH_FILES_URLS'
    )
  }

  if (files.length === 0) {
    return []
  }

  // 各ファイルの進行状況を追跡
  const fileProgresses: number[] = new Array(files.length).fill(0)
  let completedFiles = 0

  const updateOverallProgress = () => {
    // 個別ファイルの進行状況を平均して全体の進行状況を計算
    const totalProgress = fileProgresses.reduce((sum, progress) => sum + progress, 0)
    const averageProgress = totalProgress / files.length

    // R2アップロードは全体の0-25%に対応
    const overallProgress = Math.round(averageProgress * 0.25)
    const message = completedFiles === files.length
      ? 'すべてのファイルのアップロードが完了しました'
      : `ファイルアップロード中... (${completedFiles}/${files.length} 完了)`

    onProgress?.(overallProgress, message)
  }

  // 各ファイルのアップロード処理
  const uploadPromises = files.map(async (file, index) => {
    const uploadUrl = uploadUrls[index]

    try {
      await uploadFileToR2(
        file,
        uploadUrl.upload_url,
        (progress, _stage) => {
          fileProgresses[index] = progress
          updateOverallProgress()
        },
        cancellationToken
      )

      completedFiles++
      fileProgresses[index] = 100
      updateOverallProgress()

      // R2ファイルリファレンスを作成
      const r2FileRef: R2FileRef = {
        file_id: uploadUrl.file_id,
        download_url: uploadUrl.download_url,
        original_filename: file.name,
        size: file.size,
        content_type: file.type || 'application/octet-stream'
      }

      return r2FileRef

    } catch (error) {
      // エラー時もcountを更新
      completedFiles++
      updateOverallProgress()
      throw error
    }
  })

  // 並列実行して結果を待つ
  try {
    return await Promise.all(uploadPromises)
  } catch (error) {
    // いずれかのファイルアップロードが失敗した場合
    if (error instanceof R2UploadError) {
      throw error
    }
    throw new R2UploadError(
      `ファイルアップロード中にエラーが発生しました: ${error instanceof Error ? error.message : String(error)}`,
      'UPLOAD_BATCH_FAILED'
    )
  }
}

/**
 * エラーがリトライ可能かどうかを判定
 */
function isRetryableError(error: unknown): boolean {
  if (error instanceof Error) {
    const message = error.message.toLowerCase()

    // ネットワークエラー、タイムアウト、一時的なサーバーエラーはリトライ可能
    return (
      message.includes('network') ||
      message.includes('timeout') ||
      message.includes('fetch') ||
      message.includes('503') ||
      message.includes('502') ||
      message.includes('504')
    )
  }

  return false
}

/**
 * 指定されたミリ秒待機
 */
function sleep(ms: number): Promise<void> {
  return new Promise(resolve => setTimeout(resolve, ms))
}

/**
 * アップロード状況の詳細情報
 */
export interface UploadStatus {
  totalFiles: number
  completedFiles: number
  failedFiles: number
  currentFile?: string
  overallProgress: number
}

/**
 * アップロード統計を取得するヘルパー関数
 */
export function createUploadStatusTracker(totalFiles: number) {
  let completedFiles = 0
  let failedFiles = 0
  let currentFile = ''

  return {
    setCurrentFile(filename: string) {
      currentFile = filename
    },

    markCompleted() {
      completedFiles++
    },

    markFailed() {
      failedFiles++
    },

    getStatus(): UploadStatus {
      return {
        totalFiles,
        completedFiles,
        failedFiles,
        currentFile,
        overallProgress: Math.round((completedFiles / totalFiles) * 100)
      }
    },

    isComplete(): boolean {
      return (completedFiles + failedFiles) === totalFiles
    }
  }
}