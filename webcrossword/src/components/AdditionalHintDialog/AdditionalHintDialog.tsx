import React, { useEffect } from 'react';
import { Clue } from '../../types/crossword';
import { MediaViewer } from '../MediaViewer';
import './AdditionalHintDialog.css';

interface AdditionalHintDialogProps {
  clue: Clue | null;
  isOpen: boolean;
  onClose: () => void;
}

export const AdditionalHintDialog: React.FC<AdditionalHintDialogProps> = ({
  clue,
  isOpen,
  onClose,
}) => {
  // ESCキーでダイアログを閉じる
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose();
      }
    };

    if (isOpen) {
      document.addEventListener('keydown', handleKeyDown);
      document.body.style.overflow = 'hidden'; // スクロールを無効化
    }

    return () => {
      document.removeEventListener('keydown', handleKeyDown);
      document.body.style.overflow = 'unset'; // スクロールを復元
    };
  }, [isOpen, onClose]);

  const handleBackdropClick = (event: React.MouseEvent) => {
    if (event.target === event.currentTarget) {
      onClose();
    }
  };

  if (!isOpen || !clue || !clue.additionalHint) {
    return null;
  }

  const { additionalHint } = clue;

  return (
    <div
      className="additional-hint-dialog-backdrop"
      onClick={handleBackdropClick}
      role="dialog"
      aria-modal="true"
      aria-labelledby="dialog-title"
    >
      <div className="additional-hint-dialog">
        <div className="dialog-header">
          <h2 id="dialog-title" className="dialog-title">
            {additionalHint.title || `${clue.number}番の追加ヒント`}
          </h2>
          <button
            className="close-button"
            onClick={onClose}
            aria-label="ダイアログを閉じる"
          >
            ✕
          </button>
        </div>

        <div className="dialog-content">
          <div className="original-clue">
            <span className="original-clue-label">元のヒント:</span>
            <span className="original-clue-text">{clue.text}</span>
          </div>

          <div className="additional-hint-content">
            <MediaViewer additionalHint={additionalHint} />
          </div>
        </div>

        <div className="dialog-footer">
          <button className="close-footer-button" onClick={onClose}>
            閉じる
          </button>
        </div>
      </div>
    </div>
  );
};

export default AdditionalHintDialog;