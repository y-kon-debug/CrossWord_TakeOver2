# 学習到達度可視化アプリ 設計ドキュメント

> クロスワードパズルを「振り返り学習」の手段として使い、解答データからユーザーの学習到達度を
> **既知・境界・未知** の3領域で可視化する。目的は (1) 成長の客観的な可視化による自己評価の促進、
> (2) 純粋な復習ツールとしての利用。
>
> 本書は最初の一歩としての設計合意を目的とする。実装はローカル先行（localStorage）で進め、
> 認証・DB はフェーズを分けて後付けする。

---

## 0. 前提とスコープ

- 講義は **全15回**。各回に対して1つのクロスワードパズルを対応させる。
- 講義資料は「一部だけ／これから」の段階。→ **設計・実装はダミー/サンプルデータで先行**し、
  資料が揃い次第、既存の生成パイプライン（`services/api.ts` の `generateCrossword`）に流し込む。
- 保存は **ローカル先行**（localStorage）。ユーザーごとの識別・認証・サーバDBは後続フェーズ。
- 既存のゲームUI（`GamePage` 等）は再利用しつつ、**ダッシュボードは新しい画面群**として追加する。

### 用語

| 用語 | 定義 |
|---|---|
| **Lecture（講義回）** | 1〜15 の各回。1つの Puzzle を持つ。 |
| **Concept（概念）** | クロスワードの1ワード（=講義中の1用語）。学習到達度の最小単位。 |
| **Attempt（試行）** | あるユーザーがある Concept を解こうとした1回のイベント。行動シグナルを含む。 |
| **MasteryState（習熟状態）** | ユーザー×Concept の到達度。`known` / `boundary` / `unknown` のいずれか + スコア。 |

---

## 1. 学習到達度モデル（3領域）

理論的背景は **ヴィゴツキーの発達の最近接領域（ZPD）**。

| 領域 | 意味 | 教育学的対応 |
|---|---|---|
| **既知 (known)** | 足場なしで自力想起できる | 発達済み領域 |
| **境界 (boundary)** | 足場（ヒント・交差文字）があれば届く | ZPD＝学びが起きる場所 |
| **未知 (unknown)** | まだ届かない | ZPD の外側 |

「成長」とは、Concept が **未知 → 境界 → 既知** へ遷移すること。この遷移こそを可視化の主対象にする。

### 1.1 行動シグナル（Attempt から取得する）

各 Concept の解答過程から以下を収集する。★は現状すでに取得可能／容易なもの。

| シグナル | 説明 | 現状 |
|---|---|---|
| `correct` | 最終的に正解したか | ★ `checkCompletion` の正誤判定で取得可 |
| `mistakeCount` | そのワードで誤答した回数 | ★ store がワード単位で集計済み |
| `usedAdditionalHint` | 追加ヒントを開いたか | ★ `useAdditionalHint` hook で検知可 |
| `revealedAnswer` | 答え表示に頼ったか | ★ `showAnswers` フラグあり |
| `solveTimeMs` | そのワードを解くのにかかった時間 | △ ワード単位の計測を追加要 |
| `crossingRatio` | 正解確定時、そのワードのマスのうち「交差から先に埋まっていた」割合 | △ セル充填順の記録を追加要 |
| `selfRating` | 解く前の自己申告（知ってる/曖昧/知らない）※任意 | ✗ 新規（メタ認知機能）※**フェーズ後続**。最終的に取り入れる方針だが現段階では実装しない |

### 1.2 領域判定ロジック（スコアリング）

Concept ごとに **習熟スコア `mastery ∈ [0,1]`** を算出し、しきい値で3領域に写像する。
純粋関数として実装し、単体テストで境界値を固定する（`utils/mastery.ts`）。

擬似コード：

