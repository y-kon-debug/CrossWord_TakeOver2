# プロジェクト概要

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
