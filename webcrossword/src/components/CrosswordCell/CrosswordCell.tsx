import React, { useRef, useEffect } from 'react'
import type { Cell } from '../../types/crossword'
import { useCrosswordStore } from '../../store/crosswordStore'
import './CrosswordCell.css'

interface CrosswordCellProps {
  cell: Cell
  x: number
  y: number
  isSelected: boolean
  isHighlighted: boolean
  isIncorrect: boolean
  showAnswer: boolean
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

const isJapaneseKana = (str: string): boolean => {
  return /^([ア-ヶー]|[ぁ-ゖ])+$/.test(str)
}

// 英語アルファベットかどうかチェック
const isEnglishLetter = (str: string): boolean => {
  return /^[A-Za-z]$/.test(str)
}

export const CrosswordCell: React.FC<CrosswordCellProps> = ({
  cell,
  x,
  y,
  isSelected,
  isHighlighted,
  isIncorrect,
  showAnswer,
  onCellClick,
  onInput,
  onDelete,
  onKeyDown,
}) => {
  const inputRef = useRef<HTMLInputElement>(null)
  const [isComposing, setIsComposing] = React.useState(false)
  const [composingText, setComposingText] = React.useState('')

  // パズルの言語情報を取得
  const { puzzle } = useCrosswordStore()
  const language = puzzle?.language || 'ja'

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
    // 英語の場合はIME処理を無効化
    if (language === 'en') {
      return
    }
    setIsComposing(true)
  }

  // IME入力確定
  const handleCompositionEnd = (e: React.CompositionEvent<HTMLInputElement>) => {
    // 英語の場合はIME処理を無効化
    if (language === 'en') {
      return
    }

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

      // 入力欄をクリア
      setComposingText(``)
    }
  }

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    console.log(`handleChange: ${e.target.value}`)
    const newValue = e.target.value;

    // 英語の場合のシンプルな処理
    if (language === 'en') {
      // 最後の文字を取得（新しく入力された文字）
      const lastChar = newValue.slice(-1).toUpperCase()
      if (isEnglishLetter(lastChar)) {
        onInput(x, y, lastChar)
        setComposingText('')
      } else {
        setComposingText('')
      }
      return
    }

    // 日本語の場合のIME処理
    if (isComposing) {
      // 入力中の文章の1文字目が日本語のかな/カナであれば
      // 即座にマスを埋めて次のマスに移動する
      const firstChar = newValue.charAt(0)
      if (isJapaneseKana(firstChar)) {
        console.log("First char is japanese kana!")
        const katakanaChar = hiraganaToKatakana(firstChar)
        if (isKatakana(katakanaChar)) {
          onInput(x, y, katakanaChar)
          setIsComposing(false)
          setComposingText(``)
        }
      }
      else {
        setComposingText(newValue)
      }
    }
  }

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    // 日本語の場合：IME入力中は処理しない
    if (language === 'ja' && isComposing) {
      return
    }

    // Backspace/Deleteキーで削除
    if (e.key === 'Backspace' || e.key === 'Delete') {
      e.preventDefault()
      onDelete(x, y)
      return
    }

    // 英語の場合：直接キー入力を処理
    if (language === 'en') {
      if (isEnglishLetter(e.key)) {
        e.preventDefault()
        onInput(x, y, e.key.toUpperCase())
        return
      }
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
    isIncorrect && 'incorrect',
    cell.userInput && 'filled',
    showAnswer && 'answer-revealed',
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
        value={language === 'ja' ? composingText : ''}
        maxLength={1}
        onKeyDown={handleKeyDown}
        onChange={handleChange}
        onCompositionStart={language === 'ja' ? handleCompositionStart : undefined}
        onCompositionEnd={language === 'ja' ? handleCompositionEnd : undefined}
        readOnly={cell.isBlocked}
        aria-label={`セル ${x}, ${y}`}
      />

      <span className="cell-letter">
        {showAnswer
          ? cell.letter || ''
          : (language === 'ja' && isComposing) ? composingText : cell.userInput || ''}
      </span>
    </div>
  )
}