```ts
function scoreConcept(a: Attempt): number {
  if (!a.correct || a.revealedAnswer) return 0;        // 未知寄りの下限

  let s = 1.0;
  if (a.usedAdditionalHint) s -= 0.35;                 // 足場に依存 → 境界へ
  s -= Math.min(a.mistakeCount, 3) * 0.15;             // 誤答が多いほど低下
  s -= a.crossingRatio * 0.30;                         // 交差頼みほど低下
  s -= timePenalty(a.solveTimeMs, a.wordLength);       // 想起の遅さ
  return clamp(s, 0, 1);
}

function classify(mastery: number): MasteryState {
  if (mastery >= 0.75) return 'known';
  if (mastery >= 0.35) return 'boundary';
  return 'unknown';
}
```

- しきい値・重みは **設定可能な定数**にし、後で実データで較正する。
- 複数回解いた場合は「直近を重視する指数移動平均」で更新（復習による成長を反映）。
- 未回答（Attempt が存在しない Concept）は `unknown` の初期値。

> 判定ロジックは全体の土台。まずここをテスト付きで固め、UIはその出力を描くだけにする。

---

## 2. データモデル

localStorage 先行だが、**後でサーバDBにそのまま移せる正規化された形**で設計する
（`userId` を最初から含めておき、ローカル期は固定の匿名IDを使う）。

```ts
// 講義回（15件・原則固定）
interface Lecture {
  id: string;            // "lec-01" .. "lec-15"
  index: number;         // 1..15
  title: string;
  puzzleId: string;      // 対応する CrosswordPuzzle.id
}

// 概念（=ワード）。Puzzle 生成時に clue から導出して登録
interface Concept {
  id: string;            // 安定ID（lectureId + 正規化した答え）
  lectureId: string;
  term: string;          // 答え（カタカナ/英語）
  clueText: string;
  aliases?: string[];    // 表記ゆれ
}

// 1回の解答イベント（追記型ログ）
interface Attempt {
  id: string;
  userId: string;
  conceptId: string;
  lectureId: string;
  timestamp: number;
  correct: boolean;
  mistakeCount: number;
  usedAdditionalHint: boolean;
  revealedAnswer: boolean;
  solveTimeMs?: number;
  crossingRatio?: number;    // 0..1
  selfRating?: 'know' | 'unsure' | 'dontknow';
}

// 集計結果（Attempt から算出。キャッシュ）
interface MasteryState {
  userId: string;
  conceptId: string;
  mastery: number;                 // 0..1
  state: 'known' | 'boundary' | 'unknown';
  updatedAt: number;
}
```

- **Attempt を一次データ（source of truth）** とし、MasteryState は導出物。
  ロジックを変えても Attempt から再計算できる。
- zustand store を分割：既存の `crosswordStore`（プレイ中の状態）はそのまま、
  新規に `learningStore`（`lectures` / `concepts` / `attempts` / `masteryByConcept`）を追加。

---

## 3. 画面設計

現行UIとは別に、**復習の入口＝ダッシュボード** を中心に据える。

```
/                      … コースホーム（15回の一覧 + 全体到達度サマリ）
/lecture/:index        … 回の詳細（その回のパズルへ / その回の到達度）
/play/:puzzleId        … 既存ゲーム画面（Attempt を記録するよう拡張）
/dashboard             … 学習到達度ダッシュボード（可視化のメイン）
/dashboard/concept/:id … 概念ドリルダウン（履歴・遷移）
（後続）/login /profile  … 認証フェーズで追加
```

- **コースホーム**: 15回をカード/グリッドで。各カードに到達度ミニバー（既知/境界/未知の比率）。
- **ダッシュボード**: 下記の可視化を配置。全体 → 回 → 概念へドリルダウンできる導線。
- ゲーム画面は完了時に **Attempt を1件以上生成**して `learningStore` に記録する。

---

## 4. 可視化仕様

「成長を一目で」＋「振り返りの入口」＋「自己評価の促進」を役割分担させる。

