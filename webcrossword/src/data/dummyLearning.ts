/**
 * ダミー学習データ生成器
 *
 * 実際の講義資料が揃う前に、ダッシュボードの可視化を検証するためのサンプルを作る。
 * 「復習を重ねて未知→境界→既知へ成長していく」様子が時系列で見えるように、
 * 後の Attempt ほど成績が良くなるよう作為的に生成する。
 *
 * 本物の資料が来たら、この生成器の代わりに生成パイプラインの出力を投入する。
 */

import type { Attempt, Concept, Lecture } from '../types/learning';
import { LOCAL_USER_ID } from '../types/learning';

const DAY = 24 * 60 * 60 * 1000;

// 各回のダミータイトルと、その回に出てくるダミー概念（カタカナ語）。
const LECTURE_SEED: { title: string; terms: string[] }[] = [
  { title: '第1回 情報とデータ', terms: ['データ', 'ジョウホウ', 'ビット'] },
  { title: '第2回 コンピュータの構成', terms: ['シーピーユー', 'メモリ', 'レジスタ'] },
  { title: '第3回 二進数と論理', terms: ['ニシンスウ', 'ロンリ', 'ゲート'] },
  { title: '第4回 アルゴリズム基礎', terms: ['アルゴリズム', 'ループ', 'ハイレツ'] },
  { title: '第5回 データ構造', terms: ['スタック', 'キュー', 'リスト'] },
  { title: '第6回 探索と整列', terms: ['タンサク', 'ソート', 'サイキ'] },
  { title: '第7回 計算量', terms: ['ケイサンリョウ', 'オーダー', 'コウリツ'] },
  { title: '第8回 ネットワーク', terms: ['パケット', 'プロトコル', 'アイピー'] },
  { title: '第9回 データベース', terms: ['テーブル', 'スキーマ', 'クエリ'] },
  { title: '第10回 オペレーティングシステム', terms: ['プロセス', 'スレッド', 'カーネル'] },
  { title: '第11回 セキュリティ', terms: ['アンゴウ', 'ニンショウ', 'カギ'] },
  { title: '第12回 ソフトウェア工学', terms: ['モジュール', 'テスト', 'バグ'] },
  { title: '第13回 人工知能', terms: ['モデル', 'ガクシュウ', 'ニューロン'] },
  { title: '第14回 Web技術', terms: ['ブラウザ', 'サーバ', 'エイチティーエムエル'] },
  { title: '第15回 総合演習', terms: ['セッケイ', 'ジッソウ', 'ヒョウカ'] },
];

const pad2 = (n: number) => String(n).padStart(2, '0');

/** ダミーの15回＋概念を生成する。puzzleId は「まだ紐付けなし」を表すプレースホルダ。 */
export function makeDummyLecturesAndConcepts(): {
  lectures: Lecture[];
  concepts: Concept[];
} {
  const lectures: Lecture[] = [];
  const concepts: Concept[] = [];

  LECTURE_SEED.forEach((seed, i) => {
    const index = i + 1;
    const lectureId = `lec-${pad2(index)}`;
    lectures.push({
      id: lectureId,
      index,
      title: seed.title,
      puzzleId: `dummy-puzzle-${pad2(index)}`,
    });
    seed.terms.forEach((term, j) => {
      concepts.push({
        id: `${lectureId}-${j + 1}`,
        lectureId,
        term,
        clueText: `${seed.title} の重要語 ${j + 1}`,
      });
    });
  });

  return { lectures, concepts };
}

// 疑似乱数（seed固定で再現性を持たせる）。
function mulberry32(seed: number): () => number {
  let a = seed;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/**
 * 成長が見えるダミー Attempt ログを生成する。
 * @param concepts 対象概念
 * @param sessions 各概念を何回解き直すか（=学習セッション数）
 * @param seed 乱数シード
 */
export function makeDummyAttempts(
  concepts: Concept[],
  sessions = 4,
  seed = 42,
): Attempt[] {
  const rand = mulberry32(seed);
  const attempts: Attempt[] = [];
  const now = Date.now();
  // 最初のセッションを (sessions-1)*7 日前に置き、週1ペースで解き直していく設定。
  const startTime = now - (sessions - 1) * 7 * DAY;

  concepts.forEach((concept, ci) => {
    // 概念ごとの「地力」。低いほど苦手（未知に留まりやすい）。
    const baseAptitude = 0.3 + rand() * 0.6;

    for (let s = 0; s < sessions; s++) {
      // 復習が進むほど習熟が上がる（成長カーブ）。
      const progress = s / Math.max(1, sessions - 1); // 0..1
      const skill = Math.min(1, baseAptitude + progress * 0.5);

      const roll = rand();
      const correct = roll < 0.4 + skill * 0.55;
      const revealedAnswer = !correct && rand() < 0.4;
      const usedAdditionalHint = correct && rand() > skill;
      const mistakeCount = correct
        ? Math.max(0, Math.round((1 - skill) * 3 * rand()))
        : 0;
      const crossingRatio = correct ? Math.max(0, (1 - skill) * rand()) : 0;
      const solveTimeMs = Math.round(
        concept.term.length * (2000 + (1 - skill) * 6000) * (0.7 + rand() * 0.6),
      );

      attempts.push({
        id: `att-${concept.id}-${s}`,
        userId: LOCAL_USER_ID,
        conceptId: concept.id,
        lectureId: concept.lectureId,
        // セッション日 + 概念ごとに数分ずらして時系列を作る。
        timestamp: startTime + s * 7 * DAY + ci * 90 * 1000,
        correct,
        mistakeCount,
        usedAdditionalHint,
        revealedAnswer,
        solveTimeMs,
        crossingRatio,
      });
    }
  });

  return attempts.sort((a, b) => a.timestamp - b.timestamp);
}
