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
// 範囲は小書き「ァ」(U+30A1)から始める。「ア」(U+30A2)から始めると
// 「ァ」だけが範囲外になり、小さい「ぁ」が入力できず消えてしまう。
const isKatakana = (str: string): boolean => {
  return /^[ァ-ヶー]+$/.test(str)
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
  // IME確定(compositionend)直後に発火する非合成 input イベントで
  // 同じ文字を二重入力しないためのフラグ。
  const justCommittedRef = useRef(false)

  // パズルの言語情報を取得
  const { puzzle } = useCrosswordStore()
  const language = puzzle?.language || 'ja'

  // 選択されたセルにフォーカス。
  // showAnswer も依存に含める: 「答えを表示/隠す」ボタンを押すとフォーカスが
  // ボタンに移るため、表示が切り替わったら選択中マスへフォーカスを戻す
  // （これをしないと表示を戻した直後に文字が打てなくなる）。
  useEffect(() => {
    if (isSelected && inputRef.current && !cell.isBlocked) {
      inputRef.current.focus()
    }
  }, [isSelected, cell.isBlocked, showAnswer])

  const handleClick = () => {
    if (!cell.isBlocked) {
      onCellClick(x, y)
      // 同じマス（選択済み）をクリックしたときも確実に入力欄へフォーカスを戻す
      inputRef.current?.focus()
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

  // IME入力確定: ここを確定の正とする（e.data が信頼できる）。
  const handleCompositionEnd = (e: React.CompositionEvent<HTMLInputElement>) => {
    if (language === 'en') return

    setIsComposing(false)
    setComposingText('')

    const firstChar = hiraganaToKatakana(e.data ?? '').charAt(0)
    if (firstChar && isKatakana(firstChar)) {
      onInput(x, y, firstChar)
      // この直後に発火する「非合成の input イベント」を無視するための目印
      justCommittedRef.current = true
    }
  }

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const newValue = e.target.value

    // 英語: キー入力は onKeyDown で確定するが、直接 change で来た場合もここで拾う
    if (language === 'en') {
      const lastChar = newValue.slice(-1).toUpperCase()
      if (isEnglishLetter(lastChar)) onInput(x, y, lastChar)
      setComposingText('')
      return
    }

    // IME合成中かどうかはネイティブイベントで判定する（React state は
    // 再描画タイミングで古くなることがあり、文字を取りこぼす原因になる）。
    if ((e.nativeEvent as InputEvent).isComposing) {
      // 合成中は確定せず、表示用に保持するだけ
      setComposingText(newValue)
      return
    }

    // compositionend 直後に発火する確定済みの input は二重入力になるので無視
    if (justCommittedRef.current) {
      justCommittedRef.current = false
      setComposingText('')
      return
    }

    // 非合成の確定入力（IMEを使わない直接入力・1文字かな確定など）
    const firstChar = hiraganaToKatakana(newValue).charAt(0)
    if (firstChar && isKatakana(firstChar)) {
      onInput(x, y, firstChar)
    }
    setComposingText('')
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
