import React, { useCallback, useEffect, useRef } from 'react'
import { useCrosswordStore } from '../../store/crosswordStore'
import type { Clue } from '../../types/crossword'
import { ClueItem } from '../ClueItem'
import { AdditionalHintDialog } from '../AdditionalHintDialog'
import { useAdditionalHint } from '../../hooks/useAdditionalHint'
import './CluePanel.css'

export const CluePanel: React.FC = () => {
  const { puzzle, currentCell, currentDirection, selectedClue, setSelectedClue, setCurrentCell } =
    useCrosswordStore()

  const selectedClueRef = useRef<HTMLDivElement>(null)
  const { selectedClue: hintClue, isDialogOpen, openHintDialog, closeHintDialog } = useAdditionalHint()

  // 現在選択中のセルに該当するヒントを自動選択
  useEffect(() => {
    if (!puzzle || !currentCell) return

    const clues = currentDirection === 'across' ? puzzle.clues.across : puzzle.clues.down

    // 現在のセルが含まれるヒントを探す
    const matchingClue = clues.find((clue) => {
      const { x, y } = clue.startPosition
      const { length, direction } = clue

      if (direction === 'across') {
        return currentCell.y === y && currentCell.x >= x && currentCell.x < x + length
      } else {
        return currentCell.x === x && currentCell.y >= y && currentCell.y < y + length
      }
    })

    if (matchingClue && matchingClue !== selectedClue) {
      setSelectedClue(matchingClue)
    }
  }, [puzzle, currentCell, currentDirection, selectedClue, setSelectedClue])

  // 選択されたヒントを「ヒントパネル内だけ」でスクロールして見せる。
  // scrollIntoView はページ全体（window）までスクロールしてしまい、
  // セルを選ぶたびに画面がヒント欄へ飛んでストレスになるため、
  // 直近のスクロール可能な親要素の scrollTop だけを調整する。
  useEffect(() => {
    const el = selectedClueRef.current
    if (!el) return

    const getScrollParent = (node: HTMLElement | null): HTMLElement | null => {
      let p = node?.parentElement ?? null
      while (p) {
        const oy = getComputedStyle(p).overflowY
        if ((oy === 'auto' || oy === 'scroll') && p.scrollHeight > p.clientHeight) return p
        p = p.parentElement
      }
      return null
    }

    const container = getScrollParent(el)
    if (!container) return // スクロール可能な親が無ければ何もしない（ページは動かさない）

    const cRect = container.getBoundingClientRect()
    const eRect = el.getBoundingClientRect()
    if (eRect.top < cRect.top) {
      container.scrollTop -= cRect.top - eRect.top
    } else if (eRect.bottom > cRect.bottom) {
      container.scrollTop += eRect.bottom - cRect.bottom
    }
  }, [selectedClue])

  const handleClueClick = useCallback(
    (clue: Clue) => {
      setSelectedClue(clue)
      setCurrentCell(clue.startPosition.x, clue.startPosition.y)
    },
    [setSelectedClue, setCurrentCell]
  )

  if (!puzzle) {
    return (
      <div className="clue-panel">
        <div className="clue-panel-placeholder">ヒントが表示されます</div>
      </div>
    )
  }

  const renderClueList = (clues: Clue[], direction: 'across' | 'down') => {
    const title = direction === 'across' ? 'ヨコのカギ' : 'タテのカギ'

    return (
      <div className="clue-section">
        <h3 className="clue-section-title">{title}</h3>
        <div className="clue-list">
          {clues.map((clue) => {
            const isSelected = selectedClue?.number === clue.number && selectedClue?.direction === direction

            return (
              <div
                key={`${direction}-${clue.number}`}
                ref={isSelected ? selectedClueRef : null}
              >
                <ClueItem
                  clue={clue}
                  isSelected={isSelected}
                  onClick={handleClueClick}
                  onAdditionalHintClick={openHintDialog}
                />
              </div>
            )
          })}
        </div>
      </div>
    )
  }

  return (
    <div className="clue-panel">
      <div className="clue-panel-header">
        <h2>ヒント</h2>
        <div className="current-direction">
          <span className={currentDirection === 'across' ? 'active' : ''}>ヨコ</span>
          <span className="separator">/</span>
          <span className={currentDirection === 'down' ? 'active' : ''}>タテ</span>
        </div>
      </div>

      {renderClueList(puzzle.clues.across, 'across')}
      {renderClueList(puzzle.clues.down, 'down')}

      <AdditionalHintDialog
        clue={hintClue}
        isOpen={isDialogOpen}
        onClose={closeHintDialog}
      />
    </div>
  )
}
