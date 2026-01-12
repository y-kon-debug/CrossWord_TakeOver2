# クロスワード生成API統合実装計画

## 概要
./webcrosswordの現在のダミーデータシステムを削除し、./serverのWebAPI（/generate_crossword）を利用して動的にクロスワードを生成・プレイできるシステムに変更する。

## 現状の理解

### フロントエンド（./webcrossword）
- React + TypeScript + Vite
- Zustandストアでゲーム状態管理
- ダミーデータ：`src/data/puzzles.ts`に4つのハードコードされたパズル
- ゲームフロー：HomePage（パズル一覧）→ GamePage（ゲーム実行）
- データ構造：CrosswordPuzzle型でid, title, size, grid, clues等を管理

### バックエンド（./server）
- Rust + Axumサーバー（ポート12000）
- `POST /generate-crossword`エンドポイント
- マルチパート形式：URL（最大20）+ PDFファイル（最大20、4GB/ファイル）
- レスポンス：`CrosswordResponse { crossword: CrosswordPuzzle }`
- フロントエンドと同じデータ構造を返却

## 実装方針

### 1. 環境変数による設定管理
- **開発環境**: Viteの`.env`ファイル（`VITE_`プレフィックス）
- **本番環境**: ビルド時環境変数で設定可能
- **設定項目**: `VITE_API_BASE_URL`（デフォルト：http://localhost:12000）

### 2. UIフロー設計
1. **HomePage**: 「新しいクロスワードを生成」ボタンを中心とした画面に変更
2. **GeneratePage**: URL入力・PDF アップロード・生成実行の専用ページ
3. **GamePage**: 生成されたクロスワードでのプレイ（既存機能を維持）
4. **データフロー**: 毎回サーバーから取得（ローカルキャッシュなし）

### 3. 削除対象
- `src/data/puzzles.ts`：ダミーデータファイル全体
- `getAllPuzzles()`、`getPuzzleById()`関数の呼び出し

## 実装手順

### Phase 1: 基盤整備
1. **環境変数設定**
   - `.env.development`作成：`VITE_API_BASE_URL=http://localhost:12000`
   - `.env.example`作成：設定例を記載

2. **APIサービス作成**
   - `src/services/api.ts`：APIクライアント実装
   - 環境変数からベースURL取得
   - FormData構築（multipart/form-data）
   - エラーハンドリング・レスポンス処理

3. **ストア拡張**
   - `src/store/crosswordStore.ts`に生成関連ステートを追加：
     ```typescript
     // 生成関連の状態
     isGenerating: boolean
     generationProgress: number
     generationError: string | null

     // アクション
     generatePuzzle: (urls: string[], files: File[]) => Promise<string>
     setGenerationProgress: (progress: number) => void
     setGenerationError: (error: string | null) => void
     ```

### Phase 2: UIコンポーネント作成
4. **ファイルアップロードコンポーネント**
   - `src/components/FileUpload/FileUpload.tsx`
   - ドラッグ&ドロップ対応
   - PDF形式・ファイルサイズ検証
   - 複数ファイル選択・削除機能

5. **URL入力コンポーネント**
   - `src/components/UrlInput/UrlInput.tsx`
   - 動的フィールド追加・削除（最大20個）
   - URL形式検証・重複チェック
   - 一括貼り付け機能

6. **生成ページ作成**
   - `src/pages/GeneratePage.tsx`
   - フォーム統合・バリデーション
   - 進行状況表示・エラーハンドリング
   - 生成完了時の自動遷移

### Phase 3: 既存ページ更新
7. **ルーティング更新**
   - `src/App.tsx`：`/generate`ルート追加
   - `/game/:puzzleId`は生成されたパズルIDに対応するよう調整

8. **ホームページ改修**
   - `src/pages/HomePage.tsx`：完全リニューアル
   - ダミーデータ依存削除
   - 「新しいクロスワードを生成」メイン機能として配置
   - 設定ページへのリンク維持

9. **ゲームページ調整**
   - `src/pages/GamePage.tsx`：`getPuzzleById()`削除
   - API経由での動的パズル取得に変更
   - エラーハンドリング強化（パズル見つからない場合等）

### Phase 4: 統合・エラーハンドリング
10. **API統合完了**
    - FormData生成・送信ロジック実装
    - 進行状況トラッキング（アップロード→テキスト抽出→生成）
    - ネットワークエラー・サーバーエラー対応

11. **UXの向上**
    - ローディング状態・プログレス表示
    - エラーメッセージ・リトライ機能
    - フォームバリデーション（最低1つのURL/ファイル必須）

12. **ダミーデータ完全削除**
    - `src/data/puzzles.ts`ファイル削除
    - 残存する`getAllPuzzles()`、`getPuzzleById()`呼び出し除去
    - import文クリーンアップ

## 主要な修正ファイル

### 削除
- `src/data/puzzles.ts`

### 新規作成
- `src/services/api.ts`
- `src/pages/GeneratePage.tsx`
- `src/components/FileUpload/FileUpload.tsx`
- `src/components/UrlInput/UrlInput.tsx`
- `.env.development`
- `.env.example`

### 更新
- `src/store/crosswordStore.ts`：生成状態管理追加
- `src/pages/HomePage.tsx`：ダミーデータ依存削除、生成機能中心のUI
- `src/pages/GamePage.tsx`：動的パズル読み込みに変更
- `src/App.tsx`：新しいルート追加

## API統合の詳細

### リクエスト構造
```typescript
const formData = new FormData()
urls.forEach((url, i) => formData.append(`urls[${i}]`, url))
files.forEach((file, i) => formData.append(`files[${i}]`, file))

fetch(`${process.env.VITE_API_BASE_URL}/generate-crossword`, {
  method: 'POST',
  body: formData
})
```

### レスポンス処理
```typescript
interface GenerateCrosswordResponse {
  crossword: CrosswordPuzzle
}
```

### エラーハンドリング
- ネットワークエラー：接続問題・タイムアウト
- バリデーションエラー：無効URL・ファイル形式・サイズ制限
- サーバーエラー：生成失敗・word_analyzer接続エラー
- ユーザーフィードバック：明確なエラーメッセージ・リトライ提案

## バリデーション要件

### クライアントサイド
- URL形式検証（http/https必須）
- ファイル形式（PDF のみ）
- ファイルサイズ（4GB上限）
- 個数制限（URL・ファイル各20個）
- 最低1つのソース必須

### 進行状況表示
1. ファイルアップロード（0-30%）
2. テキスト抽出（30-60%）
3. 単語解析（60-80%）
4. クロスワード生成（80-100%）

## 検証計画

### 動作確認項目
1. **生成フロー**：URL入力→ファイル選択→生成→ゲームプレイ
2. **エラーケース**：無効URL・大きすぎるファイル・サーバーダウン
3. **エッジケース**：最大数のURL/ファイル・ネットワーク不安定
4. **UX確認**：進行状況表示・エラーメッセージ・フォーム使用感

### テスト戦略
- 単体テスト：API関数・バリデーション・フォーム処理
- 統合テスト：API通信・ストア更新・画面遷移
- E2Eテスト：完全な生成〜プレイフロー

この計画により、ダミーデータシステムを完全に撤去し、サーバーAPIを活用した動的クロスワード生成システムに移行できます。既存のゲーム機能は維持しつつ、ユーザーが自分のコンテンツからクロスワードを作成できる実用的なアプリケーションになります。

## 実装後のアクション

**計画書の記録**
- この実装計画を`./webcrossword/implementation_plan_with_server.md`として記録し、プロジェクト内で参照可能にする