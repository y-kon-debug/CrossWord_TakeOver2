# クロスワードパズルWebアプリケーション実装計画

## プロジェクト概要
Webブラウザ上で動作する**日本語（カタカナ）クロスワードパズル**ゲームのフロントエンド実装
各マスにはカタカナ1文字が入力され、ひらがな入力からの自動変換もサポート

## 技術スタック
- **React 18+** (UI フレームワーク)
- **TypeScript** (型安全性)
- **React Router** (画面遷移・ルーティング)
- **Context API / Zustand** (状態管理)
- **Canvas API または SVG** (グリッド描画用)
- **CSS Modules / Styled Components** (スタイリング)
- **Local Storage / IndexedDB** (進行状況保存用)
- **Vite** (ビルドツール)
- **日本語フォント** (Noto Sans JP / Hiragino Sans等)
- **IME対応** (compositionstart/end イベント)

## 実装ステップ

### フェーズ1: プロジェクト基盤構築
1. **React プロジェクトの初期化**
   - Vite + React + TypeScript テンプレートの作成
   - package.json の設定（必要な依存関係）
   - TypeScript設定 (tsconfig.json)
   - ESLint/Prettier の設定

2. **ルーティングとレイアウト構造**
   - React Router の設定
   - 基本的なページ構造（Home, Game）
   - 共通レイアウトコンポーネント
   - 状態管理の初期設定

### フェーズ2: コア機能の実装

3. **日本語対応データ構造と状態管理**
   - TypeScript interfaces の定義（Unicode文字対応）
   - カタカナ文字の型定義とバリデーション
   - Context API または Zustand でのグローバル状態
   - パズルデータの型定義（日本語単語対応）
   - ゲーム状態の管理

4. **React コンポーネント設計**
   - CrosswordGrid コンポーネント
   - Cell コンポーネント
   - ClueList コンポーネント
   - GameHeader コンポーネント

5. **日本語対応グリッド描画とインタラクション**
   - Canvas/SVG での格子描画
   - 日本語フォントでのカタカナ文字描画
   - React イベントハンドリング
   - フォーカス管理の実装
   - **日本語IME入力の処理**
   - **ひらがな→カタカナ自動変換**
   - **compositionstart/compositionend イベント対応**

### フェーズ3: ゲームロジック

6. **日本語単語入力の処理**
   - カタカナ文字の入力・削除
   - ひらがな入力からカタカナへのリアルタイム変換
   - 濱音・半濱音（ダクテン・ハンダクテン）の処理
   - 自動的な次のセルへの移動
   - 単語境界の認識

7. **ヒントシステム**
   - ヒント表示UI
   - 選択された単語のハイライト
   - ヒントと単語の対応付け
   - **追加ヒント機能**
     - 各ヒント文に「追加ヒントを見る」ボタンを配置
     - ボタンクリックでモーダルダイアログを表示
     - 追加ヒントのマルチメディア対応（テキスト・画像・動画）
     - ダイアログの適切なレスポンシブ対応

8. **日本語回答チェック機能**
   - カタカナ文字での入力内容検証
   - 濱音・半濱音の正解マッチング
   - 正解・不正解の表示
   - 完成判定（日本語単語対応）

### フェーズ4: 画面遷移とナビゲーション

9. **ページ遷移の実装**
   - ホーム画面（パズル一覧）
   - ゲーム画面
   - 設定画面
   - 結果画面
   - React Router による遷移管理

10. **UI/UXの改善**
    - レスポンシブデザイン
    - タッチデバイス対応
    - React Transition Group によるアニメーション
    - ローディング状態の管理

11. **進行状況の保存**
    - Custom Hooks での Local Storage 管理
    - 途中経過の復元
    - 複数パズルの管理
    - 設定画面の実装

### フェーズ5: パズルデータ管理

12. **日本語パズルデータの準備**
    - JSON形式でのパズルデータ構造（Unicode対応）
    - 日本語クロスワードのサンプル作成
    - カタカナ単語辞書の統合
    - パズルローダーの実装

13. **エラーハンドリング**
    - 不正なデータの処理
    - ネットワークエラーの対応
    - ユーザーへの適切な通知

### フェーズ6: テスト・最適化

14. **テスト実装**
    - ユニットテストの作成
    - **日本語入力テスト**（IMEシミュレーション）
    - **ひらがな→カタカナ変換テスト**
    - E2Eテストの実装
    - クロスブラウザテスト

15. **パフォーマンス最適化**
    - 描画処理の最適化
    - メモリ使用量の最適化
    - モバイルデバイス対応

## 技術的考慮事項

### 日本語対応データ構造例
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
  language: 'ja'; // 日本語固定
}

interface Cell {
  letter?: string; // カタカナ1文字 (例: "ア", "カ", "サ")
  isBlocked: boolean;
  number?: number;
  // IME入力中の一時状態
  composingText?: string;
}

