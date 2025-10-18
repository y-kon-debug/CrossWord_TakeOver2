import React from 'react';
import { Clue } from '../../types/crossword';
import './ClueItem.css';

interface ClueItemProps {
  clue: Clue;
  isSelected: boolean;
  onClick: (clue: Clue) => void;
  onAdditionalHintClick?: (clue: Clue) => void;
}

export const ClueItem: React.FC<ClueItemProps> = ({
  clue,
  isSelected,
  onClick,
  onAdditionalHintClick,
}) => {
  const handleClueClick = () => {
    onClick(clue);
  };

  const handleAdditionalHintClick = (e: React.MouseEvent) => {
    e.stopPropagation(); // 親のクリックイベントを防ぐ
    if (onAdditionalHintClick && clue.additionalHint) {
      onAdditionalHintClick(clue);
    }
  };

  return (
    <div
      className={`clue-item ${isSelected ? 'selected' : ''}`}
      onClick={handleClueClick}
    >
      <div className="clue-content">
        <span className="clue-number">{clue.number}</span>
        <span className="clue-text">{clue.text}</span>

        {clue.additionalHint && (
          <button
            className="additional-hint-button"
            onClick={handleAdditionalHintClick}
            aria-label={`${clue.number}番の追加ヒントを見る`}
            title="追加ヒントを見る"
          >
            💡
          </button>
        )}
      </div>
    </div>
  );
};

export default ClueItem;