| # | ビュー | 役割 | 実装メモ |
|---|---|---|---|
| V1 | **時系列 積み上げ面グラフ** | 既知%の右肩上がり＝成長を一目で（メイン） | 横軸=日付or学習セッション、縦=既知/境界/未知の比率 |
| V2 | **状態遷移 サンキー図** | 未知→境界→既知 の移動量 | 期間の始点状態→終点状態でフロー集計 |
| V3 | **15回×概念 ヒートマップ** | どの回・どの概念が手薄か | 行=講義回、セル=概念、色=領域。振り返りの起点 |
| V4 | **概念マップ（力学グラフ）** | 概念のつながりと領域分布 | 交差関係/共起でエッジ。任意（余力があれば） |
| V5 | **自信×正答 マトリクス** | メタ認知のズレ（自己評価促進） | selfRating×correct の2×2/散布。selfRating導入時 |

- 配色は3領域で固定（例：既知=青系, 境界=黄系, 未知=灰系）。色覚配慮のため形/ラベルも併用。
- 実装は `dataviz` スキルの指針に従う（アクセシブルな配色・凡例・軸）。
- まずは **V1 + V3** を最小構成として作り、V2/V5 を段階追加する。

---

## 5. アーキテクチャと永続化（段階的ログイン）

```
[React SPA]
  ├─ crosswordStore（既存: プレイ状態）
  ├─ learningStore（新規: lectures/concepts/attempts/mastery）
  │     └─ persist: localStorage  ← フェーズ1
  ├─ utils/mastery.ts（純粋関数: スコアリング/分類/集計）※テスト対象
  └─ pages/Dashboard, CourseHome, ...（新規UI）

[生成バックエンド]（既存 localhost:12000）
  └─ 資料が揃い次第、15回分を一度だけ生成 → puzzle を固定保存
```

**永続化のフェーズ移行**：

1. **フェーズ1（ローカル先行）**: `userId = "local"` 固定。全データ localStorage。
   → 概念実証・判定ロジック較正・可視化の作り込みはここで完結できる。
2. **フェーズ2（認証・DB）**: `userId` を実ユーザーに差し替え。
   - `learningStore` の永続化アダプタを localStorage → API に切替えるだけで済むよう、
     **データアクセスを1層（repository）に隔離**しておく。
   - 認証方式（メールリンク / OAuth / 学内アカウント等）は別途決定。

> 設計上のキモ：**Attempt を追記ログとして持つ** ことと、**永続化を repository で抽象化**すること。
> この2点を守れば、ローカル→サーバ移行と、判定ロジックの改良を安全に行える。

---

## 6. 実装ロードマップ（フェーズ1）

1. **型とストア**: `types/learning.ts`, `store/learningStore.ts`（localStorage persist, repository層）
2. **判定ロジック**: `utils/mastery.ts` + 単体テスト（境界値固定）
3. **Attempt記録**: 既存ゲーム完了フローに計測（solveTime, crossingRatio）とログ生成を追加
4. **サンプルデータ**: ダミー15回 + ダミー Attempt 生成器（可視化を実データ無しで確認するため）
5. **コースホーム / ダッシュボード**: V1（時系列積み上げ）+ V3（ヒートマップ）
6. **ドリルダウン**: 概念詳細（履歴・現在の領域）
7. （較正）実資料が来たら15回を生成・固定、しきい値を実データで調整
8. （後続フェーズ）認証・サーバDB・V2/V5

---

## 7. 未決事項（今後決める）

- しきい値・重みの初期値（実データ較正までは暫定）。
- ~~自己評価機能（selfRating）を入れるか~~ … **決定済み: 最終的に取り入れるが現段階では実装しない（後続フェーズ）**。データモデルには `selfRating?` を予約済みなので後付け可能。
- 「学習セッション」の単位（V1/V2 の横軸をカレンダー日にするか、プレイ回にするか）。
- 復習で解き直した時の mastery 更新式（指数移動平均の係数）。
- 認証方式（フェーズ2）。
- 概念マップ V4 を作るか（優先度低）。
```
