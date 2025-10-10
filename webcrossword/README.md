# クロスワードパズル Webアプリケーション

日本語（カタカナ）クロスワードパズルのWebアプリケーションです。

## プロジェクト概要

Webブラウザ上で動作する日本語クロスワードパズルゲーム。カタカナ文字の入力をサポートし、ひらがな入力からの自動変換も可能です。

## 技術スタック

- **React 18+** - UIフレームワーク
- **TypeScript** - 型安全性
- **Vite** - ビルドツール・開発サーバー
- **React Router v6** - ルーティング
- **Zustand** - 状態管理
- **CSS** - スタイリング
- **Noto Sans JP** - 日本語フォント

## プロジェクト構造

```
src/
├── components/          # 再利用可能なコンポーネント
│   ├── CrosswordGrid/
│   ├── CrosswordCell/
│   ├── CluePanel/
│   └── GameControls/
├── pages/              # ページコンポーネント
│   ├── HomePage.tsx    # パズル一覧画面
│   ├── GamePage.tsx    # ゲーム画面
│   ├── SettingsPage.tsx # 設定画面
│   └── ResultPage.tsx  # 結果画面
├── hooks/              # カスタムフック（今後実装）
├── store/              # 状態管理
│   └── crosswordStore.ts
├── types/              # TypeScript型定義
│   └── crossword.ts
├── data/               # サンプルデータ（今後実装）
├── utils/              # ユーティリティ関数（今後実装）
└── styles/             # スタイルシート
    ├── index.css
    ├── App.css
    ├── HomePage.css
    ├── GamePage.css
    ├── SettingsPage.css
    └── ResultPage.css
```

## 開発環境のセットアップ

### 必要な環境

- Node.js v18以上
- npm または yarn

### インストール

```bash
# 依存関係のインストール
npm install
```

### 開発サーバーの起動

```bash
# 開発サーバーを起動（http://localhost:5173）
npm run dev
```

### ビルド

```bash
# 本番用ビルド
npm run build

# ビルド結果のプレビュー
npm run preview
```

### リント

```bash
# ESLintによるコードチェック
npm run lint
```

## 実装状況

### フェーズ1: プロジェクト基盤構築 ✅ 完了

- [x] React + TypeScript + Viteプロジェクトの初期化
- [x] パッケージ依存関係の設定
- [x] TypeScript設定（tsconfig.json）
- [x] ESLint設定
- [x] React Routerの設定
- [x] 基本的なページ構造（Home, Game, Settings, Result）
- [x] 状態管理の初期設定（Zustand）
- [x] TypeScript型定義（日本語対応）

### フェーズ2: コア機能の実装 ✅ 完了

- [x] コアコンポーネントの実装
  - [x] CrosswordGrid（グリッド全体）
  - [x] CrosswordCell（個別セル）
  - [x] CluePanel（ヒント表示）
  - [x] GameControls（ゲーム操作）

- [x] 日本語入力対応
  - [x] IME入力の処理（compositionイベント）
  - [x] ひらがな→カタカナ自動変換
  - [x] カタカナ文字バリデーション

- [x] サンプルパズルデータ
  - [x] 2つのサンプルパズル（easy, medium）
  - [x] パズルデータローダー関数

### フェーズ3以降: 今後の実装予定

- [x] ゲームロジック（基本実装済み）
  - [x] セル入力・削除処理
  - [x] フォーカス管理
  - [x] 自動的な次セルへの移動
  - [x] 回答チェック機能
  - [x] 完成判定
  - [ ] より高度なヒント機能
  - [ ] Undo/Redo機能

- [x] パズルデータ管理（基本実装済み）
  - [x] サンプルパズルデータ
  - [x] パズルローダー
  - [x] 進行状況の保存・復元（Zustand + Local Storage）
  - [ ] より多くのパズルデータ
  - [ ] 外部からのパズルデータ読み込み

- [x] UI/UX改善（基本実装済み）
  - [x] レスポンシブデザイン（モバイル・タブレット対応）
  - [ ] より洗練されたアニメーション
  - [x] タッチデバイス対応（基本）
  - [ ] アクセシビリティ向上

## 主要な型定義

### CrosswordPuzzle

パズル全体のデータ構造

```typescript
interface CrosswordPuzzle {
  id: string;
  title: string;
  size: { width: number; height: number };
  grid: Cell[][];
  clues: {
    across: Clue[];
    down: Clue[];
  };
  language: 'ja';
  difficulty?: 'easy' | 'medium' | 'hard';
}
```

### Cell

個別セルのデータ構造

```typescript
interface Cell {
  letter?: string;        // カタカナ1文字
  userInput?: string;     // ユーザー入力
  isBlocked: boolean;     // 黒マス
  number?: number;        // セル番号
  composingText?: string; // IME入力中の一時状態
}
```

### Clue

ヒント（手がかり）のデータ構造

```typescript
interface Clue {
  number: number;
  text: string;         // 日本語ヒント文
  answer: string;       // カタカナ答え
  startPosition: { x: number; y: number };
  length: number;       // 文字数
  direction: 'across' | 'down';
}
```

## ライセンス

MIT

## 開発者

k-yamazaki
