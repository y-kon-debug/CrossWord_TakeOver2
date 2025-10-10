import React, { useRef, useEffect } from 'react'
import type { Cell } from '../../types/crossword'
import './CrosswordCell.css'

interface CrosswordCellProps {
  cell: Cell
  x: number
  y: number
  isSelected: boolean
  isHighlighted: boolean
  onCellClick: (x: number, y: number) => void
  onInput: (x: number, y: number, letter: string) => void
  onDelete: (x: number, y: number) => void
  onKeyDown: (x: number, y: number, key: string) => void
}

// ひらがな→カタカナ変換
const hiraganaToKatakana = (str: string): string => {
  return str.replace(/[ぁ-ゖ]/g, (ch) =>
    String.fromCharCode(ch.charCodeAt(0) + 0x60)
  )
}

// カタカナ文字かどうかチェック
const isKatakana = (str: string): boolean => {
  return /^[ア-ヶー]+$/.test(str)
}

export const CrosswordCell: React.FC<CrosswordCellProps> = ({
  cell,
  x,
  y,
  isSelected,
  isHighlighted,
  onCellClick,
  onInput,
  onDelete,
  onKeyDown,
}) => {
  const inputRef = useRef<HTMLInputElement>(null)
  const [isComposing, setIsComposing] = React.useState(false)
  const [composingText, setComposingText] = React.useState('')

  // 選択されたセルにフォーカス
  useEffect(() => {
    if (isSelected && inputRef.current && !cell.isBlocked) {
      inputRef.current.focus()
    }
  }, [isSelected, cell.isBlocked])

  const handleClick = () => {
    if (!cell.isBlocked) {
      onCellClick(x, y)
    }
  }

  // IME入力開始
  const handleCompositionStart = () => {
    setIsComposing(true)
    setComposingText('')
  }

  // IME入力中
  const handleCompositionUpdate = (e: React.CompositionEvent<HTMLInputElement>) => {
    setComposingText(e.data)
  }

  // IME入力確定
  const handleCompositionEnd = (e: React.CompositionEvent<HTMLInputElement>) => {
    setIsComposing(false)
    const text = e.data

    if (text) {
      // ひらがなをカタカナに変換
      const katakana = hiraganaToKatakana(text)

      // 最初の1文字のみ取得
      const firstChar = katakana.charAt(0)

      if (isKatakana(firstChar)) {
        onInput(x, y, firstChar)
      }
    }

    setComposingText('')

    // 入力欄をクリア
    if (inputRef.current) {
      inputRef.current.value = ''
    }
  }

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    // IME入力中は処理しない
    if (isComposing) {
      return
    }

    const value = e.target.value

    if (value) {
      // ひらがなをカタカナに変換
      const katakana = hiraganaToKatakana(value)

      // 最初の1文字のみ取得
      const firstChar = katakana.charAt(0)

      if (isKatakana(firstChar)) {
        onInput(x, y, firstChar)
      }

      // 入力欄をクリア
      e.target.value = ''
    }
  }

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    // IME入力中は処理しない
    if (isComposing) {
      return
    }

    // Backspace/Deleteキーで削除
    if (e.key === 'Backspace' || e.key === 'Delete') {
      e.preventDefault()
      onDelete(x, y)
      return
    }

    // 矢印キーやその他の制御キーを親に伝える
    if (
      e.key === 'ArrowUp' ||
      e.key === 'ArrowDown' ||
      e.key === 'ArrowLeft' ||
      e.key === 'ArrowRight' ||
      e.key === 'Tab' ||
      e.key === 'Enter'
    ) {
      e.preventDefault()
      onKeyDown(x, y, e.key)
    }
  }

  // 黒マスの場合
  if (cell.isBlocked) {
    return <div className="crossword-cell blocked" />
  }

  const cellClasses = [
    'crossword-cell',
    isSelected && 'selected',
    isHighlighted && 'highlighted',
    cell.userInput && 'filled',
  ]
    .filter(Boolean)
    .join(' ')

  return (
    <div className={cellClasses} onClick={handleClick}>
      {cell.number && <span className="cell-number">{cell.number}</span>}

      <input
        ref={inputRef}
        type="text"
        className="cell-input"
        value=""
        maxLength={1}
        onChange={handleChange}
        onCompositionStart={handleCompositionStart}
        onCompositionUpdate={handleCompositionUpdate}
        onCompositionEnd={handleCompositionEnd}
        onKeyDown={handleKeyDown}
        readOnly={cell.isBlocked}
        aria-label={`セル ${x}, ${y}`}
      />

      <span className="cell-letter">
        {isComposing ? composingText : cell.userInput || ''}
      </span>
    </div>
  )
}
