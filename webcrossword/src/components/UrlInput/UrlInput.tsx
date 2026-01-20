import React, { useState, useRef, KeyboardEvent, ClipboardEvent } from 'react'
import './UrlInput.css'

interface UrlInputProps {
  urls: string[]
  onChange: (urls: string[]) => void
  maxUrls?: number
  disabled?: boolean
}

export const UrlInput: React.FC<UrlInputProps> = ({
  urls,
  onChange,
  maxUrls = 20,
  disabled = false
}) => {
  const [errors, setErrors] = useState<string[]>([])
  // const [bulkPasteMode, setBulkPasteMode] = useState(false)
  const bulkTextAreaRef = useRef<HTMLTextAreaElement>(null)

  // URL形式の検証
  const isValidUrl = (url: string): boolean => {
    if (!url.trim()) return false
    try {
      const urlObj = new URL(url.trim())
      return ['http:', 'https:'].includes(urlObj.protocol)
    } catch {
      return false
    }
  }

  // 重複URLのチェック
  const findDuplicates = (urlList: string[]): string[] => {
    const seen = new Set<string>()
    const duplicates: string[] = []

    urlList.forEach(url => {
      const normalizedUrl = url.trim().toLowerCase()
      if (seen.has(normalizedUrl)) {
        if (!duplicates.includes(normalizedUrl)) {
          duplicates.push(normalizedUrl)
        }
      } else {
        seen.add(normalizedUrl)
      }
    })

    return duplicates
  }

  // URLの更新
  const updateUrl = (index: number, value: string) => {
    const newUrls = [...urls]
    newUrls[index] = value
    onChange(newUrls)

    // バリデーション
    validateUrls(newUrls)
  }

  // URLの追加
  const addUrl = () => {
    if (urls.length < maxUrls) {
      onChange([...urls, ''])
    }
  }

  // URLの削除
  const removeUrl = (index: number) => {
    const newUrls = urls.filter((_, i) => i !== index)
    onChange(newUrls)
    validateUrls(newUrls)
  }

  // URLのバリデーション
  const validateUrls = (urlList: string[]) => {
    const newErrors: string[] = []

    // 空ではないURLのみを検証
    const nonEmptyUrls = urlList.filter(url => url.trim())

    if (nonEmptyUrls.length > maxUrls) {
      newErrors.push(`URLは最大${maxUrls}個までです`)
    }

    // 無効なURL形式をチェック
    nonEmptyUrls.forEach((url) => {
      if (!isValidUrl(url)) {
        const originalIndex = urlList.findIndex(u => u === url)
        newErrors.push(`URL ${originalIndex + 1} の形式が無効です`)
      }
    })

    // 重複URLをチェック
    const duplicates = findDuplicates(nonEmptyUrls)
    if (duplicates.length > 0) {
      newErrors.push(`重複するURLがあります: ${duplicates.slice(0, 3).join(', ')}${duplicates.length > 3 ? '...' : ''}`)
    }

    setErrors(newErrors)

    // エラーを5秒後にクリア
    if (newErrors.length > 0) {
      setTimeout(() => setErrors([]), 5000)
    }
  }

  // 一括貼り付けのテキスト解析
  // const parseBulkText = (text: string): string[] => {
  //   const lines = text.split(/[\n,;]+/)
  //   return lines
  //     .map(line => line.trim())
  //     .filter(line => line.length > 0)
  //     .slice(0, maxUrls) // 最大数に制限
  // }

  // 一括貼り付けの適用
  // const applyBulkPaste = () => {
  //   const textarea = bulkTextAreaRef.current
  //   if (!textarea) return
  //
  //   const newUrls = parseBulkText(textarea.value)
  //   onChange(newUrls)
  //   setBulkPasteMode(false)
  //   validateUrls(newUrls)
  // }

  // キーボードショートカット
  const handleKeyDown = (e: KeyboardEvent<HTMLInputElement>, index: number) => {
    if (e.key === 'Enter' && index === urls.length - 1) {
      e.preventDefault()
      addUrl()
    } else if (e.key === 'Backspace' && !e.currentTarget.value && urls.length > 1) {
      e.preventDefault()
      removeUrl(index)
    }
  }

  // 貼り付け検出
  const handlePaste = (e: ClipboardEvent<HTMLInputElement>, index: number) => {
    const pasteText = e.clipboardData.getData('text')

    // 複数行やカンマ区切りの場合は一括貼り付けモードを提案
    if (pasteText.includes('\n') || pasteText.includes(',') || pasteText.includes(';')) {
      e.preventDefault()

      const shouldUseBulkMode = window.confirm(
        '複数のURLが含まれているようです。一括貼り付けモードを使用しますか？'
      )

      if (shouldUseBulkMode) {
        // setBulkPasteMode(true)
        setTimeout(() => {
          if (bulkTextAreaRef.current) {
            bulkTextAreaRef.current.value = pasteText
            bulkTextAreaRef.current.focus()
          }
        }, 100)
      } else {
        // 最初の行だけを現在のフィールドに貼り付け
        const firstLine = pasteText.split(/[\n,;]/)[0].trim()
        updateUrl(index, firstLine)
      }
    }
  }

  return (
    <div className="url-input">
      <div className="url-input-header">
        <h3>ウェブサイトURL</h3>
        <div className="url-input-actions">
          <span className="url-count">
            {urls.filter(url => url.trim()).length}/{maxUrls}
          </span>
          {/* <button
            type="button"
            className="bulk-paste-button"
            onClick={() => setBulkPasteMode(true)}
            disabled={disabled}
            title="複数URLを一括入力"
          >
            📋 一括入力
          </button> */}
        </div>
      </div>

      {/* エラー表示 */}
      {errors.length > 0 && (
        <div className="url-input-errors">
          {errors.map((error, index) => (
            <div key={index} className="error-message">
              ⚠️ {error}
            </div>
          ))}
        </div>
      )}

      {/* 一括貼り付けモード */}
      {/* bulkPasteMode && (
        <div className="bulk-paste-modal">
          <div className="bulk-paste-content">
            <h4>一括URL入力</h4>
            <p>URLを改行、カンマ、セミコロンで区切って入力してください</p>
            <textarea
              ref={bulkTextAreaRef}
              className="bulk-paste-textarea"
              placeholder={`例:\nhttps://example1.com\nhttps://example2.com\nhttps://example3.com\n\nまたは:\nhttps://example1.com, https://example2.com, https://example3.com`}
              rows={8}
              disabled={disabled}
            />
            <div className="bulk-paste-buttons">
              <button
                type="button"
                className="bulk-paste-apply"
                onClick={applyBulkPaste}
                disabled={disabled}
              >
                適用
              </button>
              <button
                type="button"
                className="bulk-paste-cancel"
                onClick={() => {}} // setBulkPasteMode(false)
              >
                キャンセル
              </button>
            </div>
          </div>
        </div>
      ) /*}

      {/* URL入力フィールド */}
      <div className="url-fields">
        {urls.map((url, index) => (
          <div key={index} className="url-field-row">
            <div className="url-field-number">
              {index + 1}
            </div>
            <input
              type="url"
              value={url}
              onChange={(e) => updateUrl(index, e.target.value)}
              onKeyDown={(e) => handleKeyDown(e, index)}
              onPaste={(e) => handlePaste(e, index)}
              placeholder="https://example.com"
              className={`url-input-field ${!isValidUrl(url) && url.trim() ? 'invalid' : ''}`}
              disabled={disabled}
            />
            <button
              type="button"
              className="url-remove-button"
              onClick={() => removeUrl(index)}
              disabled={disabled || urls.length <= 1}
              title="このURLを削除"
            >
              ×
            </button>
          </div>
        ))}
      </div>

      {/* URL追加ボタン */}
      <div className="url-add-section">
        <button
          type="button"
          className="url-add-button"
          onClick={addUrl}
          disabled={disabled || urls.length >= maxUrls}
        >
          + URLを追加
        </button>
        {urls.length >= maxUrls && (
          <span className="url-limit-message">
            最大{maxUrls}個までのURLを入力できます
          </span>
        )}
      </div>
    </div>
  )
}