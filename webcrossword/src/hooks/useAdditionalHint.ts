import { useState, useCallback } from 'react';
import { Clue } from '../types/crossword';
import { useCrosswordStore } from '../store/crosswordStore';

interface UseAdditionalHintReturn {
  selectedClue: Clue | null;
  isDialogOpen: boolean;
  openHintDialog: (clue: Clue) => void;
  closeHintDialog: () => void;
}

/**
 * 追加ヒント機能の状態管理を行うカスタムフック
 * ダイアログの開閉状態と選択されたヒントの管理を行う
 */
export const useAdditionalHint = (): UseAdditionalHintReturn => {
  const [selectedClue, setSelectedClue] = useState<Clue | null>(null);
  const [isDialogOpen, setIsDialogOpen] = useState(false);
  const markAdditionalHintUsed = useCrosswordStore((s) => s.markAdditionalHintUsed);

  /**
   * 追加ヒントダイアログを開く
   * @param clue 追加ヒントを表示するClueオブジェクト
   */
  const openHintDialog = useCallback((clue: Clue) => {
    // 追加ヒントが存在する場合のみダイアログを開く
    if (clue.additionalHint) {
      setSelectedClue(clue);
      setIsDialogOpen(true);
      // 学習到達度の計測: このワードで追加ヒントを使ったことを記録
      markAdditionalHintUsed(clue.direction, clue.number);
    }
  }, [markAdditionalHintUsed]);

  /**
   * 追加ヒントダイアログを閉じる
   */
  const closeHintDialog = useCallback(() => {
    setIsDialogOpen(false);
    // ダイアログが完全に閉じた後にselectedClueをクリア
    // アニメーションのためにタイムアウトを設ける
    setTimeout(() => {
      setSelectedClue(null);
    }, 200);
  }, []);

  return {
    selectedClue,
    isDialogOpen,
    openHintDialog,
    closeHintDialog,
  };
};