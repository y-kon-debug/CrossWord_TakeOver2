import React, { useCallback, useMemo } from 'react'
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

  // 指定マスが空きマス（盤面内かつ黒マスでない）か
  const isOpenCell = useCallback(
    (x: number, y: number): boolean => {
      if (!puzzle) return false
      if (x < 0 || y < 0 || x >= puzzle.size.width || y >= puzzle.size.height) return false
      return !puzzle.grid[y][x].isBlocked
    },
    [puzzle]
  )

  // 現在のマスを含む「ひと続きの語」の範囲（黒マスで区切られた区間）
  const currentWordSpan = useMemo(() => {
    if (!currentCell || !isOpenCell(currentCell.x, currentCell.y)) return null
    const dx = currentDirection === 'across' ? 1 : 0
    const dy = currentDirection === 'down' ? 1 : 0
    let sx = currentCell.x
    let sy = currentCell.y
    while (isOpenCell(sx - dx, sy - dy)) {
      sx -= dx
      sy -= dy
    }
    let ex = currentCell.x
    let ey = currentCell.y
    while (isOpenCell(ex + dx, ey + dy)) {
      ex += dx
      ey += dy
    }
    return { sx, sy, ex, ey }
  }, [currentCell, currentDirection, isOpenCell])

  // セルがハイライトされるべきか判定（黒マスの先は同じ語ではないので含めない）
  const isCellHighlighted = useCallback(
    (x: number, y: number): boolean => {
      if (!currentWordSpan) return false
      const { sx, sy, ex, ey } = currentWordSpan
      return x >= sx && x <= ex && y >= sy && y <= ey
    },
    [currentWordSpan]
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

  // 入力方向の隣のマス（語の中だけ）。黒マスや盤外ならその語の端なので null。
  // 以前は黒マスを飛び越えて次の空きマスを探していたため、
  // 語の終わりでカーソルが別の語へ移ってしまっていた。
  const neighborInWord = useCallback(
    (x: number, y: number, direction: Direction, step: 1 | -1) => {
      const nx = direction === 'across' ? x + step : x
      const ny = direction === 'down' ? y + step : y
      return isOpenCell(nx, ny) ? { x: nx, y: ny } : null
    },
    [isOpenCell]
  )

  // 次のセルに移動（語の末尾ではその場に留まる）
  const moveToNextCell = useCallback(
    (x: number, y: number, direction: Direction) => {
      const next = neighborInWord(x, y, direction, 1)
      if (next) setCurrentCell(next.x, next.y)
    },
    [neighborInWord, setCurrentCell]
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

  // 削除処理（移動は語の中だけ）
  // - 今のマスに文字があれば、それを消して1つ前のマスへ戻る
  // - 空なら、1つ前のマスへ戻ってその文字を消す
  //   （以前は戻ったあと「元のマス」を消していたため、前の文字が消えなかった）
  const handleDelete = useCallback(
    (x: number, y: number) => {
      if (!puzzle) return

      const prev = neighborInWord(x, y, currentDirection, -1)

      if (puzzle.grid[y][x].userInput) {
        clearCell(x, y)
        if (prev) setCurrentCell(prev.x, prev.y)
        return
      }

      if (prev) {
        setCurrentCell(prev.x, prev.y)
        clearCell(prev.x, prev.y)
      }
    },
    [puzzle, clearCell, neighborInWord, currentDirection, setCurrentCell]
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
