import React, { useCallback } from 'react'
import { CrosswordCell } from '../CrosswordCell/CrosswordCell'
import { useCrosswordStore } from '../../store/crosswordStore'
import type { Direction } from '../../types/crossword'
import './CrosswordGrid.css'

export const CrosswordGrid: React.FC = () => {
  const {
    puzzle,
    currentCell,
    currentDirection,
    incorrectCells,
    showAnswers,
    setCurrentCell,
    setCurrentDirection,
    updateCell,
    clearCell,
  } = useCrosswordStore()

  // セルがハイライトされるべきか判定
  const isCellHighlighted = useCallback(
    (x: number, y: number): boolean => {
      if (!currentCell || !puzzle) return false

      if (currentDirection === 'across') {
        return currentCell.y === y && !puzzle.grid[y][x].isBlocked
      } else {
        return currentCell.x === x && !puzzle.grid[y][x].isBlocked
      }
    },
    [currentCell, currentDirection, puzzle]
  )

  // セルが間違っているか判定
  const isCellIncorrect = useCallback(
    (x: number, y: number): boolean => {
      return incorrectCells.some(cell => cell.x === x && cell.y === y)
    },
    [incorrectCells]
  )

  // セルクリック処理
  const handleCellClick = useCallback(
    (x: number, y: number) => {
      // 同じセルをクリックした場合、方向を切り替え
      if (currentCell && currentCell.x === x && currentCell.y === y) {
        setCurrentDirection(currentDirection === 'across' ? 'down' : 'across')
      } else {
        setCurrentCell(x, y)
      }
    },
    [currentCell, currentDirection, setCurrentCell, setCurrentDirection]
  )

  // 次のセルに移動
  const moveToNextCell = useCallback(
    (x: number, y: number, direction: Direction) => {
      if (!puzzle) return

      const { width, height } = puzzle.size

      if (direction === 'across') {
        // 右に移動
        for (let newX = x + 1; newX < width; newX++) {
          if (!puzzle.grid[y][newX].isBlocked) {
            setCurrentCell(newX, y)
            return
          }
        }
      } else {
        // 下に移動
        for (let newY = y + 1; newY < height; newY++) {
          if (!puzzle.grid[newY][x].isBlocked) {
            setCurrentCell(x, newY)
            return
          }
        }
      }
    },
    [puzzle, setCurrentCell]
  )

  // 前のセルに移動
  const moveToPreviousCell = useCallback(
    (x: number, y: number, direction: Direction) => {
      if (!puzzle) return

      if (direction === 'across') {
        // 左に移動
        for (let newX = x - 1; newX >= 0; newX--) {
          if (!puzzle.grid[y][newX].isBlocked) {
            setCurrentCell(newX, y)
            return
          }
        }
      } else {
        // 上に移動
        for (let newY = y - 1; newY >= 0; newY--) {
          if (!puzzle.grid[newY][x].isBlocked) {
            setCurrentCell(x, newY)
            return
          }
        }
      }
    },
    [puzzle, setCurrentCell]
  )

  // 文字入力処理
  const handleInput = useCallback(
    (x: number, y: number, letter: string) => {
      updateCell(x, y, letter)
      // 入力後、自動的に次のセルに移動
      moveToNextCell(x, y, currentDirection)
    },
    [updateCell, moveToNextCell, currentDirection]
  )

  // 削除処理
  const handleDelete = useCallback(
    (x: number, y: number) => {
      if (!puzzle) return

      // 現在のセルに文字がある場合は削除
      if (puzzle.grid[y][x].userInput) {
        clearCell(x, y)
        moveToPreviousCell(x, y, currentDirection)
      } else {
        // ない場合は前のセルに移動して削除
        moveToPreviousCell(x, y, currentDirection)
        if (currentCell) {
          clearCell(currentCell.x, currentCell.y)
        }
      }
    },
    [puzzle, clearCell, moveToPreviousCell, currentDirection, currentCell]
  )

  // キーボードナビゲーション
  const handleKeyDown = useCallback(
    (x: number, y: number, key: string) => {
      if (!puzzle) return

      const { width, height } = puzzle.size

      switch (key) {
        case 'ArrowUp':
          if (y > 0) {
            for (let newY = y - 1; newY >= 0; newY--) {
              if (!puzzle.grid[newY][x].isBlocked) {
                setCurrentCell(x, newY)
                setCurrentDirection('down')
                break
              }
            }
          }
          break

        case 'ArrowDown':
          if (y < height - 1) {
            for (let newY = y + 1; newY < height; newY++) {
              if (!puzzle.grid[newY][x].isBlocked) {
                setCurrentCell(x, newY)
                setCurrentDirection('down')
                break
              }
            }
          }
          break

        case 'ArrowLeft':
          if (x > 0) {
            for (let newX = x - 1; newX >= 0; newX--) {
              if (!puzzle.grid[y][newX].isBlocked) {
                setCurrentCell(newX, y)
                setCurrentDirection('across')
                break
              }
            }
          }
          break

        case 'ArrowRight':
          if (x < width - 1) {
            for (let newX = x + 1; newX < width; newX++) {
              if (!puzzle.grid[y][newX].isBlocked) {
                setCurrentCell(newX, y)
                setCurrentDirection('across')
                break
              }
            }
          }
          break

        case 'Tab':
          moveToNextCell(x, y, currentDirection)
          break

        case 'Enter':
          setCurrentDirection(currentDirection === 'across' ? 'down' : 'across')
          break
      }
    },
    [puzzle, setCurrentCell, setCurrentDirection, currentDirection, moveToNextCell]
  )

  if (!puzzle) {
    return <div className="crossword-grid-placeholder">パズルが読み込まれていません</div>
  }

  return (
    <div className="crossword-grid-container">
      <div
        className="crossword-grid"
        style={{
          gridTemplateColumns: `repeat(${puzzle.size.width}, 1fr)`,
          gridTemplateRows: `repeat(${puzzle.size.height}, 1fr)`,
        }}
      >
        {puzzle.grid.map((row, y) =>
          row.map((cell, x) => (
            <CrosswordCell
              key={`${x}-${y}`}
              cell={cell}
              x={x}
              y={y}
              isSelected={currentCell?.x === x && currentCell?.y === y}
              isHighlighted={isCellHighlighted(x, y)}
              isIncorrect={isCellIncorrect(x, y)}
              showAnswer={showAnswers}
              onCellClick={handleCellClick}
              onInput={handleInput}
              onDelete={handleDelete}
              onKeyDown={handleKeyDown}
            />
          ))
        )}
      </div>
    </div>
  )
}
