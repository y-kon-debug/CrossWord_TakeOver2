import React, { useState, useRef, DragEvent, ChangeEvent } from 'react'
import { ENABLE_IMAGE_UPLOAD } from '../../config'
import './FileUpload.css'

// ファイルのアップロード状態
export interface FileUploadStatus {
  file: File
  status: 'pending' | 'uploading' | 'completed' | 'error'
  progress?: number
  errorMessage?: string
  uploadId?: string
}

interface FileUploadProps {
  files: File[]
  onChange: (files: File[]) => void
  maxFiles?: number
  maxFileSize?: number // バイト単位
  disabled?: boolean
  // R2アップロード関連props
  uploadStatuses?: FileUploadStatus[]
  onFileStatusChange?: (statuses: FileUploadStatus[]) => void
  showUploadProgress?: boolean
}

export const FileUpload: React.FC<FileUploadProps> = ({
  files,
  onChange,
  maxFiles = 20,
  maxFileSize = 4 * 1024 * 1024 * 1024, // 4GB
  disabled = false,
  uploadStatuses = [],
  // onFileStatusChange,
  showUploadProgress = false
}) => {
  const [dragOver, setDragOver] = useState(false)
  const [errors, setErrors] = useState<string[]>([])
  const fileInputRef = useRef<HTMLInputElement>(null)

  // アップロード状態関連のヘルパー関数
  const getFileUploadStatus = (file: File): FileUploadStatus | undefined => {
    return uploadStatuses.find(status =>
      status.file.name === file.name &&
      status.file.size === file.size &&
      status.file.lastModified === file.lastModified
    )
  }

  const getStatusIcon = (status: FileUploadStatus['status']): string => {
    switch (status) {
      case 'pending':
        return '⏳'
      case 'uploading':
        return '⬆️'
      case 'completed':
        return '✅'
      case 'error':
        return '❌'
      default:
        return '📁'
    }
  }

  const getStatusMessage = (status: FileUploadStatus): string => {
    switch (status.status) {
      case 'pending':
        return 'アップロード待機中...'
      case 'uploading':
        return status.progress !== undefined
          ? `R2にアップロード中... ${Math.round(status.progress)}%`
          : 'R2にアップロード中...'
      case 'completed':
        return 'アップロード完了'
      case 'error':
        return `アップロードエラー: ${status.errorMessage || '不明なエラー'}`
      default:
        return ''
    }
  }

  // ファイルサイズをフォーマット
  const formatFileSize = (bytes: number): string => {
    if (bytes === 0) return '0 Bytes'
    const k = 1024
    const sizes = ['Bytes', 'KB', 'MB', 'GB']
    const i = Math.floor(Math.log(bytes) / Math.log(k))
    return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i]
  }

  // ファイルの検証
  const validateFiles = (fileList: FileList | File[]): { validFiles: File[]; errors: string[] } => {
    const newErrors: string[] = []
    const validFiles: File[] = []
    const fileArray = Array.from(fileList)

    fileArray.forEach((file, index) => {
      // 画像機能がオフのときは画像ファイルを拒否する（Vision API課金を防ぐ）
      if (!ENABLE_IMAGE_UPLOAD && file.type.startsWith('image/')) {
        newErrors.push(`ファイル ${index + 1} "${file.name}" は画像のため利用できません（画像機能は無効です）`)
        return
      }

      // ファイルサイズチェック
      if (file.size > maxFileSize) {
        newErrors.push(`ファイル ${index + 1} "${file.name}" のサイズが ${formatFileSize(maxFileSize)} を超えています`)
        return
      }

      validFiles.push(file)
    })

    return { validFiles, errors: newErrors }
  }

  // ファイル追加処理
  const addFiles = (newFiles: File[]) => {
    const { validFiles, errors: validationErrors } = validateFiles(newFiles)

    // 既存ファイルとの結合
    const allFiles = [...files, ...validFiles]

    // 最大ファイル数チェック
    if (allFiles.length > maxFiles) {
      validationErrors.push(`ファイルは最大${maxFiles}個までです`)
      const limitedFiles = allFiles.slice(0, maxFiles)
      onChange(limitedFiles)
    } else {
      onChange(allFiles)
    }

    setErrors(validationErrors)

    // エラーを3秒後にクリア
    if (validationErrors.length > 0) {
      setTimeout(() => setErrors([]), 3000)
    }
  }

  // ファイル削除
  const removeFile = (index: number) => {
    const newFiles = files.filter((_, i) => i !== index)
    onChange(newFiles)
  }

  // ドラッグイベントハンドラ
  const handleDragOver = (e: DragEvent) => {
    e.preventDefault()
    if (!disabled) {
      setDragOver(true)
    }
  }

  const handleDragLeave = (e: DragEvent) => {
    e.preventDefault()
    setDragOver(false)
  }

  const handleDrop = (e: DragEvent) => {
    e.preventDefault()
    setDragOver(false)

    if (disabled) return

    const droppedFiles = Array.from(e.dataTransfer.files)
    addFiles(droppedFiles)
  }

  // ファイル選択
  const handleFileSelect = (e: ChangeEvent<HTMLInputElement>) => {
    if (disabled) return

    const selectedFiles = e.target.files
    if (selectedFiles) {
      addFiles(Array.from(selectedFiles))
    }

    // input要素をリセット（同じファイルを再選択できるように）
    if (fileInputRef.current) {
      fileInputRef.current.value = ''
    }
  }

  // ファイル選択ダイアログを開く
  const openFileDialog = () => {
    if (!disabled && fileInputRef.current) {
      fileInputRef.current.click()
    }
  }

  return (
    <div className="file-upload">
      <div className="file-upload-header">
        <h3>ファイル</h3>
        <span className="file-count">
          {files.length}/{maxFiles}
        </span>
      </div>

      {/* ドロップゾーン */}
      <div
        className={`file-drop-zone ${dragOver ? 'drag-over' : ''} ${disabled ? 'disabled' : ''}`}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
        onDrop={handleDrop}
        onClick={openFileDialog}
      >
        <div className="drop-zone-content">
          <div className="drop-zone-icon">📁</div>
          <p className="drop-zone-text">
            ファイルをドラッグ&ドロップ<br />
            または<span className="click-text">クリックして選択</span>
          </p>
          <p className="drop-zone-info">
            最大{maxFiles}ファイル、{formatFileSize(maxFileSize)}以下<br />
            対応形式：TXT、PDF{ENABLE_IMAGE_UPLOAD ? '、画像（JPG、PNG、GIF等）' : ''}
          </p>
        </div>
      </div>

      {/* 隠しファイル入力 */}
      <input
        ref={fileInputRef}
        type="file"
        accept={ENABLE_IMAGE_UPLOAD ? 'application/pdf,image/*,text/*' : 'application/pdf,text/*'}
        multiple
        onChange={handleFileSelect}
        style={{ display: 'none' }}
        disabled={disabled}
      />

      {/* エラー表示 */}
      {errors.length > 0 && (
        <div className="file-upload-errors">
          {errors.map((error, index) => (
            <div key={index} className="error-message">
              ⚠️ {error}
            </div>
          ))}
        </div>
      )}

      {/* ファイル一覧 */}
      {files.length > 0 && (
        <div className="file-list">
          <h4>選択されたファイル</h4>
          {files.map((file, index) => {
            const uploadStatus = getFileUploadStatus(file)
            const hasStatus = uploadStatus && showUploadProgress
            const isUploading = hasStatus && uploadStatus.status === 'uploading'

            return (
              <div key={index} className={`file-item ${hasStatus ? `status-${uploadStatus.status}` : ''}`}>
                <div className="file-info">
                  <div className="file-icon">
                    {hasStatus ? getStatusIcon(uploadStatus.status) : '📁'}
                  </div>
                  <div className="file-details">
                    <div className="file-name" title={file.name}>
                      {file.name}
                    </div>
                    <div className="file-size">
                      {formatFileSize(file.size)}
                    </div>
                    {/* アップロード状態表示 */}
                    {hasStatus && (
                      <div className="file-upload-status">
                        <div className="upload-status-text">
                          {getStatusMessage(uploadStatus)}
                        </div>
                        {/* プログレスバー */}
                        {isUploading && uploadStatus.progress !== undefined && (
                          <div className="upload-progress-bar">
                            <div
                              className="upload-progress-fill"
                              style={{ width: `${Math.min(uploadStatus.progress, 100)}%` }}
                            />
                          </div>
                        )}
                      </div>
                    )}
                  </div>
                </div>
                <button
                  type="button"
                  className="file-remove-button"
                  onClick={(e) => {
                    e.stopPropagation()
                    removeFile(index)
                  }}
                  disabled={disabled || (hasStatus && uploadStatus.status === 'uploading')}
                  title={hasStatus && uploadStatus.status === 'uploading' ? 'アップロード中は削除できません' : 'ファイルを削除'}
                >
                  ×
                </button>
              </div>
            )
          })}
        </div>
      )}
    </div>
  )
}