interface Clue {
  number: number;
  text: string; // 日本語ヒント文
  answer: string; // カタカナ答え (例: "アプリケーション")
  startPosition: { x: number; y: number };
  length: number; // 文字数
  // 追加ヒント機能
  additionalHint?: AdditionalHint;
}

interface AdditionalHint {
  type: 'text' | 'image' | 'video';
  content: string; // テキスト内容またはメディアファイルのURL
  title?: string; // ダイアログのタイトル（オプション）
  description?: string; // メディアの説明文（オプション）
}

// 日本語入力状態管理
interface InputState {
  isComposing: boolean;
  composingText: string;
  confirmedText: string;
}
```

### 主要なコンポーネント・Hook設計
**Pages:**
- `HomePage`: パズル一覧とメニュー
- `GamePage`: メインゲーム画面
- `ResultPage`: 完成時の結果画面

**Components:**
- `CrosswordGrid`: グリッド全体
- `CrosswordCell`: 個別セル
- `CluePanel`: ヒント表示パネル
- `ClueItem`: 個別ヒント項目（追加ヒントボタン含む）
- `AdditionalHintDialog`: 追加ヒント表示モーダル
- `MediaViewer`: 画像・動画表示コンポーネント
- `GameControls`: ゲーム操作ボタン

**Custom Hooks:**
- `useCrosswordGame`: ゲームロジック
- `useLocalStorage`: データ永続化
- `useJapaneseInput`: **日本語IME入力制御**
- `useKanaConverter`: **ひらがな→カタカナ変換**
- `useKeyboardInput`: キーボード制御
- `usePuzzleData`: パズルデータ管理
- `useAdditionalHint`: **追加ヒント機能の状態管理**

### 日本語入力の技術的考慮事項

**IME入力対応:**
- `compositionstart`, `compositionupdate`, `compositionend` イベントの処理
- IME入力中はゲームロジックを停止
- 変換確定後にカタカナへ自動変換

**文字変換ロジック:**
```javascript
// ひらがな→カタカナ変換例
const hiraganaToKatakana = (str: string) => {
  return str.replace(/[ぁ-ゖ]/g, (ch) =>
    String.fromCharCode(ch.charCodeAt(0) + 0x60)
  );
};
```

**文字バリデーション:**
- カタカナ文字のみ許可: `/[ア-ヶ]/`
- 濱音・半濱音も含む: `/[ア-ヶ゙゚]/`
- 全角文字のチェック

**フォント考慮事項:**
- 日本語フォントの指定 (Noto Sans JP, Hiragino Sans)
- カタカナ文字のセンタリング
- 異なるフォントサイズでの表示調整

## 将来の拡張予定
- バックエンドAPI連携
- ユーザー認証
- 統計・スコア機能

## 開発環境要件
- **Node.js** (v18以上)
- **React 18+**
- **Vite** (開発サーバー・ビルドツール)
- **TypeScript 5+**
- **React Router v6**
- モダンブラウザ (Chrome, Firefox, Safari, Edge)

## 追加ヒント機能の技術的詳細

### 機能概要
各ヒント文に対して、追加の詳細情報を提供する機能。テキスト、画像、動画の3つの形式に対応。

### UI/UX設計
1. **ボタン配置**: 各ヒント文の右端に「💡」または「？」アイコンのボタン
2. **ダイアログ表示**: クリック時にモーダルダイアログを表示
3. **レスポンシブ対応**: モバイル・タブレット・デスクトップに対応

### データ構造の拡張
- `Clue` インターフェースに `additionalHint?` プロパティを追加
- `AdditionalHint` インターフェースで追加ヒントデータを定義
- JSON データファイルでの追加ヒント情報の管理

### 実装上の考慮事項
1. **メディア読み込み**: 画像・動画の遅延読み込み（Lazy Loading）
2. **エラーハンドリング**: メディアファイルの読み込み失敗時の処理
3. **パフォーマンス**: 大きなメディアファイルの最適化

## プロジェクト構造
```
src/
├── components/          # 再利用可能なコンポーネント
│   ├── CrosswordGrid/
│   ├── CrosswordCell/
│   ├── CluePanel/
│   ├── ClueItem/
│   ├── AdditionalHintDialog/
│   ├── MediaViewer/
│   └── GameControls/
├── pages/              # ページコンポーネント
│   ├── HomePage.tsx
│   ├── GamePage.tsx
│   ├── SettingsPage.tsx
│   └── ResultPage.tsx
├── hooks/              # カスタムフック
│   ├── useCrosswordGame.ts
│   ├── useLocalStorage.ts
│   └── useKeyboardInput.ts
├── store/              # 状態管理
│   └── crosswordStore.ts
├── types/              # TypeScript型定義
│   └── crossword.ts
├── data/               # サンプルデータ
│   └── puzzles.json
└── utils/              # ユーティリティ関数
    └── gameLogic.ts
```
